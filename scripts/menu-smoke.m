/*
 Run in the LumaDesk directory in a logged-in desktop session.
 xcrun clang -fobjc-arc -fblocks -Wall -mmacosx-version-min=14.0 scripts/menu-smoke.m \
   -framework AppKit -framework WebKit -framework CoreGraphics -framework Carbon \
   -framework IOKit -framework QuartzCore -o /tmp/ld-menu-smoke
 /tmp/ld-menu-smoke
 /tmp/ld-menu-smoke --timer-test
 Uses a temporary status item and a real WKWebView. No Rust engine or screen capture.
 */
#import "../native/shell.m"
#import "../native/sleep_timer.m"
static int sleepRequests;
static NSDate *fakeNow;
int ld_sleep_mac(void) {
    sleepRequests++;
    return 0;
}
#include <stdatomic.h>
static BOOL engineEnglish;
static NSString *testDomain;
void ld_set_english(int english) { engineEnglish = english; }

// ld_request runs on the shell's serial queue. The AppKit probes run on the main queue.
// Each accepted write advances the fixture to the next display configuration.
static _Atomic unsigned powerWrites;
static _Atomic bool confirmedMainOff;

static void applyPowerRequest(NSDictionary *request) {
    NSArray *expected = @[
        @{@"op" : @"disconnect", @"id" : @1, @"uuid" : @"sample-1"},
        @{@"op" : @"reconnect", @"id" : @1, @"uuid" : @"sample-1"},
        @{
            @"op" : @"disconnectMain",
            @"id" : @2,
            @"uuid" : @"sample-2",
            @"replacementId" : @1,
            @"replacementUuid" : @"sample-1"
        },
        @{@"op" : @"reconnect", @"id" : @2, @"uuid" : @"sample-2"}
    ];
    unsigned step = atomic_load(&powerWrites);
    if (step >= expected.count || ![request isEqualToDictionary:expected[step]] ||
        (step == 2 && !atomic_load(&confirmedMainOff))) {
        fprintf(stderr, "Unexpected or premature display request at step %u: %s\n", step,
                request.description.UTF8String);
        exit(2);
    }
    atomic_store(&powerWrites, step + 1);
}

static NSDictionary *screenFixture(unsigned n, BOOL builtin) {
    unsigned w = builtin ? 1728 : 1920, h = builtin ? 1117 : 1080;
    BOOL handedOff = atomic_load(&powerWrites) == 3;
    BOOL main = handedOff ? builtin : !builtin;
    NSDictionary *mode = @{
        @"id" : @(10 * n),
        @"w" : @(w),
        @"h" : @(h),
        @"pw" : @(2 * w),
        @"ph" : @(2 * h),
        @"hz" : @60,
        @"hidpi" : @YES
    };
    return @{
        @"id" : @(n),
        @"uuid" : [NSString stringWithFormat:@"sample-%u", n],
        @"name" : builtin ? @"Color LCD" : @"LU28R55",
        @"builtin" : @(builtin),
        @"main" : @(main),
        @"current" : mode,
        @"modes" : @[ mode ],
        @"x" : builtin && !handedOff ? @1920 : @0,
        @"y" : @0,
        @"w" : @(w),
        @"h" : @(h),
        @"mirror" : NSNull.null,
        @"virtual" : @NO,
        @"offReason" : main ? LDText(@"主屏不能关闭", @"The main display cannot be turned off") : NSNull.null,
        @"tone" : @{@"dim" : @100, @"kelvin" : @6500, @"rgb" : @[ @100, @100, @100 ]}
    };
}

