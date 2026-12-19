#import <AppKit/AppKit.h>
#import <WebKit/WebKit.h>
#import <Carbon/Carbon.h>
#import <IOKit/pwr_mgt/IOPMLib.h>
#import "sleep_timer.h"

extern int ld_sleep_mac(void);
extern char *ld_request(const char *);
extern void ld_free(char *);
extern void ld_pip(void);
extern void ld_set_english(int english);

// The bundled app and the unbundled CLI share only this app-specific preference.
static NSUserDefaults *languageDefaults;
static NSString *languageChoice = @"system";
static BOOL inEnglish;

static BOOL validLanguage(NSString *choice) {
    return [choice isEqual:@"system"] || [choice isEqual:@"en"] || [choice isEqual:@"zh-Hans"];
}

static BOOL englishFor(NSString *choice) {
    if (![choice isEqual:@"system"])
        return [choice isEqual:@"en"];
    for (NSString *identifier in NSLocale.preferredLanguages) {
        NSString *code = [NSLocale componentsFromLocaleIdentifier:identifier][NSLocaleLanguageCode];
        if ([code isEqual:@"zh"])
            return NO;
        if ([code isEqual:@"en"])
            return YES;
    }
    return YES;
}

int ld_init_language(int allowOverride) {
    @autoreleasepool {
        if (!languageDefaults) {
            NSString *domain = @"local.lumadesk.mac";
            languageDefaults = [NSBundle.mainBundle.bundleIdentifier isEqualToString:domain]
                                   ? NSUserDefaults.standardUserDefaults
                                   : [[NSUserDefaults alloc] initWithSuiteName:domain];
        }
        NSString *choice = [languageDefaults stringForKey:@"InterfaceLanguage"];
        NSString *override = allowOverride ? NSProcessInfo.processInfo.environment[@"LUMADESK_LANGUAGE"] : nil;
        if (validLanguage(override))
            choice = override;
        languageChoice = validLanguage(choice) ? [choice copy] : @"system";
        inEnglish = englishFor(languageChoice);
        return inEnglish;
    }
}

NSString *LDText(NSString *zh, NSString *en) {
    return inEnglish ? en : zh;
}

// Localize the loading view before the async settings request resolves.
static NSString *loadingPage(NSString *html) {
    if (!inEnglish)
        return html;
    NSString *page = [html stringByReplacingOccurrencesOfString:@"<html lang=\"zh-CN\">"
                                                    withString:@"<html lang=\"en\">"];
    return [page stringByReplacingOccurrencesOfString:@">正在检测显示器…<"
                                          withString:@">Detecting displays…<"];
}

static NSString *callEngine(NSString *payload) {
    char *answer = ld_request(payload.UTF8String);
    NSString *result = [NSString stringWithUTF8String:answer];
    ld_free(answer);
    return result;
}

static NSDictionary *engineReply(NSString *result) {
    return [NSJSONSerialization JSONObjectWithData:[result dataUsingEncoding:NSUTF8StringEncoding]
                                           options:0
                                             error:nil];
}

static const CGFloat menuWidth = 282;

@interface Desk : NSObject <NSApplicationDelegate, WKScriptMessageHandlerWithReply, WKNavigationDelegate,
                            NSPopoverDelegate>
@property(strong) NSWindow *window;
@property(strong) WKWebView *web;
@property(strong) NSStatusItem *item;
@property(strong) NSMenu *quickMenu;
@property(strong) NSPopover *popover;
@property(strong) WKWebView *menuWeb;
@property(strong) NSString *menuPage;
@property(strong) NSDictionary *pendingNavigation;
@property(assign) BOOL previewMenu, panelReady, menuChanged, powerBusy;
@property(assign) CGFloat menuHeight;
@property(strong) NSMenuItem *hotOption, *sleepOption, *secondaryOption, *selected;
@property(strong) NSPanel *hud;
@property(strong) NSPanel *recoveryPanel;
@property(strong) NSButton *restoreButton;
@property(strong) NSDictionary *recoveryTarget;
@property(assign) uint64_t hudCount;
@property(strong) NSString *page, *snapshot;
@property(strong) dispatch_queue_t queue;
@property(assign) BOOL hasHotkeys, quitting;
@property(assign) IOPMAssertionID sleepAssertion;
@property(strong) LDSleepTimer *sleepTimer;
@property(strong) NSMenuItem *timerOption, *cancelTimerOption;
@property(strong) NSPanel *sleepWarning;
@property(strong) NSTextField *sleepWarningTitle;
@property(strong) id sleepActivity;
@property(assign) BOOL resumeAwake;
- (void)refreshNow;
- (void)runPower:(NSDictionary *)request fromMenu:(BOOL)fromMenu reply:(void (^)(id, NSString *))reply;
@end

static EventHotKeyRef hotkeys[4];
static OSStatus hotEvent(EventHandlerCallRef ref, EventRef event, void *context) {
    EventHotKeyID hot;
    if (GetEventParameter(event, kEventParamDirectObject, typeEventHotKeyID, NULL, sizeof(hot), NULL,
                          &hot) != noErr ||
        hot.signature != 'LDsk' || hot.id >= 4)
        return eventNotHandledErr;
    Desk *desk = (__bridge Desk *)context;
    [desk.web evaluateJavaScript:[NSString stringWithFormat:@"window.shortcut?.(%u)", hot.id]
               completionHandler:nil];
    return noErr;
}

// React to removals without waiting for the debounced AppKit refresh. Do not
// re-enter Quartz from the callback, which may run on a WindowServer thread.
static void displayChanged(CGDirectDisplayID id, CGDisplayChangeSummaryFlags flags, void *context) {
    if (!(flags & (kCGDisplayRemoveFlag | kCGDisplayDisabledFlag)) ||
        (flags & kCGDisplayBeginConfigurationFlag))
        return;
    dispatch_async(dispatch_get_main_queue(), ^{
        Desk *desk = (Desk *)NSApp.delegate;
        if ([desk isKindOfClass:Desk.class] && !desk.quitting)
            [desk refreshNow];
    });
}

