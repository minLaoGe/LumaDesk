/*
 Run from LumaDesk with a fake clock and an isolated preferences domain.
 xcrun clang -fobjc-arc -fblocks -Wall -mmacosx-version-min=14.0 scripts/test-sleep.m \
   native/sleep_timer.m -framework Foundation -o /tmp/ld-test-sleep
 /tmp/ld-test-sleep
 This executable does not link the app shell or invoke the system sleep API.
 */
#import "../native/sleep_timer.h"
#import <math.h>

NSString *LDText(NSString *zh, NSString *en) { return en; }

static NSUserDefaults *defaults;
static LDSleepTimer *timer;
static NSDate *now;
static NSInteger fires, changes, warning;

// Keep evaluating checks in release builds. The exception handler cleans up the suite.
#define CHECK(...)                                                                                         \
    do {                                                                                                   \
        if (!(__VA_ARGS__))                                                                                \
            [NSException raise:@"TestFailure" format:@"Line %d: %s", __LINE__, #__VA_ARGS__];              \
    } while (0)

static NSDate *local(NSInteger month, NSInteger day, NSInteger hour, NSInteger minute) {
    NSCalendar *calendar = [[NSCalendar alloc] initWithCalendarIdentifier:NSCalendarIdentifierGregorian];
    return [calendar dateWithEra:1
                            year:2032
                           month:month
                             day:day
                            hour:hour
                          minute:minute
                          second:0
                      nanosecond:0];
}

static void launch(void) {
    [timer stop];
    timer = [[LDSleepTimer alloc] initWithDefaults:defaults
                                             clock:^NSDate * {
                                                 return now;
                                             }];
    timer.onFire = ^{
        ++fires;
    };
    timer.onChange = ^{
        ++changes;
    };
    timer.onWarning = ^(NSInteger seconds) {
        warning = seconds;
    };
}

static void beginTest(NSDate *start) {
    now = start;
    fires = changes = warning = 0;
    launch();
    CHECK(timer.state[@"sleep"] == NSNull.null);
}

static void advance(NSInteger seconds) {
    now = [now dateByAddingTimeInterval:seconds];
    [timer tick];
}

static NSDictionary *plan(void) {
    id value = timer.state[@"sleep"];
    CHECK(value == NSNull.null || [value isKindOfClass:NSDictionary.class]);
    return value == NSNull.null ? nil : value;
}

static void checkDeadline(NSDate *target) {
    CHECK([plan()[@"at"] longLongValue] == llround(target.timeIntervalSince1970 * 1000));
}

static void reject(NSDictionary *request) {
    NSDictionary *before = timer.state;
    CHECK([timer schedule:request].length > 0);
    CHECK([timer.state isEqual:before]);
}

static void testValidation(void) {
    beginTest(local(2, 28, 12, 0));
    reject(@{});
    reject(@{@"mode" : @"sleepNow"});
    reject(@{@"mode" : @"countdown"});
    for (id minutes in @[ @0, @(-1), @1441, @1.5, @YES, @"15", NSNull.null ])
        reject(@{@"mode" : @"countdown", @"minutes" : minutes});
    for (id time in @[ @"24:00", @"12:60", @"00:00:00", @"", NSNull.null ])
        reject(@{@"mode" : @"daily", @"time" : time});
    reject(@{@"mode" : @"once", @"time" : @"16:00"});
    reject(@{@"mode" : @"once", @"date" : @"2032-02-30", @"time" : @"12:30"});
    reject(@{@"mode" : @"once", @"date" : @"2032-02-28", @"time" : @"11:59"});
    reject(@{@"mode" : @"once", @"date" : @"2032-02-28", @"time" : @"12:00"});
    reject(@{@"mode" : @"daily", @"time" : @"16:00", @"replaceId" : @"obsolete"});
    CHECK(!plan() && fires == 0);
    puts("Invalid modes, durations, local dates and times rejected.");
}

static void testCountdown(void) {
    beginTest(local(2, 28, 12, 0));
    NSInteger rev = [timer.state[@"sleepRevision"] integerValue];
    NSInteger events = changes;
    CHECK(![timer schedule:@{@"mode" : @"countdown", @"minutes" : @1440}]);
    CHECK(changes > events && [timer.state[@"sleepRevision"] integerValue] > rev);
    CHECK([plan()[@"mode"] isEqual:@"countdown"] && [plan()[@"minutes"] isEqual:@1440]);
    checkDeadline([now dateByAddingTimeInterval:86400]);
    NSString *old = plan()[@"id"];
    CHECK(old.length);
    reject(@{@"mode" : @"countdown", @"minutes" : @1});
    reject(@{@"mode" : @"countdown", @"minutes" : @1, @"replaceId" : @"stale"});
    reject(@{@"mode" : @"countdown", @"minutes" : @0, @"replaceId" : old});
    CHECK(![timer schedule:@{@"mode" : @"countdown", @"minutes" : @1, @"replaceId" : old}]);
    NSString *current = plan()[@"id"];
    CHECK(current.length && ![current isEqual:old]);
    CHECK([timer cancel:old].length && [plan()[@"id"] isEqual:current]);
    checkDeadline([now dateByAddingTimeInterval:60]);
    warning = 0;
    advance(29);
    CHECK(warning == 0 && fires == 0);
    advance(1);
    CHECK(warning == 30);
    CHECK(![timer cancel:current]);
    advance(30);
    CHECK(!plan() && fires == 0);
    CHECK(![timer schedule:@{@"mode" : @"countdown", @"minutes" : @1}]);
    advance(30);
    advance(29);
    CHECK(plan() && fires == 0);
    advance(1);
    [timer tick];
    CHECK(!plan() && fires == 1);
    puts("Countdown limits, replacement, stale actions, warning, cancellation and single delivery passed.");
}

static void testRestart(void) {
    beginTest(local(2, 28, 23, 55));
    NSDictionary *request = @{@"mode" : @"once", @"date" : @"2032-02-29", @"time" : @"00:05"};
    CHECK(![timer schedule:request]);
    CHECK([plan()[@"date"] isEqual:request[@"date"]] && [plan()[@"time"] isEqual:request[@"time"]]);
    NSString *identifier = plan()[@"id"];
    now = local(2, 29, 0, 4);
    launch();
    CHECK([plan()[@"id"] isEqual:identifier]);
    checkDeadline(local(2, 29, 0, 5));
    advance(30);
    advance(30);
    CHECK(!plan() && fires == 1);
    launch();
    CHECK(!plan());
    CHECK(![timer schedule:@{@"mode" : @"countdown", @"minutes" : @5}]);
    now = local(2, 29, 0, 7);
    launch();
    checkDeadline(local(2, 29, 0, 10));
    now = local(2, 29, 0, 11);
    launch();
    [timer tick];
    CHECK(!plan() && fires == 1);
    puts("Local leap-day scheduling, relaunch, and expiry while closed passed.");
}

static void testWakeAndRepeat(void) {
    beginTest(local(2, 29, 10, 0));
    CHECK(![timer schedule:@{@"mode" : @"countdown", @"minutes" : @2}]);
    [timer willSleep];
    advance(60);
    [timer didWake];
    checkDeadline(local(2, 29, 10, 2));
    [timer willSleep];
    advance(60);
    [timer didWake];
    [timer tick];
    CHECK(!plan() && fires == 0);
    CHECK(![timer schedule:@{@"mode" : @"daily", @"time" : @"09:00"}]);
    checkDeadline(local(3, 1, 9, 0));
    now = local(3, 1, 8, 59);
    advance(30);
    advance(30);
    CHECK(fires == 1);
    checkDeadline(local(3, 2, 9, 0));
    [timer willSleep];
    now = local(3, 2, 9, 1);
    [timer didWake];
    [timer tick];
    CHECK(fires == 1);
    checkDeadline(local(3, 3, 9, 0));
    now = local(3, 4, 10, 0);
    launch();
    [timer tick];
    CHECK(fires == 1);
    checkDeadline(local(3, 5, 9, 0));
    CHECK(![timer cancel:plan()[@"id"]]);
    launch();
    CHECK(!plan());
    puts("Sleep and wake, daily rollover, missed dates and persistent cancellation passed.");
}

static void testSkip(void) {
    beginTest(local(2, 28, 23, 59));
    CHECK(![timer schedule:@{@"mode" : @"daily", @"time" : @"00:00"}]);
    advance(30);
    [timer skipToday:@"old"];
    checkDeadline(local(2, 29, 0, 0));
    [timer skipToday:plan()[@"id"]];
    checkDeadline(local(3, 1, 0, 0));
    launch();
    [timer clockChanged];
    advance(30);
    CHECK(fires == 0);
    checkDeadline(local(3, 1, 0, 0));
    [timer willSleep];
    now = local(3, 1, 12, 0);
    [timer clockChanged];
    [timer didWake];
    CHECK(fires == 0);
    checkDeadline(local(3, 2, 0, 0));
    CHECK(![timer cancel:plan()[@"id"]]);
    puts("Skipping a daily occurrence survives a relaunch and a clock change.");
}

static void testClockChanges(void) {
    beginTest(local(2, 28, 8, 0));
    CHECK(![timer schedule:@{@"mode" : @"countdown", @"minutes" : @1}]);
    advance(91);
    CHECK(!plan() && fires == 0);
    CHECK(![timer schedule:@{@"mode" : @"once", @"date" : @"2032-02-28", @"time" : @"08:30"}]);
    now = local(2, 28, 8, 40);
    [timer clockChanged];
    CHECK(!plan() && fires == 0);
    CHECK(![timer schedule:@{@"mode" : @"daily", @"time" : @"09:00"}]);
    checkDeadline(local(2, 28, 9, 0));
    now = local(2, 28, 9, 1);
    [timer clockChanged];
    checkDeadline(local(2, 29, 9, 0));
    CHECK(![timer cancel:plan()[@"id"]]);
    [timer stop];
    reject(@{@"mode" : @"countdown", @"minutes" : @1});
    CHECK(fires == 0);
    puts("Overdue ticks, clock changes and shutdown guards passed.");
}

// Exercise the real run loop with a nearly expired private plan. There is
// deliberately no system sleep implementation in this test executable.
static void testRunLoop(void) {
    [timer stop];
    fires = warning = 0;
    [defaults setObject:@{
        @"mode" : @"countdown",
        @"minutes" : @1,
        @"id" : @"test",
        @"at" : @(llround((NSDate.date.timeIntervalSince1970 + 1.0) * 1000))
    }
                 forKey:@"MacSleepPlan"];
    timer = [[LDSleepTimer alloc] initWithDefaults:defaults clock:nil];
    timer.onWarning = ^(NSInteger seconds) {
        warning = seconds;
    };
    timer.onFire = ^{
        ++fires;
    };
    [timer tick];
    CHECK(warning > 0 && fires == 0);
    [NSRunLoop.currentRunLoop runUntilDate:[NSDate dateWithTimeIntervalSinceNow:1.5]];
    CHECK(fires == 1 && !plan() && ![defaults objectForKey:@"MacSleepPlan"]);
    puts("Real main run loop delivered one callback and cleared the saved plan.");
}

int main(void) {
    @autoreleasepool {
        NSString *suite = [@"local.lumadesk.tests.sleep." stringByAppendingString:NSUUID.UUID.UUIDString];
        defaults = [[NSUserDefaults alloc] initWithSuiteName:suite];
        @try {
            testValidation();
            testCountdown();
            testRestart();
            testWakeAndRepeat();
            testSkip();
            testClockChanges();
            testRunLoop();
        } @catch (NSException *error) {
            fprintf(stderr, "%s\n", error.description.UTF8String);
            return 1;
        } @finally {
            [timer stop];
            [defaults removePersistentDomainForName:suite];
        }
    }
    return 0;
}