char *ld_request(const char *input) {
    @autoreleasepool {
        NSDictionary *p = engineReply([NSString stringWithUTF8String:input]);
        NSString *op = p[@"op"];
        id data = NSNull.null;
        if ([op isEqual:@"list"]) {
            unsigned step = atomic_load(&powerWrites);
            unsigned offline = step == 1 ? 1 : step == 3 ? 2 : 0;
            NSMutableArray *displays = [NSMutableArray array];
            NSMutableArray *suspended = [NSMutableArray array];
            for (unsigned n = 1; n <= 2; ++n) {
                NSDictionary *screen = screenFixture(n, n == 1);
                if (n == offline)
                    [suspended addObject:[screen dictionaryWithValuesForKeys:@[ @"id", @"uuid", @"name", @"builtin" ]]];
                else
                    [displays addObject:screen];
            }
            data = @{
                @"displays" : displays,
                @"suspended" : suspended,
                @"sync" : @NO,
                @"warning" : NSNull.null,
                @"trial" : @{@"remaining" : NSNull.null, @"notice" : NSNull.null},
                @"library" : @{@"presets" : @{}, @"favorites" : @{}}
            };
        } else if ([@[ @"disconnect", @"disconnectMain", @"reconnect" ] containsObject:op]) {
            applyPowerRequest(p);
            if ([op isEqual:@"disconnectMain"])
                data = @{@"name" : @"LU28R55", @"builtin" : @NO};
        } else if ([op isEqual:@"inspect"]) {
            data = [p[@"id"] isEqual:@1]
                       ? @{@"brightness" : @62,
                           @"errors" : @{}}
                       : @{
                             @"brightness" : @73,
                             @"contrast" : @75,
                             @"volume" : @34,
                             @"mute" : @2,
                             @"input" : @17,
                             @"errors" : @{}
                         };
        } else if (![@[ @"startup", @"topology", @"select", @"quit" ] containsObject:op]) {
            fprintf(stderr, "Unexpected engine operation: %s\n", op.UTF8String);
            exit(2);
        }
        NSData *json = [NSJSONSerialization dataWithJSONObject:@{
            @"ok" : @YES,
            @"data" : data
        }
                                                       options:0
                                                         error:NULL];
        return strdup([[NSString alloc] initWithData:json encoding:NSUTF8StringEncoding].UTF8String);
    }
}
void ld_free(char *s) { free(s); }
void ld_pip(void) { abort(); }

static Desk *desk;
static enum {
    Launch, Open, Closed, Reopen, Collapse, Expand, Expanded,
    DisableBuiltin, RestoreBuiltin, RequestMainOff, WaitForConfirmation, ConfirmMainOff,
    RestoreExternal, CheckRestored,
    Settings, Routed, CheckEnglish, EnglishMenu, CheckChinese,
    TimerMenu, TimerPage, TimerCancel, TimerStart, TimerActive, TimerComplete, Done
} phase;
static CGFloat collapsed;
static NSInteger stable;

static void fail(NSString *reason) {
    NSSize size = desk.popover.contentSize;
    fprintf(stderr, "Menu smoke failed at step %d (%s, %.0f × %.0f): %s\n", phase,
            desk.popover.shown ? "shown" : "closed", size.width, size.height, reason.UTF8String);
    exit(1);
}

// Run just one WebKit probe at a time. Keep the AppKit loop free for layout,
// popover animation, async engine replies and navigation between web views.
static void poll(void);
static void later(void) {
    dispatch_after(dispatch_time(DISPATCH_TIME_NOW, 80 * NSEC_PER_MSEC), dispatch_get_main_queue(), ^{
        poll();
    });
}

static void chooseLanguage(NSString *choice) {
    NSString *js = [NSString stringWithFormat:
        @"(()=>{const el=document.querySelector('#language'); el.value='%@';"
         "el.dispatchEvent(new Event('change',{bubbles:true}));})()", choice];
    [desk.web evaluateJavaScript:js completionHandler:^(id value, NSError *error) {
        if (error)
            fail(error.localizedDescription);
    }];
}

// Wait for the correct online/offline row, main badge and enabled switch before clicking once.
static NSString *clickPower(unsigned display, BOOL online, unsigned mainDisplay) {
    return [NSString stringWithFormat:
        @"(()=>{const b=document.querySelector('[data-%@=\"%u\"] [data-a=%@]');"
         "if(!b?.offsetWidth||b.disabled||b.getAttribute('aria-disabled')==='true'||"
         "b.getAttribute('aria-checked')!=='%@')return false;"
         "if(document.querySelectorAll('[data-screen]').length!==%u||"
         "document.querySelectorAll('[data-saved]').length!==%u||"
         "!document.querySelector('[data-screen=\"%u\"] .label strong'))return false;"
         "b.click();return true})()",
        online ? @"screen" : @"saved", display, online ? @"power" : @"reconnect",
        online ? @"true" : @"false", online ? 2u : 1u, online ? 0u : 1u, mainDisplay];
}

