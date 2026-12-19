#import "sleep_timer.h"
#import <math.h>
#import <time.h>

extern NSString *LDText(NSString *zh, NSString *en);
static NSString *const planKey = @"MacSleepPlan";
static const NSInteger warningSeconds = 30;

static NSCalendar *calendar(void) {
    NSCalendar *cal = [[NSCalendar alloc] initWithCalendarIdentifier:NSCalendarIdentifierGregorian];
    cal.timeZone = NSTimeZone.defaultTimeZone;
    return cal;
}

static BOOL validNumber(id n) {
    return [n isKindOfClass:NSNumber.class] && CFGetTypeID((__bridge CFTypeRef)n) != CFBooleanGetTypeID() &&
           isfinite([n doubleValue]) && trunc([n doubleValue]) == [n doubleValue];
}

static BOOL validMinutes(id n) { return validNumber(n) && [n doubleValue] >= 1 && [n doubleValue] <= 1440; }

static BOOL matches(id s, NSString *pattern, NSUInteger length) {
    return [s isKindOfClass:NSString.class] && [s length] == length &&
           [s rangeOfString:pattern options:NSRegularExpressionSearch].location == 0;
}

// Interpret local wall-clock times using a Gregorian calendar regardless of
// the user's preferred display calendar. Reject a nonexistent local time.
static NSDate *localDate(NSString *date, NSString *time) {
    if (!matches(date, @"^[0-9]{4}-[0-9]{2}-[0-9]{2}$", 10) ||
        !matches(time, @"^([01][0-9]|2[0-3]):[0-5][0-9]$", 5))
        return nil;
    NSDateComponents *c = [NSDateComponents new];
    c.year = [date substringToIndex:4].integerValue;
    c.month = [date substringWithRange:NSMakeRange(5, 2)].integerValue;
    c.day = [date substringFromIndex:8].integerValue;
    c.hour = [time substringToIndex:2].integerValue;
    c.minute = [time substringFromIndex:3].integerValue;
    c.second = 0;
    NSCalendar *cal = calendar();
    return [c isValidDateInCalendar:cal] ? [cal dateFromComponents:c] : nil;
}

static NSString *dateLabel(NSDate *date) {
    NSDateComponents *c =
        [calendar() components:NSCalendarUnitYear | NSCalendarUnitMonth | NSCalendarUnitDay fromDate:date];
    return [NSString stringWithFormat:@"%04ld-%02ld-%02ld", (long)c.year, (long)c.month, (long)c.day];
}

static NSString *timeLabel(NSDate *date) {
    NSDateComponents *c = [calendar() components:NSCalendarUnitHour | NSCalendarUnitMinute fromDate:date];
    return [NSString stringWithFormat:@"%02ld:%02ld", (long)c.hour, (long)c.minute];
}

static NSDate *nextDaily(NSString *time, NSDate *now, NSString *skipDate) {
    if (!matches(time, @"^([01][0-9]|2[0-3]):[0-5][0-9]$", 5))
        return nil;
    // Iterate calendar days instead of adding 86400 seconds on DST boundaries.
    NSCalendar *cal = calendar();
    NSDate *day = [cal startOfDayForDate:now];
    for (NSInteger i = 0; i < 4; i++) {
        NSString *date = dateLabel(day);
        NSDate *candidate = [date isEqual:skipDate] ? nil : localDate(date, time);
        if (candidate && [candidate compare:now] == NSOrderedDescending)
            return candidate;
        day = [cal dateByAddingUnit:NSCalendarUnitDay value:1 toDate:day options:0];
    }
    return nil;
}

static NSTimeInterval monotonicSeconds(void) { return clock_gettime_nsec_np(CLOCK_MONOTONIC) / 1e9; }

@interface LDSleepTimer ()
@property(strong) NSUserDefaults *defaults;
@property(copy) NSDate * (^clock)(void);
@property(copy) NSDictionary *plan;
@property(strong) NSDate *deadline;
@property(strong) NSTimer *timer;
@property(assign) NSTimeInterval monotonicEnd;
@property(assign) NSUInteger revision;
@property(assign) BOOL sleeping, stopped, needsClockUpdate;
@end