@implementation Desk
- (BOOL)setHotkeys:(BOOL)on {
    for (int i = 0; i < 4; i++)
        if (hotkeys[i]) {
            UnregisterEventHotKey(hotkeys[i]);
            hotkeys[i] = NULL;
        }
    self.hasHotkeys = NO;
    self.hotOption.state = NSControlStateValueOff;
    if (on) {
        const UInt32 codes[] = {kVK_UpArrow, kVK_DownArrow, kVK_RightArrow, kVK_LeftArrow};
        for (unsigned i = 0; i < 4; i++) {
            OSStatus s = RegisterEventHotKey(codes[i], controlKey | optionKey, (EventHotKeyID){'LDsk', i},
                                             GetApplicationEventTarget(), 0, &hotkeys[i]);
            if (s != noErr) {
                [self setHotkeys:NO];
                return NO;
            }
        }
        self.hasHotkeys = YES;
        self.hotOption.state = NSControlStateValueOn;
    }
    return YES;
}
- (BOOL)stayAwake:(BOOL)on {
    if (on && !_sleepAssertion) {
        NSString *reason = LDText(@"LumaDesk · 保持屏幕常亮", @"LumaDesk · Keep displays awake");
        IOReturn rc = IOPMAssertionCreateWithName(kIOPMAssertionTypePreventUserIdleDisplaySleep,
                                                  kIOPMAssertionLevelOn, (__bridge CFStringRef)reason,
                                                  &_sleepAssertion);
        if (rc != kIOReturnSuccess)
            return NO;
    } else if (!on && _sleepAssertion) {
        if (IOPMAssertionRelease(_sleepAssertion) != kIOReturnSuccess)
            return NO;
        _sleepAssertion = kIOPMNullAssertionID;
    }
    self.sleepOption.state = _sleepAssertion ? NSControlStateValueOn : NSControlStateValueOff;
    return YES;
}
- (void)showHUD:(NSDictionary *)result key:(NSString *)key {
    NSDictionary *values = result[@"data"];
    NSNumber *screenId = values[@"id"];
    NSScreen *forScreen = NSScreen.mainScreen;
    for (NSScreen *screen in NSScreen.screens) {
        if ([screen.deviceDescription[@"NSScreenNumber"] isEqual:screenId])
            forScreen = screen;
    }
    if (!forScreen)
        return;
    BOOL ok = [result[@"ok"] boolValue];
    if (!self.hud) {
        self.hud = [[NSPanel alloc]
            initWithContentRect:NSMakeRect(0, 0, 320, 74)
                      styleMask:NSWindowStyleMaskBorderless | NSWindowStyleMaskNonactivatingPanel
                        backing:NSBackingStoreBuffered
                          defer:NO];
        self.hud.level = NSStatusWindowLevel;
        self.hud.hidesOnDeactivate = NO;
        self.hud.backgroundColor = NSColor.clearColor;
        self.hud.opaque = NO;
        self.hud.ignoresMouseEvents = YES;
        self.hud.hasShadow = YES;
        self.hud.collectionBehavior =
            NSWindowCollectionBehaviorCanJoinAllSpaces | NSWindowCollectionBehaviorFullScreenAuxiliary;
    }
    NSVisualEffectView *box = [[NSVisualEffectView alloc] initWithFrame:NSMakeRect(0, 0, 320, 74)];
    box.blendingMode = NSVisualEffectBlendingModeBehindWindow;
    box.material = NSVisualEffectMaterialHUDWindow;
    box.state = NSVisualEffectStateActive;
    box.wantsLayer = YES;
    box.layer.cornerRadius = 16;
    box.layer.masksToBounds = YES;
    NSString *label = [key isEqual:@"volume"] ? LDText(@"音量", @"Volume") : LDText(@"亮度", @"Brightness");
    NSString *title =
        ok ? [NSString stringWithFormat:@"%@   ·   %@  %@%%", values[@"name"], label, values[@"value"]]
           : result[@"error"];
    NSTextField *text = [NSTextField labelWithString:title ?: LDText(@"无法调整", @"Could not adjust display")];
    text.font = [NSFont systemFontOfSize:14 weight:NSFontWeightMedium];
    text.alignment = NSTextAlignmentCenter;
    text.frame = ok ? NSMakeRect(12, 35, 296, 21) : NSMakeRect(12, 10, 296, 51);
    text.lineBreakMode = ok ? NSLineBreakByTruncatingMiddle : NSLineBreakByCharWrapping;
    [box addSubview:text];
    if (ok) {
        NSProgressIndicator *p = [[NSProgressIndicator alloc] initWithFrame:NSMakeRect(25, 15, 270, 12)];
        p.indeterminate = NO;
        p.minValue = 0;
        p.maxValue = 100;
        p.doubleValue = [values[@"value"] doubleValue];
        [box addSubview:p];
    }
    self.hud.contentView = box;
    NSRect frame = forScreen.visibleFrame;
    [self.hud setFrameOrigin:NSMakePoint(NSMidX(frame) - 160, NSMinY(frame) + 70)];
    [self.hud orderFrontRegardless];
    uint64_t count = ++_hudCount;
    dispatch_after(dispatch_time(DISPATCH_TIME_NOW, (ok ? 1200 : 2700) * NSEC_PER_MSEC),
                   dispatch_get_main_queue(), ^{
                       if (self.hudCount == count)
                           [self.hud orderOut:nil];
                   });
}
- (void)hotToggle:(id)sender {
    [self.web evaluateJavaScript:@"window.toggleSystem?.('hotkeys')" completionHandler:nil];
}
- (void)sleepToggle:(id)sender {
    [self.web evaluateJavaScript:@"window.toggleSystem?.('awake')" completionHandler:nil];
}
- (NSDictionary *)preferences {
    NSMutableDictionary *prefs = [@{
        @"hotkeys" : @(self.hasHotkeys),
        @"awake" : @(self.sleepAssertion != 0 || self.resumeAwake),
        @"language" : languageChoice,
        @"locale" : LDText(@"zh-Hans", @"en")
    } mutableCopy];
    [prefs
        addEntriesFromDictionary:self.sleepTimer.state ?: @{@"sleep" : NSNull.null, @"sleepRevision" : @0}];
    return prefs;
}
- (void)openSleepTimer:(id)sender {
    [self navigate:@{@"page" : @"sleep"}];
}
- (void)cancelSleepTimer:(id)sender {
    NSString *identifier = [sender isKindOfClass:NSButton.class]
                               ? [(NSButton *)sender cell].representedObject
                               : [sender representedObject];
    NSString *reason = [self.sleepTimer cancel:identifier];
    if (reason)
        [self showHUD:@{@"ok" : @NO, @"error" : reason} key:@"sleep"];
}
- (void)refreshTimerMenu {
    id plan = self.sleepTimer.state[@"sleep"];
    BOOL active = [plan isKindOfClass:NSDictionary.class];
    NSString *title = LDText(@"睡眠定时…", @"Sleep timer…");
    if (active) {
        NSString *when = [plan[@"mode"] isEqual:@"daily"] ? LDText(@"每天", @"Daily") : plan[@"date"];
        title = [NSString
            stringWithFormat:LDText(@"睡眠定时 · %@ %@…", @"Sleep timer · %@ %@…"), when, plan[@"time"]];
    }
    self.timerOption.title = title;
    self.cancelTimerOption.hidden = !active;
    self.cancelTimerOption.representedObject = active ? plan[@"id"] : nil;
    if (active && !self.sleepActivity)
        self.sleepActivity = [NSProcessInfo.processInfo
            beginActivityWithOptions:NSActivityUserInitiatedAllowingIdleSystemSleep
                              reason:@"LumaDesk sleep timer"];
    if (!active && self.sleepActivity) {
        [NSProcessInfo.processInfo endActivity:self.sleepActivity];
        self.sleepActivity = nil;
    }
}
- (void)sendSleepPreferences {
    NSDictionary *args = @{@"prefs" : self.preferences};
    for (WKWebView *view in self.menuWeb ? @[ self.web, self.menuWeb ] : @[ self.web ]) {
        [view callAsyncJavaScript:@"window.sleepTimerChanged?.(prefs)"
                        arguments:args
                          inFrame:nil
                   inContentWorld:WKContentWorld.pageWorld
                completionHandler:nil];
    }
}
- (void)hideSleepWarning {
    [self.sleepWarning orderOut:nil];
    self.sleepWarning = nil;
    self.sleepWarningTitle = nil;
}
- (void)showSleepWarning:(NSInteger)seconds {
    if (self.quitting || !NSScreen.screens.count)
        return;
    if (!self.sleepWarning) {
        NSPanel *panel = [[NSPanel alloc]
            initWithContentRect:NSMakeRect(0, 0, 388, 108)
                      styleMask:NSWindowStyleMaskNonactivatingPanel | NSWindowStyleMaskTitled |
                                NSWindowStyleMaskFullSizeContentView
                        backing:NSBackingStoreBuffered
                          defer:NO];
        self.sleepWarning = panel;
        panel.title = LDText(@"LumaDesk 睡眠定时", @"LumaDesk sleep timer");
        panel.titleVisibility = NSWindowTitleHidden;
        panel.titlebarAppearsTransparent = YES;
        panel.level = NSStatusWindowLevel;
        panel.movableByWindowBackground = YES;
        panel.hidesOnDeactivate = NO;
        panel.collectionBehavior =
            NSWindowCollectionBehaviorCanJoinAllSpaces | NSWindowCollectionBehaviorFullScreenAuxiliary;
        NSImageView *icon = [[NSImageView alloc] initWithFrame:NSMakeRect(18, 56, 30, 30)];
        icon.image = [NSImage imageWithSystemSymbolName:@"moon.zzz.fill" accessibilityDescription:nil];
        icon.symbolConfiguration =
            [NSImageSymbolConfiguration configurationWithPointSize:22 weight:NSFontWeightMedium];
        icon.contentTintColor = NSColor.systemTealColor;
        [panel.contentView addSubview:icon];
        self.sleepWarningTitle = [NSTextField labelWithString:@""];
        self.sleepWarningTitle.font = [NSFont monospacedDigitSystemFontOfSize:15
                                                                       weight:NSFontWeightSemibold];
        self.sleepWarningTitle.frame = NSMakeRect(58, 60, 320, 22);
        [panel.contentView addSubview:self.sleepWarningTitle];
        NSDictionary *plan = self.sleepTimer.state[@"sleep"];
        BOOL daily = [plan[@"mode"] isEqual:@"daily"];
        NSButton *cancel = [NSButton buttonWithTitle:daily ? LDText(@"取消每天定时", @"Cancel daily timer")
                                                           : LDText(@"取消睡眠定时", @"Cancel sleep timer")
                                              target:self
                                              action:@selector(cancelSleepTimer:)];
        cancel.cell.representedObject = plan[@"id"];
        cancel.frame = NSMakeRect(202, 12, 172, 32);
        [panel.contentView addSubview:cancel];
        if (daily) {
            NSButton *skip = [NSButton buttonWithTitle:LDText(@"跳过本次", @"Skip this time")
                                                target:self
                                                action:@selector(skipSleepToday:)];
            skip.cell.representedObject = plan[@"id"];
            skip.frame = NSMakeRect(57, 12, 138, 32);
            [panel.contentView addSubview:skip];
        }
        NSRect bounds = NSScreen.screens.firstObject.visibleFrame;
        [panel setFrameOrigin:NSMakePoint(NSMaxX(bounds) - NSWidth(panel.frame) - 18,
                                          NSMaxY(bounds) - NSHeight(panel.frame) - 16)];
        [panel orderFrontRegardless];
    }
    self.sleepWarningTitle.stringValue = [NSString
        stringWithFormat:LDText(@"Mac 将在 %ld 秒后睡眠", @"Mac will sleep in %ld seconds"), (long)seconds];
}
- (void)skipSleepToday:(NSButton *)sender {
    [self.sleepTimer skipToday:sender.cell.representedObject];
}
- (void)restoreAwakeAfterSleep {
    if (!self.resumeAwake || self.quitting)
        return;
    self.resumeAwake = NO;
    if (![self stayAwake:YES])
        [self showHUD:@{
            @"ok" : @NO,
            @"error" : LDText(@"未能恢复保持常亮。", @"Could not restore Keep Awake.")
        }
                  key:@"sleep"];
    [self sendSleepPreferences];
}
- (void)requestTimedSleep {
    if (self.quitting || self.snapshot.length)
        return;
    if (self.sleepAssertion && [self stayAwake:NO])
        self.resumeAwake = YES;
    int result = ld_sleep_mac();
    if (result != 0) {
        [self restoreAwakeAfterSleep];
        NSString *message =
            [NSString stringWithFormat:LDText(@"macOS 未接受睡眠请求（0x%08x）",
                                              @"macOS rejected the sleep request (0x%08x)."),
                                       (unsigned)result];
        [self showHUD:@{@"ok" : @NO, @"error" : message} key:@"sleep"];
    } else if (self.resumeAwake) {
        // A successful request can still be vetoed before the Mac goes to sleep.
        [self performSelector:@selector(restoreAwakeAfterSleep) withObject:nil afterDelay:15];
    }
}
- (void)macWillSleep:(NSNotification *)note {
    [self.sleepTimer willSleep];
    [self hideSleepWarning];
}
- (void)macDidWake:(NSNotification *)note {
    [self restoreAwakeAfterSleep];
    [self.sleepTimer didWake];
    [self refresh:note];
}
- (void)timeChanged:(NSNotification *)note {
    [self.sleepTimer clockChanged];
}
- (void)setupSleepTimer {
    if (!self.sleepTimer)
        self.sleepTimer = [[LDSleepTimer alloc] initWithDefaults:languageDefaults clock:nil];
    __weak Desk *weakSelf = self;
    self.sleepTimer.onChange = ^{
        [weakSelf hideSleepWarning];
        [weakSelf refreshTimerMenu];
        [weakSelf sendSleepPreferences];
    };
    self.sleepTimer.onWarning = ^(NSInteger seconds) {
        [weakSelf showSleepWarning:seconds];
    };
    self.sleepTimer.onFire = ^{
        [weakSelf requestTimedSleep];
    };
    [NSWorkspace.sharedWorkspace.notificationCenter addObserver:self
                                                       selector:@selector(macWillSleep:)
                                                           name:NSWorkspaceWillSleepNotification
                                                         object:nil];
    [NSWorkspace.sharedWorkspace.notificationCenter addObserver:self
                                                       selector:@selector(macDidWake:)
                                                           name:NSWorkspaceDidWakeNotification
                                                         object:nil];
    for (NSString *name in @[ NSSystemClockDidChangeNotification, NSSystemTimeZoneDidChangeNotification ])
        [NSNotificationCenter.defaultCenter addObserver:self
                                               selector:@selector(timeChanged:)
                                                   name:name
                                                 object:nil];
    [self.sleepTimer tick];
}
- (void)showPanel {
    [NSApp activateIgnoringOtherApps:YES];
    [self.window makeKeyAndOrderFront:nil];
}
- (void)show:(id)sender {
    [self showPanel];
    [self refresh:nil];
}
- (void)manageSecondary:(id)sender {
    if (self.quitting || self.powerBusy || !self.secondaryOption.enabled)
        return;
    NSDictionary *expected = self.secondaryOption.representedObject;
    if (!expected)
        return;
    [self showPanel];
    // A menu from before a handoff must never toggle the new secondary by mistake.
    [self.web callAsyncJavaScript:@"return await window.manageSecondary(expected)"
                        arguments:@{@"expected" : expected}
                          inFrame:nil
                   inContentWorld:WKContentWorld.pageWorld
                completionHandler:^(id result, NSError *error) {
                    if (error)
                        [self refresh:nil];
                }];
}
- (void)change:(NSMenuItem *)sender {
    [self.web evaluateJavaScript:[NSString stringWithFormat:@"window.shortcut?.(%ld)", (long)sender.tag]
               completionHandler:nil];
}
- (void)pip:(id)sender {
    ld_pip();
}
- (void)refresh:(id)note {
    [NSObject cancelPreviousPerformRequestsWithTarget:self selector:@selector(refreshNow) object:nil];
    [self performSelector:@selector(refreshNow) withObject:nil afterDelay:.38];
}
- (void)refreshNow {
    if (self.quitting || self.snapshot.length)
        return;
    dispatch_async(self.queue, ^{
        // Recovery after a cable change or wake must work even with no web process.
        callEngine(@"{\"op\":\"topology\"}");
        dispatch_async(dispatch_get_main_queue(), ^{
            if (self.quitting)
                return;
            [self.web evaluateJavaScript:@"window.rescan?.()" completionHandler:nil];
            if (self.popover.shown)
                [self.menuWeb evaluateJavaScript:@"window.reloadMenu?.()" completionHandler:nil];
        });
    });
}
- (WKWebView *)makeView:(NSRect)frame {
    WKWebViewConfiguration *config = [WKWebViewConfiguration new];
    config.websiteDataStore = WKWebsiteDataStore.nonPersistentDataStore;
    [config.userContentController addScriptMessageHandlerWithReply:self
                                                      contentWorld:WKContentWorld.pageWorld
                                                              name:@"desk"];
    WKWebView *view = [[WKWebView alloc] initWithFrame:frame configuration:config];
    view.navigationDelegate = self;
    return view;
}
- (void)navigate:(NSDictionary *)request {
    // Opening the menu on launch can race the initial display scan.
    self.menuChanged = NO;
    [self.popover performClose:nil];
    [self showPanel];
    if (!self.panelReady) {
        self.pendingNavigation = request;
        return;
    }
    [self.web callAsyncJavaScript:@"return await window.openFromMenu(request)"
                        arguments:@{@"request" : request}
                          inFrame:nil
                   inContentWorld:WKContentWorld.pageWorld
                completionHandler:nil];
}
- (void)resizeMenu {
    NSScreen *screen = self.item.button.window.screen ?: NSScreen.mainScreen;
    CGFloat limit = MAX(160, NSHeight(screen.visibleFrame) - 32);
    self.popover.contentSize = NSMakeSize(menuWidth, MIN(limit, self.menuHeight));
}
- (void)toggleMenu:(id)sender {
    if (self.quitting)
        return;
    NSStatusBarButton *button = self.item.button;
    NSEvent *event = sender ? NSApp.currentEvent : nil;
    BOOL quick = event.type == NSEventTypeRightMouseUp || (event.modifierFlags & NSEventModifierFlagControl);
    BOOL settings = event.modifierFlags & NSEventModifierFlagOption;
    if (self.popover.shown) {
        [self.popover performClose:nil];
        if (!quick && !settings)
            return;
    }
    if (quick) {
        [self.quickMenu popUpMenuPositioningItem:nil
                                      atLocation:NSMakePoint(0, NSMaxY(button.bounds) + 4)
                                          inView:button];
        return;
    }
    if (settings) {
        [self navigate:@{@"page" : @"settings"}];
        return;
    }
    if (!self.popover) {
        self.menuHeight = 500;
        self.popover = [NSPopover new];
        self.popover.delegate = self;
        self.popover.behavior = NSPopoverBehaviorTransient;
        self.popover.animates = NO;
        NSViewController *content = [NSViewController new];
        self.menuWeb = [self makeView:NSMakeRect(0, 0, menuWidth, self.menuHeight)];
        self.menuWeb.underPageBackgroundColor = NSColor.clearColor;
        [self.menuWeb setValue:@NO forKey:@"drawsBackground"];
        content.view = self.menuWeb;
        self.popover.contentViewController = content;
        [self.menuWeb loadHTMLString:loadingPage(self.menuPage) baseURL:nil];
    } else {
        [self.menuWeb evaluateJavaScript:@"window.reloadMenu?.()" completionHandler:nil];
    }
    [self resizeMenu];
    [self.popover showRelativeToRect:button.bounds ofView:button preferredEdge:NSRectEdgeMinY];
    [button highlight:YES];
    [self.menuWeb.window makeKeyWindow];
}
- (void)popoverDidClose:(NSNotification *)note {
    [self.item.button highlight:NO];
    [self.menuWeb evaluateJavaScript:@"window.dismissPower?.()" completionHandler:nil];
    if (self.menuChanged && !self.quitting) {
        self.menuChanged = NO;
        [self.web evaluateJavaScript:@"window.rescan?.()" completionHandler:nil];
    }
}
- (void)openSettings:(id)sender {
    [self navigate:@{@"page" : @"settings"}];
}
// A change of primary display can remove the old popover anchor. The new
// display's menu bar can also be too narrow to accommodate the status item.
- (void)dismissRecovery:(id)sender {
    [self.recoveryPanel orderOut:nil];
    self.recoveryPanel = nil;
    self.restoreButton = nil;
    self.recoveryTarget = nil;
}
- (void)restorePrevious:(id)sender {
    if (!self.quitting && !self.powerBusy && sender == self.restoreButton && self.recoveryTarget)
        [self runPower:self.recoveryTarget fromMenu:NO reply:nil];
}
- (void)offerRecovery:(NSDictionary *)request info:(id)info {
    [self dismissRecovery:nil];
    if (![info isKindOfClass:NSDictionary.class] || !request[@"id"] || !request[@"uuid"])
        return;
    NSScreen *screen = NSScreen.screens.firstObject;
    if (!screen)
        return;
    self.recoveryTarget = @{@"op" : @"reconnect", @"id" : request[@"id"], @"uuid" : request[@"uuid"]};
    NSPanel *panel = [[NSPanel alloc] initWithContentRect:NSMakeRect(0, 0, 346, 86)
                                                styleMask:NSWindowStyleMaskNonactivatingPanel |
                                                          NSWindowStyleMaskTitled | NSWindowStyleMaskFullSizeContentView
                                                  backing:NSBackingStoreBuffered defer:NO];
    self.recoveryPanel = panel;
    panel.titleVisibility = NSWindowTitleHidden;
    panel.titlebarAppearsTransparent = YES;
    panel.movableByWindowBackground = YES;
    panel.level = NSFloatingWindowLevel;
    panel.hidesOnDeactivate = NO;
    panel.collectionBehavior = NSWindowCollectionBehaviorMoveToActiveSpace | NSWindowCollectionBehaviorFullScreenAuxiliary;
    NSString *name = [info[@"builtin"] boolValue] ? LDText(@"内建显示器", @"Built-in Display") : info[@"name"];
    panel.title = [NSString stringWithFormat:LDText(@"%@ 已关闭", @"%@ is off"), name];
    NSTextField *label = [NSTextField labelWithString:panel.title];
    label.font = [NSFont systemFontOfSize:14 weight:NSFontWeightSemibold];
    label.lineBreakMode = NSLineBreakByTruncatingMiddle;
    label.frame = NSMakeRect(16, 51, 314, 20);
    [panel.contentView addSubview:label];
    NSButton *dismiss = [NSButton buttonWithTitle:LDText(@"保持关闭", @"Keep Off") target:self action:@selector(dismissRecovery:)];
    self.restoreButton = [NSButton buttonWithTitle:LDText(@"重新打开", @"Turn Back On") target:self action:@selector(restorePrevious:)];
    self.restoreButton.toolTip = name;
    self.restoreButton.bezelColor = NSColor.controlAccentColor;
    dismiss.frame = NSMakeRect(10, 9, 158, 32);
    self.restoreButton.frame = NSMakeRect(173, 9, 163, 32);
    [panel.contentView addSubview:dismiss];
    [panel.contentView addSubview:self.restoreButton];
    NSRect bounds = screen.visibleFrame;
    [panel setFrameOrigin:NSMakePoint(NSMidX(bounds) - NSWidth(panel.frame) / 2, NSMinY(bounds) + 48)];
    [panel orderFrontRegardless];
}
- (void)runPower:(NSDictionary *)request fromMenu:(BOOL)fromMenu reply:(void (^)(id, NSString *))reply {
    if (self.powerBusy || self.quitting) {
        if (reply)
            reply(nil, LDText(@"正在切换显示器，请稍后重试", @"A display is switching. Try again shortly."));
        return;
    }
    NSData *data = [NSJSONSerialization dataWithJSONObject:request options:0 error:nil];
    if (!data) {
        if (reply)
            reply(nil, LDText(@"命令格式无效", @"Invalid command format"));
        return;
    }
    NSString *payload = [[NSString alloc] initWithData:data encoding:NSUTF8StringEncoding];
    self.powerBusy = YES;
    self.restoreButton.enabled = NO;
    self.secondaryOption.enabled = NO;
    dispatch_async(self.queue, ^{
        NSString *result = callEngine(payload);
        dispatch_async(dispatch_get_main_queue(), ^{
            self.powerBusy = NO;
            self.restoreButton.enabled = YES;
            NSDictionary *response = engineReply(result);
            NSString *op = request[@"op"];
            if (!self.quitting) {
                if ([response[@"ok"] boolValue]) {
                    if (!self.snapshot.length && [op isEqual:@"disconnectMain"])
                        [self offerRecovery:request info:response[@"data"]];
                    if ([op isEqual:@"reconnect"] && [request[@"uuid"] isEqual:self.recoveryTarget[@"uuid"]])
                        [self dismissRecovery:nil];
                } else if (!reply || (fromMenu && !self.popover.shown)) {
                    [self showHUD:response key:op];
                }
                if (fromMenu || !reply)
                    [self.web evaluateJavaScript:@"window.powerChanged?.()" completionHandler:nil];
                if (!fromMenu && self.popover.shown)
                    [self.menuWeb evaluateJavaScript:@"window.reloadMenu?.()" completionHandler:nil];
            }
            if (reply)
                reply(result, nil);
        });
    });
}
- (void)menus {
    NSMenu *main = [NSMenu new];
    NSMenu *app = [NSMenu new];
    [[main addItemWithTitle:@"LumaDesk" action:NULL keyEquivalent:@""] setSubmenu:app];
    [app addItemWithTitle:LDText(@"设置…", @"Settings…") action:@selector(openSettings:) keyEquivalent:@","].target = self;
    [app addItemWithTitle:LDText(@"睡眠定时…", @"Sleep timer…")
                   action:@selector(openSleepTimer:)
            keyEquivalent:@"2"]
        .target = self;
    [app addItemWithTitle:LDText(@"显示控制面板", @"Show Control Panel") action:@selector(show:) keyEquivalent:@"1"].target = self;
    [app addItemWithTitle:LDText(@"重新检测显示器", @"Detect Displays") action:@selector(refresh:) keyEquivalent:@"r"].target = self;
    [app addItem:NSMenuItem.separatorItem];
    [app addItemWithTitle:LDText(@"隐藏 LumaDesk", @"Hide LumaDesk") action:@selector(hide:) keyEquivalent:@"h"];
    [app addItemWithTitle:LDText(@"退出 LumaDesk", @"Quit LumaDesk") action:@selector(terminate:) keyEquivalent:@"q"];
    NSMenu *edit = [[NSMenu alloc] initWithTitle:LDText(@"编辑", @"Edit")];
    [[main addItemWithTitle:LDText(@"编辑", @"Edit") action:NULL keyEquivalent:@""] setSubmenu:edit];
    [edit addItemWithTitle:LDText(@"撤销", @"Undo") action:@selector(undo:) keyEquivalent:@"z"];
    [edit addItemWithTitle:LDText(@"剪切", @"Cut") action:@selector(cut:) keyEquivalent:@"x"];
    [edit addItemWithTitle:LDText(@"复制", @"Copy") action:@selector(copy:) keyEquivalent:@"c"];
    [edit addItemWithTitle:LDText(@"粘贴", @"Paste") action:@selector(paste:) keyEquivalent:@"v"];
    [edit addItemWithTitle:LDText(@"全选", @"Select All") action:@selector(selectAll:) keyEquivalent:@"a"];
    NSMenu *window = [[NSMenu alloc] initWithTitle:LDText(@"窗口", @"Window")];
    [[main addItemWithTitle:LDText(@"窗口", @"Window") action:NULL keyEquivalent:@""] setSubmenu:window];
    [window addItemWithTitle:LDText(@"最小化", @"Minimize") action:@selector(performMiniaturize:) keyEquivalent:@"m"];
    [window addItemWithTitle:LDText(@"关闭窗口", @"Close Window") action:@selector(performClose:) keyEquivalent:@"w"];
    NSApp.mainMenu = main;
    if (!self.item) {
        self.item = [NSStatusBar.systemStatusBar statusItemWithLength:NSVariableStatusItemLength];
        self.item.button.target = self;
        self.item.button.action = @selector(toggleMenu:);
        [self.item.button sendActionOn:NSEventMaskLeftMouseUp | NSEventMaskRightMouseUp];
        EventTypeSpec event = {kEventClassKeyboard, kEventHotKeyPressed};
        InstallApplicationEventHandler(hotEvent, 1, &event, (__bridge void *)self, NULL);
    }
    self.item.button.image = [NSImage imageWithSystemSymbolName:@"display"
                                       accessibilityDescription:@"LumaDesk"];
    self.item.button.toolTip = LDText(@"LumaDesk · 右键打开快捷菜单，⌥ 点击打开设置", @"LumaDesk · Right-click for shortcuts, Option-click for settings");
    NSMenu *quick = [NSMenu new];
    // Keep AppKit's responder-chain validation from re-enabling the secondary
    // display command when there is no safe target.
    quick.autoenablesItems = NO;
    [quick addItemWithTitle:LDText(@"打开 LumaDesk", @"Open LumaDesk") action:@selector(show:) keyEquivalent:@""].target = self;
    [quick addItem:NSMenuItem.separatorItem];
    self.selected = [quick addItemWithTitle:LDText(@"当前所选显示器", @"Selected Display") action:NULL keyEquivalent:@""];
    self.selected.enabled = NO;
    NSArray *labels = @[ LDText(@"提高亮度  5%", @"Increase Brightness  5%"), LDText(@"降低亮度  5%", @"Decrease Brightness  5%"), LDText(@"提高音量  5%", @"Increase Volume  5%"), LDText(@"降低音量  5%", @"Decrease Volume  5%") ];
    for (NSInteger i = 0; i < 4; i++) {
        NSMenuItem *it = [quick addItemWithTitle:labels[i] action:@selector(change:) keyEquivalent:@""];
        it.tag = i;
        it.target = self;
    }
    [quick addItem:NSMenuItem.separatorItem];
    self.hotOption = [quick addItemWithTitle:LDText(@"全局快捷键  ⌃⌥ + 方向键", @"Global Shortcuts  ⌃⌥ + Arrow Keys")
                                      action:@selector(hotToggle:)
                               keyEquivalent:@""];
    self.sleepOption = [quick addItemWithTitle:LDText(@"保持屏幕常亮", @"Keep Displays Awake")
                                        action:@selector(sleepToggle:)
                                 keyEquivalent:@""];
    self.hotOption.target = self;
    self.sleepOption.target = self;
    self.timerOption = [quick addItemWithTitle:@"" action:@selector(openSleepTimer:) keyEquivalent:@""];
    self.timerOption.target = self;
    self.cancelTimerOption = [quick addItemWithTitle:LDText(@"取消睡眠定时", @"Cancel sleep timer")
                                              action:@selector(cancelSleepTimer:)
                                       keyEquivalent:@""];
    self.cancelTimerOption.target = self;
    [self refreshTimerMenu];
    self.secondaryOption = [quick addItemWithTitle:LDText(@"副屏", @"Secondary Display")
                                            action:@selector(manageSecondary:)
                                     keyEquivalent:@""];
    self.secondaryOption.target = self;
    self.secondaryOption.enabled = NO;
    [quick addItemWithTitle:LDText(@"打开画中画…", @"Picture in Picture…") action:@selector(pip:) keyEquivalent:@""].target = self;
    [quick addItem:NSMenuItem.separatorItem];
    [quick addItemWithTitle:LDText(@"退出 LumaDesk", @"Quit LumaDesk") action:@selector(terminate:) keyEquivalent:@"q"];
    self.quickMenu = quick;
    self.hotOption.state = self.hasHotkeys ? NSControlStateValueOn : NSControlStateValueOff;
    self.sleepOption.state = self.sleepAssertion ? NSControlStateValueOn : NSControlStateValueOff;
}
- (void)applicationDidFinishLaunching:(NSNotification *)notification {
    self.queue = dispatch_queue_create("local.lumadesk.commands", DISPATCH_QUEUE_SERIAL);
    BOOL startMenu = [NSProcessInfo.processInfo.arguments containsObject:@"--menu"];
    self.previewMenu = self.snapshot.length && startMenu;
    if (self.previewMenu)
        self.page = [self.menuPage stringByReplacingOccurrencesOfString:@"<body>"
                                                            withString:@"<body class='preview'>"];
    NSRect frame = self.previewMenu ? NSMakeRect(0, 0, menuWidth, 540) : NSMakeRect(0, 0, 890, 650);
    self.web = [self makeView:frame];
    self.window =
        [[NSWindow alloc] initWithContentRect:frame
                                    styleMask:NSWindowStyleMaskTitled | NSWindowStyleMaskClosable |
                                              NSWindowStyleMaskMiniaturizable | NSWindowStyleMaskResizable
                                      backing:NSBackingStoreBuffered
                                        defer:NO];
    self.window.title = @"LumaDesk";
    self.window.releasedWhenClosed = NO;
    if (!self.previewMenu)
        self.window.contentMinSize = NSMakeSize(780, 525);
    self.window.contentView = self.web;
    [self.window center];
    if (!self.snapshot.length) {
        [self setupSleepTimer];
        [self menus];
        if ([NSProcessInfo.processInfo.arguments containsObject:@"--awake"])
            [self stayAwake:YES];
        [NSNotificationCenter.defaultCenter addObserver:self
                                               selector:@selector(refresh:)
                                                   name:NSApplicationDidChangeScreenParametersNotification
                                                 object:nil];
        [NSWorkspace.sharedWorkspace.notificationCenter addObserver:self
                                                           selector:@selector(refresh:)
                                                               name:NSWorkspaceScreensDidWakeNotification
                                                             object:nil];
        // The same serial queue processes the web view's first list request.
        dispatch_async(self.queue, ^{
            callEngine(@"{\"op\":\"startup\"}");
        });
        CGDisplayRegisterReconfigurationCallback(displayChanged, NULL);
        if (startMenu)
            [self performSelector:@selector(toggleMenu:) withObject:nil afterDelay:.15];
        else {
            [self.window makeKeyAndOrderFront:nil];
            [NSApp activateIgnoringOtherApps:YES];
        }
    } else {
        dispatch_async(self.queue, ^{
            callEngine(@"{\"op\":\"previewStartup\"}");
        });
        dispatch_after(dispatch_time(DISPATCH_TIME_NOW, 15 * NSEC_PER_SEC), dispatch_get_main_queue(), ^{
            fprintf(stderr, "%s\n", LDText(@"预览超时", @"Preview timed out").UTF8String);
            exit(2);
        });
    }
    [self.web loadHTMLString:loadingPage(self.page) baseURL:nil];
}
- (void)webView:(WKWebView *)view
    decidePolicyForNavigationAction:(WKNavigationAction *)action
                    decisionHandler:(void (^)(WKNavigationActionPolicy))decisionHandler {
    decisionHandler([action.request.URL.scheme isEqual:@"about"] ? WKNavigationActionPolicyAllow
                                                                 : WKNavigationActionPolicyCancel);
}
- (void)webViewWebContentProcessDidTerminate:(WKWebView *)view {
    if (view == self.web) {
        self.panelReady = NO;
        self.secondaryOption.enabled = NO;
    }
    [view loadHTMLString:loadingPage(view == self.menuWeb ? self.menuPage : self.page) baseURL:nil];
}
- (void)savePreview {
    // WKWebView renders its own page. No screen capture or user desktop access.
    dispatch_after(dispatch_time(DISPATCH_TIME_NOW, 350 * NSEC_PER_MSEC), dispatch_get_main_queue(), ^{
        [self.web takeSnapshotWithConfiguration:nil
                              completionHandler:^(NSImage *image, NSError *error) {
                                  NSBitmapImageRep *bitmap =
                                      [NSBitmapImageRep imageRepWithData:image.TIFFRepresentation];
                                  NSData *png = [bitmap representationUsingType:NSBitmapImageFileTypePNG
                                                                     properties:@{}];
                                  if (![png writeToFile:self.snapshot
                                                options:NSDataWritingWithoutOverwriting
                                                  error:&error]) {
                                      fprintf(stderr, "%s\n", error.localizedDescription.UTF8String);
                                      exit(2);
                                  }
                                  [NSApp terminate:nil];
                              }];
    });
}
- (void)userContentController:(WKUserContentController *)controller
      didReceiveScriptMessage:(WKScriptMessage *)msg
                 replyHandler:(void (^)(id, NSString *))reply {
    if (self.quitting || !msg.frameInfo.mainFrame || ![msg.body isKindOfClass:NSDictionary.class]) {
        reply(nil, LDText(@"命令不可用", @"Command unavailable"));
        return;
    }
    NSDictionary *v = msg.body;
    NSString *op = v[@"op"];
    if (![op isKindOfClass:NSString.class] ||
        [@[ @"quit", @"startup", @"previewStartup", @"topology" ] containsObject:op]) {
        reply(nil, LDText(@"操作无效", @"Invalid action"));
        return;
    }
    if ([op isEqual:@"secondaryMenu"]) {
        if (!self.snapshot.length && [v[@"title"] isKindOfClass:NSString.class]) {
            self.secondaryOption.title = v[@"title"];
            self.secondaryOption.state = [v[@"on"] boolValue] ? NSControlStateValueOn : NSControlStateValueOff;
            self.secondaryOption.representedObject = v;
            self.secondaryOption.enabled = !self.powerBusy && [v[@"enabled"] boolValue];
        }
        reply(@{@"ok" : @YES}, nil);
        return;
    }
    BOOL fromMenu = self.menuWeb && msg.webView == self.menuWeb;
    if ([op isEqual:@"size"] && (fromMenu || self.previewMenu)) {
        CGFloat h = MAX(68, MIN(10000, [v[@"height"] doubleValue]));
        if (self.previewMenu) {
            [self.window setContentSize:NSMakeSize(menuWidth, h)];
        } else if (self.menuHeight != h) {
            self.menuHeight = h;
            [self resizeMenu];
        }
        reply(@{@"ok" : @YES}, nil);
        return;
    }
    if ([op isEqual:@"ready"]) {
        if (self.snapshot.length) {
            [self savePreview];
        } else if (!fromMenu) {
            self.panelReady = YES;
            if (self.pendingNavigation) {
                [self navigate:self.pendingNavigation];
                self.pendingNavigation = nil;
            }
        }
        reply(@{@"ok" : @YES}, nil);
        return;
    }
    if (self.snapshot.length &&
        ![@[ @"list", @"status", @"select", @"inspect", @"settings" ] containsObject:op]) {
        reply(nil, LDText(@"预览为只读模式", @"Previews are read-only"));
        return;
    }
    if ([@[ @"disconnect", @"disconnectMain", @"reconnect" ] containsObject:op]) {
        [self runPower:v fromMenu:fromMenu reply:reply];
        return;
    }
    if (fromMenu) {
        if ([op isEqual:@"navigate"]) {
            reply(@{@"ok" : @YES}, nil);
            [self navigate:v];
            return;
        }
        if ([op isEqual:@"closeMenu"] || [op isEqual:@"quitMenu"]) {
            reply(@{@"ok" : @YES}, nil);
            [self.popover performClose:nil];
            if ([op isEqual:@"quitMenu"])
                [NSApp terminate:nil];
            return;
        }
        if ([@[ @"hardware", @"awake", @"hotkeys", @"main", @"sync",
                 @"arrange", @"mirror" ]
                containsObject:op])
            self.menuChanged = YES;
    }
    if ([op isEqual:@"pip"]) {
        if (fromMenu)
            [self.popover performClose:nil];
        ld_pip();
        reply(@{@"ok" : @YES}, nil);
        return;
    }
    if ([@[ @"settings", @"awake", @"hotkeys", @"language", @"scheduleSleep", @"cancelSleep" ] containsObject:op]) {
        NSString *problem = nil;
        if ([op isEqual:@"scheduleSleep"])
            problem = [self.sleepTimer schedule:v];
        if ([op isEqual:@"cancelSleep"])
            problem = [self.sleepTimer cancel:v[@"id"]];
        if (problem) {
            reply(nil, problem);
            return;
        }
        if ([op isEqual:@"language"]) {
            NSString *value = v[@"value"];
            if (fromMenu || ![value isKindOfClass:NSString.class] || !validLanguage(value)) {
                reply(nil, LDText(@"不支持此语言", @"Unsupported language"));
                return;
            }
            languageChoice = [value copy];
            [languageDefaults setObject:languageChoice forKey:@"InterfaceLanguage"];
            BOOL next = englishFor(languageChoice);
            if (next != inEnglish) {
                inEnglish = next;
                ld_set_english(inEnglish);
                [self menus];
                [self hideSleepWarning];
                [self.sleepTimer tick];
                [NSNotificationCenter.defaultCenter postNotificationName:@"LDLanguageChanged" object:self];
                [self.menuWeb evaluateJavaScript:@"window.reloadMenu?.()" completionHandler:nil];
            }
        }
        if ([op isEqual:@"awake"] && ![self stayAwake:[v[@"value"] boolValue]]) {
            reply(nil, LDText(@"无法更改防休眠状态", @"Could not change the keep-awake setting."));
            return;
        }
        if ([op isEqual:@"awake"])
            self.resumeAwake = NO;
        if ([op isEqual:@"hotkeys"] && ![self setHotkeys:[v[@"value"] boolValue]]) {
            reply(nil, LDText(@"快捷键已被其他应用占用", @"Another app is using these shortcuts."));
            return;
        }
        reply(@{@"ok" : @YES, @"data" : self.preferences}, nil);
        return;
    }
    NSData *data = [NSJSONSerialization dataWithJSONObject:v options:0 error:nil];
    if (!data) {
        reply(nil, LDText(@"命令格式无效", @"Invalid command format"));
        return;
    }
    NSString *payload = [[NSString alloc] initWithData:data encoding:NSUTF8StringEncoding];
    dispatch_async(self.queue, ^{
        NSString *result = callEngine(payload);
        dispatch_async(dispatch_get_main_queue(), ^{
            if (self.recoveryTarget && [op isEqual:@"list"] && !self.powerBusy) {
                for (NSDictionary *screen in engineReply(result)[@"data"][@"displays"])
                    if ([screen[@"uuid"] isEqual:self.recoveryTarget[@"uuid"]]) {
                        [self dismissRecovery:nil];
                        break;
                    }
            }
            if ([op isEqual:@"select"] && [v[@"label"] isKindOfClass:NSString.class]) {
                self.selected.title = [LDText(@"当前 · ", @"Selected · ") stringByAppendingString:v[@"label"]];
            }
            if ([op isEqual:@"step"]) {
                [self showHUD:engineReply(result) key:v[@"key"]];
                if (self.popover.shown)
                    [self.menuWeb evaluateJavaScript:@"window.reloadMenu?.()" completionHandler:nil];
            }
            if (![op isEqual:@"edid"]) {
                reply(result, nil);
                return;
            }
            NSDictionary *payload = engineReply(result);
            if (![payload[@"ok"] boolValue]) {
                reply(result, nil);
                return;
            }
            NSMutableData *bytes = [NSMutableData data];
            for (NSNumber *part in payload[@"data"]) {
                uint8_t b = part.unsignedCharValue;
                [bytes appendBytes:&b length:1];
            }
            NSSavePanel *panel = NSSavePanel.savePanel;
            panel.nameFieldStringValue = @"display-edid.bin";
            [panel beginSheetModalForWindow:self.window
                          completionHandler:^(NSModalResponse response) {
                              if (response != NSModalResponseOK) {
                                  reply(@{@"ok" : @YES, @"data" : @NO}, nil);
                                  return;
                              }
                              NSError *error = nil;
                              if (![bytes writeToURL:panel.URL options:NSDataWritingAtomic error:&error]) {
                                  reply(nil, error.localizedDescription);
                                  return;
                              }
                              reply(@{@"ok" : @YES, @"data" : @YES}, nil);
                          }];
        });
    });
}
- (BOOL)applicationShouldHandleReopen:(NSApplication *)sender hasVisibleWindows:(BOOL)visible {
    [self show:nil];
    return YES;
}
- (NSApplicationTerminateReply)applicationShouldTerminate:(NSApplication *)sender {
    if (!self.quitting) {
        self.quitting = YES;
        [self.sleepTimer stop];
        [self hideSleepWarning];
        if (self.sleepActivity) {
            [NSProcessInfo.processInfo endActivity:self.sleepActivity];
            self.sleepActivity = nil;
        }
        if (!self.snapshot.length)
            CGDisplayRemoveReconfigurationCallback(displayChanged, NULL);
        [self setHotkeys:NO];
        [self stayAwake:NO];
        dispatch_async(self.queue, ^{
            NSDictionary *reply = engineReply(callEngine(@"{\"op\":\"quit\"}"));
            dispatch_async(dispatch_get_main_queue(), ^{
                if (!self.snapshot.length && ![reply[@"ok"] boolValue]) {
                    NSAlert *alert = [NSAlert new];
                    alert.alertStyle = NSAlertStyleWarning;
                    alert.messageText = LDText(@"未能完全恢复显示器设置", @"Some display settings could not be restored");
                    alert.informativeText = [NSString stringWithFormat:
                        LDText(@"%@\n\n请重新打开 LumaDesk 尝试恢复副屏。如果仍无画面，请重新连接外接显示器，"
                                "并在“系统设置”的“显示器”中检查排列和分辨率。",
                               @"%@\n\nReopen LumaDesk to restore the secondary display. If it remains blank, "
                                "reconnect the monitor and check the layout and resolution in System Settings "
                                "→ Displays."),
                        reply[@"error"] ?: LDText(@"恢复显示器时出现错误。", @"An error occurred while restoring the display.")];
                    [alert addButtonWithTitle:LDText(@"退出 LumaDesk", @"Quit LumaDesk")];
                    [NSApp activateIgnoringOtherApps:YES];
                    [alert runModal];
                }
                [NSApp replyToApplicationShouldTerminate:YES];
            });
        });
    }
    return NSTerminateLater;
}
@end

void ld_run(const char *html, const char *menu, const char *snapshot) {
    @autoreleasepool {
        [NSApplication sharedApplication];
        Desk *desk = [Desk new];
        desk.page = [NSString stringWithUTF8String:html];
        desk.menuPage = [NSString stringWithUTF8String:menu];
        desk.snapshot = [NSString stringWithUTF8String:snapshot];
        [NSApp setActivationPolicy:desk.snapshot.length ? NSApplicationActivationPolicyAccessory
                                                        : NSApplicationActivationPolicyRegular];
        NSApp.delegate = desk;
        [NSApp run];
        (void)desk;
    }
}