static void poll(void) {
    if (phase == CheckRestored && !desk.popover.shown && !desk.recoveryPanel && atomic_load(&powerWrites) == 4) {
        [desk.item.button performClick:nil];
        later();
        return;
    }
    if (phase == Closed) {
        if (!desk.popover.shown) {
            phase = Reopen;
            [desk.item.button performClick:nil];
        }
        later();
        return;
    }
    if (phase >= DisableBuiltin && phase <= CheckRestored && desk.window.visible)
        fail(@"Display switching opened the hidden main window");
    BOOL main = phase == Launch || phase == Routed || phase == CheckEnglish || phase == CheckChinese ||
                (phase >= TimerPage && phase <= TimerComplete);
    WKWebView *web = main ? desk.web : desk.menuWeb;
    if (!web || web.loading || (!main && !desk.popover.shown)) {
        later();
        return;
    }
    NSString *js;
    switch (phase) {
    case Launch:
        js = @"typeof window.openFromMenu === 'function' && !!document.querySelector('#adj-brightness')";
        break;
    case TimerMenu:
        js = @"(()=>{const q=s=>document.querySelector(s);if(!q('[data-a=sleep]'))return false;"
              "if(!q('[data-a=sleep-preset]'))q('[data-a=sleep]').click();"
              "q('[data-a=sleep-preset][data-minutes=\"15\"]').click();return true})()";
        break;
    case TimerPage:
        js = @"!!document.querySelector('#sleepClock') && !document.querySelector('[data-a=cancel-sleep]').hidden";
        break;
    case TimerCancel:
        js = @"document.querySelector('[data-a=cancel-sleep]').hidden === true";
        break;
    case TimerStart:
        js = @"(()=>{const q=s=>document.querySelector(s);"
              "q('[data-a=sleep-preset][data-v=\"30\"]').click();"
              "q('[data-a=schedule-sleep]').click();return true})()";
        break;
    case TimerActive:
        js = @"!document.querySelector('[data-a=cancel-sleep]').hidden";
        break;
    case TimerComplete:
        js = @"document.querySelector('[data-a=cancel-sleep]').hidden";
        break;
    case Open:
    case Reopen:
        js = @"document.querySelectorAll('[data-screen]').length === 2 && "
              "!!document.querySelector('[data-screen=\"1\"] [data-a=expand]')";
        break;
    case Collapse:
        js = @"(()=>{const b=document.querySelector('[data-screen=\"1\"] [data-a=expand]');"
              "if(!b)return false; if(b.getAttribute('aria-expanded')==='true')b.click();return true})()";
        break;
    case Expand:
        js = @"!!document.querySelector('[data-screen=\"1\"] [data-a=expand][aria-expanded=false]')";
        break;
    case Expanded:
        js = @"!!document.querySelector('[data-screen=\"1\"] input[data-key=brightness]')?.offsetWidth";
        break;
    case DisableBuiltin:
        js = clickPower(1, YES, 2);
        break;
    case RestoreBuiltin:
        js = clickPower(1, NO, 2);
        break;
    case RequestMainOff:
        js = clickPower(2, YES, 2);
        break;
    case WaitForConfirmation:
        js = @"!!document.querySelector('[data-a=confirm-off]:enabled')?.offsetWidth && "
              "!!document.querySelector('[data-screen=\"2\"] .label strong') && "
              "document.querySelectorAll('[data-screen]').length===2";
        break;
    case ConfirmMainOff:
        if (atomic_load(&powerWrites) != 2)
            fail(@"Main display was disabled before confirmation");
        atomic_store(&confirmedMainOff, true);
        js = @"(()=>{const b=document.querySelector('[data-a=confirm-off]:enabled');"
              "if(!b?.offsetWidth)return false;b.click();return true})()";
        break;
    case RestoreExternal:
        if (!desk.recoveryPanel.visible || !desk.restoreButton.enabled ||
            ![desk.restoreButton.toolTip isEqual:@"LU28R55"] ||
            ![desk.recoveryTarget[@"uuid"] isEqual:@"sample-2"]) {
            later();
            return;
        }
        if ([NSProcessInfo.processInfo.arguments containsObject:@"--recovery"]) {
            [desk.popover performClose:nil];
            phase = CheckRestored;
            [desk.restoreButton performClick:nil];
            later();
            return;
        }
        js = clickPower(2, NO, 1);
        break;
    case CheckRestored:
        js = @"document.querySelectorAll('[data-screen] [data-a=power][aria-checked=true]').length===2 && "
              "!!document.querySelector('[data-screen=\"2\"] .label strong') && "
              "!document.querySelector('[data-screen=\"1\"] .label strong,[data-saved],[data-a=confirm-off]') && "
              "!!document.querySelector('[data-screen=\"1\"] [data-a=power]:enabled')";
        break;
    case Settings:
        js = @"(()=>{const b=document.querySelector('[data-a=settings]');"
              "if(!b?.offsetWidth){document.querySelector('[data-a=more]')?.click();return false}"
              "if(b.disabled)return false;b.click();return true})()";
        break;
    case Routed:
        js = @"!!document.querySelector('#language:enabled') && document.querySelector('h1').innerText.includes('设置')";
        break;
    case CheckEnglish:
        js = @"document.documentElement.lang==='en' && document.querySelector('#language:enabled')?.value==='en' "
              "&& document.querySelector('h1').innerText.includes('Settings')";
        break;
    case EnglishMenu:
        js = @"document.documentElement.lang==='en' && "
              "document.querySelector('[data-a=settings]')?.innerText.includes('Settings')";
        break;
    case CheckChinese:
        js = @"document.documentElement.lang==='zh-Hans' && document.querySelector('#language:enabled')?.value==='zh-Hans' "
              "&& document.querySelector('h1').innerText.includes('设置')";
        break;
    default:
        fail(@"Invalid phase");
        return;
    }
    [web evaluateJavaScript:js
          completionHandler:^(id value, NSError *error) {
              if (error)
                  fail(error.localizedDescription);
              if (![value boolValue]) {
                  later();
                  return;
              }
              NSSize size = desk.popover.contentSize;
              if (!main && (fabs(size.width - 282) > 0.5 || size.height <= 0))
                  fail(@"Unexpected popover bounds");
              switch (phase) {
              case Launch:
                  if (desk.item.button.target != desk || desk.item.button.action != @selector(toggleMenu:))
                      fail(@"Missing status button or menu action");
                  [desk.window orderOut:nil];
                  phase = Open;
                  [desk.item.button performClick:nil];
                  break;
              case Open:
                  if (fakeNow) {
                      phase = TimerMenu;
                      break;
                  }
                  phase = Closed;
                  [desk.item.button performClick:nil];
                  break;
              case TimerMenu:
                  phase = TimerPage;
                  [desk openSleepTimer:nil];
                  break;
              case TimerPage:
                  if (![desk.sleepTimer.state[@"sleep"][@"minutes"] isEqual:@15] ||
                      desk.cancelTimerOption.hidden)
                      fail(@"Preset did not reach timer and quick menu");
                  [desk cancelSleepTimer:desk.cancelTimerOption];
                  phase = TimerCancel;
                  break;
              case TimerCancel:
                  if (!desk.cancelTimerOption.hidden || sleepRequests)
                      fail(@"Could not cancel from quick menu");
                  phase = TimerStart;
                  break;
              case TimerStart:
                  phase = TimerActive;
                  break;
              case TimerActive: {
                  if (![desk.sleepTimer.state[@"sleep"][@"minutes"] isEqual:@30])
                      fail(@"Main window did not set 30 minutes");
                  [desk.window orderOut:nil];
                  fakeNow = [fakeNow dateByAddingTimeInterval:1770];
                  [desk.sleepTimer tick];
                  if (!desk.sleepWarning.visible ||
                      ![desk.sleepWarningTitle.stringValue containsString:@"30"])
                      fail(@"No native warning with the window hidden");
                  NSButton *cancel = (NSButton *)desk.sleepWarning.contentView.subviews.lastObject;
                  [cancel performClick:nil];
                  if (sleepRequests || desk.sleepWarning || !desk.cancelTimerOption.hidden)
                      fail(@"Warning cancellation failed");
                  if ([desk.sleepTimer schedule:@{@"mode" : @"daily", @"time" : @"21:30"}])
                      fail(@"Cannot create mock daily timer");
                  NSDictionary *daily = desk.sleepTimer.state[@"sleep"];
                  fakeNow = [NSDate dateWithTimeIntervalSince1970:[daily[@"at"] doubleValue] / 1000.0 - 30];
                  [desk.sleepTimer tick];
                  NSButton *skip = (NSButton *)desk.sleepWarning.contentView.subviews.lastObject;
                  if (!desk.sleepWarning.visible || skip.action != @selector(skipSleepToday:))
                      fail(@"Missing daily skip action");
                  [skip performClick:nil];
                  NSDictionary *next = desk.sleepTimer.state[@"sleep"];
                  if (sleepRequests || desk.sleepWarning || desk.cancelTimerOption.hidden ||
                      ![next[@"skipDate"] isEqual:daily[@"date"]] || [next[@"date"] isEqual:daily[@"date"]])
                      fail(@"Daily skip failed");
                  [desk cancelSleepTimer:desk.cancelTimerOption];
                  if ([desk.sleepTimer schedule:@{@"mode" : @"countdown", @"minutes" : @1}])
                      fail(@"Cannot create final mock timer");
                  fakeNow = [fakeNow dateByAddingTimeInterval:60];
                  [desk.sleepTimer tick];
                  [desk.sleepTimer tick];
                  if (sleepRequests != 1 || !desk.cancelTimerOption.hidden)
                      fail(@"Wrong number of system sleep requests");
                  [desk showPanel];
                  phase = TimerComplete;
                  break;
              }
              case TimerComplete:
                  puts("Timer popover, quick menu, hidden window, warning, cancel, skip and one simulated "
                       "sleep passed.");
                  phase = Done;
                  [NSApp terminate:nil];
                  return;
              case Reopen:
                  phase = Collapse;
                  break;
              case Collapse:
                  phase = Expand;
                  break;
              case Expand:
                  stable = size.height == collapsed ? stable + 1 : 0;
                  collapsed = size.height;
                  if (stable >= 2) {
                      phase = Expanded;
                      [web evaluateJavaScript:
                               @"document.querySelector('[data-screen=\"1\"] [data-a=expand]').click()"
                            completionHandler:^(id result, NSError *err) {
                                if (err)
                                    fail(err.localizedDescription);
                                later();
                            }];
                      return;
                  }
                  break;
              case Expanded:
                  if (size.height > collapsed + 8 && fabs(web.bounds.size.width - 282) <= 0.5 &&
                      fabs(web.bounds.size.height - size.height) <= 1) {
                      printf("Popover %.0f pt, height %.0f -> %.0f pt\n", size.width, collapsed,
                             size.height);
                      phase = DisableBuiltin;
                  }
                  break;
              case DisableBuiltin:
                  phase = RestoreBuiltin;
                  break;
              case RestoreBuiltin:
                  phase = RequestMainOff;
                  break;
              case RequestMainOff:
                  phase = WaitForConfirmation;
                  break;
              case WaitForConfirmation:
                  phase = ConfirmMainOff;
                  break;
              case ConfirmMainOff:
                  phase = RestoreExternal;
                  break;
              case RestoreExternal:
                  phase = CheckRestored;
                  break;
              case CheckRestored:
                  if (atomic_load(&powerWrites) != 4 || desk.window.visible || desk.recoveryPanel)
                      fail(@"Missing display operation or unexpected main window");
                  puts("Hidden window: secondary off/on, confirmed main handoff and restoration passed.");
                  phase = Settings;
                  break;
              case Settings:
                  phase = Routed;
                  break;
              case Routed:
                  if (!desk.popover.shown && desk.window.visible) {
                      phase = CheckEnglish;
                      chooseLanguage(@"en");
                  }
                  break;
              case CheckEnglish:
                  if (!engineEnglish || ![desk.sleepOption.title isEqual:@"Keep Displays Awake"] ||
                      ![desk.secondaryOption.title containsString:@"Secondary"] ||
                      ![desk.selected.title containsString:@"Selected"])
                      fail(@"English quick menu or engine language did not refresh");
                  if (!ld_init_language(0) || ![languageChoice isEqual:@"en"])
                      fail(@"English setting was not saved");
                  phase = EnglishMenu;
                  [desk.item.button performClick:nil];
                  break;
              case EnglishMenu:
                  [desk.popover performClose:nil];
                  phase = CheckChinese;
                  chooseLanguage(@"zh-Hans");
                  break;
              case CheckChinese:
                  if (engineEnglish || ![desk.sleepOption.title isEqual:@"保持屏幕常亮"] ||
                      ![desk.secondaryOption.title containsString:@"副屏"] ||
                      ![desk.selected.title containsString:@"当前"])
                      fail(@"Chinese quick menu or engine language did not refresh");
                  if (ld_init_language(0) || ![languageChoice isEqual:@"zh-Hans"])
                      fail(@"Chinese setting was not saved");
                  phase = Done;
                  puts("Status item, resize, settings, live language switches and stored choices passed.");
                  [NSApp terminate:nil];
                  return;
              default:
                  fail(@"Unexpected completion");
              }
              later();
          }];
}