@implementation LDSleepTimer
- (NSDate *)now {
    return self.clock ? self.clock() : NSDate.date;
}
- (instancetype)initWithDefaults:(NSUserDefaults *)defaults clock:(NSDate * (^)(void))clock {
    if ((self = [super init])) {
        _defaults = defaults;
        _clock = [clock copy];
        NSDictionary *raw = [defaults dictionaryForKey:planKey];
        if (!raw)
            return self;
        NSDate *now = self.now;
        NSDate *end = nil;
        NSString *mode = raw[@"mode"];
        if ([mode isEqual:@"countdown"] && validMinutes(raw[@"minutes"]) && validNumber(raw[@"at"])) {
            end = [NSDate dateWithTimeIntervalSince1970:[raw[@"at"] doubleValue] / 1000.0];
            if ([end timeIntervalSinceDate:now] > [raw[@"minutes"] doubleValue] * 60 + 1)
                end = nil;
        } else if ([mode isEqual:@"once"]) {
            end = localDate(raw[@"date"], raw[@"time"]);
        } else if ([mode isEqual:@"daily"]) {
            end = nextDaily(raw[@"time"], now, raw[@"skipDate"]);
        }
        if (![raw[@"id"] isKindOfClass:NSString.class] || ![raw[@"id"] length] || !end ||
            [end compare:now] != NSOrderedDescending) {
            [defaults removeObjectForKey:planKey];
        } else {
            [self install:raw deadline:end];
        }
    }
    return self;
}
- (NSDictionary *)state {
    return @{@"sleepRevision" : @(self.revision), @"sleep" : self.plan ?: NSNull.null};
}
- (void)arm {
    [self.timer invalidate];
    self.timer = nil;
    if (!self.deadline || self.stopped || self.sleeping || self.clock)
        return;
    NSTimeInterval left = [self.deadline timeIntervalSinceNow];
    // Sleep until the warning, then wake only at each displayed second.
    NSTimeInterval delay = left > warningSeconds ? left - warningSeconds : left - MAX(0, ceil(left) - 1);
    __weak LDSleepTimer *weakSelf = self;
    self.timer = [NSTimer timerWithTimeInterval:MAX(0.02, delay)
                                        repeats:NO
                                          block:^(NSTimer *timer) {
                                              [weakSelf tick];
                                          }];
    [NSRunLoop.mainRunLoop addTimer:self.timer forMode:NSRunLoopCommonModes];
}
- (void)install:(NSDictionary *)source deadline:(NSDate *)deadline {
    self.deadline = deadline;
    self.revision++;
    if (!deadline) {
        self.plan = nil;
        [self.defaults removeObjectForKey:planKey];
    } else {
        NSMutableDictionary *info = [@{
            @"id" : source[@"id"],
            @"mode" : source[@"mode"],
            @"date" : dateLabel(deadline),
            @"time" : timeLabel(deadline),
            @"at" : @(llround(deadline.timeIntervalSince1970 * 1000))
        } mutableCopy];
        if ([source[@"mode"] isEqual:@"countdown"]) {
            info[@"minutes"] = source[@"minutes"];
            self.monotonicEnd = monotonicSeconds() + [deadline timeIntervalSinceDate:self.now];
        } else if (matches(source[@"skipDate"], @"^[0-9]{4}-[0-9]{2}-[0-9]{2}$", 10) &&
                   [source[@"skipDate"] compare:dateLabel(self.now)] != NSOrderedAscending) {
            info[@"skipDate"] = source[@"skipDate"];
        }
        self.plan = info;
        [self.defaults setObject:self.plan forKey:planKey];
    }
    [self arm];
    if (self.onChange)
        self.onChange();
}
- (NSString *)schedule:(NSDictionary *)request {
    if (self.stopped || self.sleeping || ![request isKindOfClass:NSDictionary.class])
        return LDText(@"现在无法设置睡眠定时。", @"The sleep timer is unavailable.");
    // Never let a stale popover silently replace a newer task.
    if (self.plan ? ![self.plan[@"id"] isEqual:request[@"replaceId"]] : request[@"replaceId"] != nil)
        return LDText(@"睡眠定时已变化，请核对后重试。",
                      @"The sleep timer changed. Check it and try again.");
    NSDate *now = self.now;
    NSDate *end = nil;
    NSString *mode = request[@"mode"];
    if ([mode isEqual:@"countdown"]) {
        if (!validMinutes(request[@"minutes"]))
            return LDText(@"请输入 1 到 1440 之间的整数分钟。",
                          @"Enter a whole number of minutes from 1 to 1440.");
        end = [now dateByAddingTimeInterval:[request[@"minutes"] doubleValue] * 60];
    } else if ([mode isEqual:@"once"]) {
        end = localDate(request[@"date"], request[@"time"]);
    } else if ([mode isEqual:@"daily"]) {
        end = nextDaily(request[@"time"], now, nil);
    }
    if (!end || [end compare:now] != NSOrderedDescending)
        return LDText(@"请设置有效的未来日期和时间。", @"Choose a valid time in the future.");
    NSMutableDictionary *next = [@{@"mode" : mode, @"id" : NSUUID.UUID.UUIDString} mutableCopy];
    if ([mode isEqual:@"countdown"])
        next[@"minutes"] = request[@"minutes"];
    [self install:next deadline:end];
    [self tick];
    return nil;
}
- (NSString *)cancel:(NSString *)identifier {
    if (self.stopped || ![self.plan[@"id"] isEqual:identifier])
        return LDText(@"睡眠定时已变化，请核对后重试。",
                      @"The sleep timer changed. Check it and try again.");
    [self install:nil deadline:nil];
    return nil;
}
- (void)advance:(NSDate *)now {
    NSDate *next = [self.plan[@"mode"] isEqual:@"daily"] ? nextDaily(self.plan[@"time"], now, nil) : nil;
    [self install:self.plan deadline:next];
}
- (void)skipToday:(NSString *)identifier {
    if (!self.stopped && [self.plan[@"mode"] isEqual:@"daily"] && [self.plan[@"id"] isEqual:identifier]) {
        NSMutableDictionary *next = [self.plan mutableCopy];
        next[@"skipDate"] = next[@"date"];
        [self install:next deadline:nextDaily(next[@"time"], self.now, next[@"skipDate"])];
    }
}
- (void)tick {
    if (self.sleeping || self.stopped || !self.deadline)
        return;
    NSDate *now = self.now;
    NSTimeInterval left = [self.deadline timeIntervalSinceDate:now];
    if (left <= 0) {
        // Commit the next state before initiating system sleep. A wake or
        // another event on the main loop cannot repeat this occurrence.
        [self advance:now];
        if (left >= -warningSeconds && self.onFire)
            self.onFire();
    } else {
        [self arm];
        if (left <= warningSeconds && self.onWarning)
            self.onWarning((NSInteger)ceil(left));
    }
}
- (void)willSleep {
    self.sleeping = YES;
    [self arm];
}
- (void)didWake {
    self.sleeping = NO;
    if (self.needsClockUpdate) {
        self.needsClockUpdate = NO;
        [self clockChanged];
        return;
    }
    if (self.stopped || !self.deadline)
        return;
    NSDate *now = self.now;
    if ([self.deadline compare:now] != NSOrderedDescending)
        [self advance:now];
    else
        [self tick];
}
- (void)clockChanged {
    if (self.stopped || !self.deadline)
        return;
    if (self.sleeping) {
        self.needsClockUpdate = YES;
        return;
    }
    NSDate *now = self.now;
    NSDate *end = nil;
    if ([self.plan[@"mode"] isEqual:@"countdown"]) {
        end = self.clock ? self.deadline
                         : [now dateByAddingTimeInterval:self.monotonicEnd - monotonicSeconds()];
    } else if ([self.plan[@"mode"] isEqual:@"daily"]) {
        end = nextDaily(self.plan[@"time"], now, self.plan[@"skipDate"]);
    } else {
        end = localDate(self.plan[@"date"], self.plan[@"time"]);
    }
    [self install:self.plan deadline:[end compare:now] == NSOrderedDescending ? end : nil];
    [self tick];
}
- (void)stop {
    self.stopped = YES;
    [self arm];
}
@end
