/*
 Run in the LumaDesk directory in a logged-in desktop session.
 xcrun clang -fobjc-arc -fblocks -Wall -mmacosx-version-min=14.0 scripts/menu-smoke.m \
   -framework AppKit -framework WebKit -framework CoreGraphics -framework Carbon \
   -framework IOKit -framework QuartzCore -o /tmp/ld-menu-smoke
 /tmp/ld-menu-smoke
 Uses a temporary status item and a real WKWebView. No Rust engine or screen capture.
 */
#import "../native/shell.m"

static NSDictionary *screenFixture(unsigned n, BOOL builtin) {
    unsigned w = builtin ? 1728 : 1920, h = builtin ? 1117 : 1080;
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
        @"main" : @(!builtin),
        @"current" : mode,
        @"modes" : @[ mode ],
        @"x" : builtin ? @1920 : @0,
        @"y" : @0,
        @"w" : @(w),
        @"h" : @(h),
        @"mirror" : NSNull.null,
        @"virtual" : @NO,
        @"offReason" : NSNull.null,
        @"tone" : @{@"dim" : @100, @"kelvin" : @6500, @"rgb" : @[ @100, @100, @100 ]}
    };
}

char *ld_request(const char *input) {
    @autoreleasepool {
        NSDictionary *p = engineReply([NSString stringWithUTF8String:input]);
        NSString *op = p[@"op"];
        id data = NSNull.null;
        if ([op isEqual:@"list"]) {
            data = @{
                @"displays" : @[ screenFixture(1, YES), screenFixture(2, NO) ],
                @"suspended" : @[],
                @"sync" : @NO,
                @"warning" : NSNull.null,
                @"trial" : @{@"remaining" : NSNull.null, @"notice" : NSNull.null},
                @"library" : @{@"presets" : @{}, @"favorites" : @{}}
            };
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
static enum { Launch, Open, Closed, Reopen, Collapse, Expand, Expanded, Settings, Routed, Done } phase;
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

static void poll(void) {
    if (phase == Closed) {
        if (!desk.popover.shown) {
            phase = Reopen;
            [desk.item.button performClick:nil];
        }
        later();
        return;
    }
    BOOL main = phase == Launch || phase == Routed;
    WKWebView *web = main ? desk.web : desk.menuWeb;
    if (!web || web.loading || (!main && !desk.popover.shown)) {
        later();
        return;
    }
    NSString *js;
    switch (phase) {
    case Launch:
        js = @"typeof window.openFromMenu === 'function'";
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
    case Settings:
        js = @"(()=>{const b=document.querySelector('[data-a=settings]');"
              "if(!b?.offsetWidth){document.querySelector('[data-a=more]')?.click();return false}"
              "if(b.disabled)return false;b.click();return true})()";
        break;
    case Routed:
        js = @"window.routes?.length===1 && window.routes[0]?.page==='settings'";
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
                  phase = Closed;
                  [desk.item.button performClick:nil];
                  break;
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
                      phase = Settings;
                  }
                  break;
              case Settings:
                  phase = Routed;
                  break;
              case Routed:
                  if (!desk.popover.shown && desk.window.visible) {
                      phase = Done;
                      puts("Status button open/close/reopen, auto-size and settings navigation passed.");
                      [NSApp terminate:nil];
                      return;
                  }
                  break;
              default:
                  fail(@"Unexpected completion");
              }
              later();
          }];
}

int main(void) {
    @autoreleasepool {
        [NSApplication sharedApplication];
        [NSApp setActivationPolicy:NSApplicationActivationPolicyAccessory];
        desk = [Desk new];
        NSError *error = nil;
        desk.menuPage = [NSString stringWithContentsOfFile:@"ui/menu.html"
                                                  encoding:NSUTF8StringEncoding
                                                     error:&error];
        if (!desk.menuPage.length)
            fail(error.localizedDescription ?: @"Empty ui/menu.html");
        NSString *layout = [NSString stringWithContentsOfFile:@"ui/layout.js"
                                                    encoding:NSUTF8StringEncoding
                                                       error:&error];
        if (!layout.length)
            fail(error.localizedDescription ?: @"Empty ui/layout.js");
        desk.menuPage = [desk.menuPage stringByReplacingOccurrencesOfString:@"/*LAYOUT*/"
                                                                withString:layout];
        desk.page = @"<!doctype html><meta charset=utf-8><title>LumaDesk smoke</title>"
                     "<script>window.routes=[];window.openFromMenu=(v)=>{window.routes.push(v)};"
                     "window.webkit.messageHandlers.desk.postMessage({op:'ready'});</script>";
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