static void clearTestDefaults(void) {
    @autoreleasepool {
        [languageDefaults removePersistentDomainForName:testDomain];
    }
}

static NSString *fixture(NSString *file) {
    NSError *error = nil;
    NSString *text = [NSString stringWithContentsOfFile:file encoding:NSUTF8StringEncoding error:&error];
    if (!text.length)
        fail(error.localizedDescription ?: @"Empty fixture");
    return text;
}

int main(void) {
    @autoreleasepool {
        [NSApplication sharedApplication];
        [NSApp setActivationPolicy:NSApplicationActivationPolicyAccessory];
        desk = [Desk new];
        testDomain = [@"local.lumadesk.tests." stringByAppendingString:NSUUID.UUID.UUIDString];
        languageDefaults = [[NSUserDefaults alloc] initWithSuiteName:testDomain];
        atexit(clearTestDefaults);
        [languageDefaults setObject:@"zh-Hans" forKey:@"InterfaceLanguage"];
        if ([NSProcessInfo.processInfo.arguments containsObject:@"--timer-test"]) {
            fakeNow = NSDate.date;
            desk.sleepTimer = [[LDSleepTimer alloc] initWithDefaults:languageDefaults
                                                               clock:^NSDate * {
                                                                   return fakeNow;
                                                               }];
        }
        ld_init_language(0);
        NSString *layout = fixture(@"ui/layout.js");
        desk.menuPage = [fixture(@"ui/menu.html") stringByReplacingOccurrencesOfString:@"/*LAYOUT*/"
                                                                            withString:layout];
        NSString *main = [fixture(@"ui/index.html") stringByReplacingOccurrencesOfString:@"/*STYLE*/"
                                                                              withString:fixture(@"ui/app.css")];
        NSString *script = [NSString stringWithFormat:@"%@\n%@", layout, fixture(@"ui/app.js")];
        desk.page = [main stringByReplacingOccurrencesOfString:@"/*SCRIPT*/" withString:script];
        desk.snapshot = @"";
        NSApp.delegate = desk;
        later();
        dispatch_after(dispatch_time(DISPATCH_TIME_NOW, 20 * NSEC_PER_SEC), dispatch_get_main_queue(), ^{
            fail(@"Timed out");
        });
        [NSApp run];
        return phase == Done ? 0 : 1;
    }
}
