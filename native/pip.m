// A single, user-selected live preview. Keep the picker, stream and window on
// the main queue. Frames go straight to AVFoundation, never to disk or audio.
#import <AppKit/AppKit.h>
#import <AVFoundation/AVFoundation.h>
#import <ScreenCaptureKit/ScreenCaptureKit.h>
#import <math.h>

extern NSString *LDText(NSString *zh, NSString *en);

@interface LDPreview
    : NSObject <SCContentSharingPickerObserver, SCStreamDelegate, SCStreamOutput, NSWindowDelegate>
@property(nonatomic, strong) NSPanel *panel;
@property(nonatomic, strong) SCStream *stream;
@property(nonatomic, strong) AVSampleBufferVideoRenderer *renderer;
- (void)choose;
@end

static LDPreview *preview;

// Called only from the preview command in the UI.
void ld_pip(void) {
    if (preview) {
        [preview.panel makeKeyAndOrderFront:nil];
        return;
    }
    preview = [LDPreview new];
    [preview choose];
}

@implementation LDPreview

- (void)choose {
    SCContentSharingPickerConfiguration *config = [SCContentSharingPickerConfiguration new];
    config.allowedPickerModes =
        SCContentSharingPickerModeSingleDisplay | SCContentSharingPickerModeSingleWindow;
    config.allowsChangingSelectedContent = NO;
    NSString *bundle = NSBundle.mainBundle.bundleIdentifier;
    if (bundle)
        config.excludedBundleIDs = @[ bundle ];

    SCContentSharingPicker *picker = SCContentSharingPicker.sharedPicker;
    picker.defaultConfiguration = config;
    picker.maximumStreamCount = @1;
    [picker addObserver:self];
    [NSNotificationCenter.defaultCenter addObserver:self
                                           selector:@selector(terminating:)
                                               name:NSApplicationWillTerminateNotification
                                             object:nil];
    [NSNotificationCenter.defaultCenter addObserver:self
                                           selector:@selector(languageChanged:)
                                               name:@"LDLanguageChanged"
                                             object:nil];
    picker.active = YES;
    [picker present];
}

- (void)finishWithError:(NSError *)error {
    if (self != preview)
        return;
    [NSNotificationCenter.defaultCenter removeObserver:self];
    SCContentSharingPicker *picker = SCContentSharingPicker.sharedPicker;
    [picker removeObserver:self];
    picker.active = NO;
    self.panel.delegate = nil;
    [self.panel close];
    self.panel = nil;

    SCStream *stream = self.stream;
    self.stream = nil;
    if (stream) {
        [stream removeStreamOutput:self type:SCStreamOutputTypeScreen error:nil];
        [stream stopCaptureWithCompletionHandler:nil];
    }
    [self.renderer flushWithRemovalOfDisplayedImage:YES completionHandler:nil];
    self.renderer = nil;
    preview = nil;

    if (!error || ([error.domain isEqualToString:SCStreamErrorDomain] &&
                   (error.code == SCStreamErrorUserStopped || error.code == SCStreamErrorUserDeclined)))
        return;
    NSAlert *alert = [NSAlert new];
    alert.messageText = LDText(@"无法继续画中画预览", @"Picture in Picture could not continue");
    alert.informativeText = error.localizedDescription;
    [alert runModal];
}

- (void)languageChanged:(NSNotification *)note {
    self.panel.title = LDText(@"画中画 · 本地预览", @"Picture in Picture · Local Preview");
}

- (void)terminating:(NSNotification *)note {
    [self finishWithError:nil];
}

- (void)windowWillClose:(NSNotification *)note {
    // The panel is already closing, so avoid ordering it closed twice.
    self.panel = nil;
    [self finishWithError:nil];
}

- (void)contentSharingPicker:(SCContentSharingPicker *)picker didCancelForStream:(SCStream *)stream {
    dispatch_async(dispatch_get_main_queue(), ^{
        if (!self.stream)
            [self finishWithError:nil];
    });
}

- (void)contentSharingPickerStartDidFailWithError:(NSError *)error {
    dispatch_async(dispatch_get_main_queue(), ^{
        [self finishWithError:error];
    });
}

- (void)stream:(SCStream *)stream didStopWithError:(NSError *)error {
    dispatch_async(dispatch_get_main_queue(), ^{
        if (self.stream == stream)
            [self finishWithError:error];
    });
}

- (void)contentSharingPicker:(SCContentSharingPicker *)picker
         didUpdateWithFilter:(SCContentFilter *)filter
                   forStream:(SCStream *)stream {
    dispatch_async(dispatch_get_main_queue(), ^{
        if (self == preview && !self.stream && !stream)
            [self begin:filter];
    });
}

- (void)begin:(SCContentFilter *)filter {
    CGSize size = filter.contentRect.size;
    if (!isfinite(size.width) || !isfinite(size.height) || size.width < 1 || size.height < 1) {
        [self finishWithError:[NSError errorWithDomain:SCStreamErrorDomain
                                                  code:SCStreamErrorNoCaptureSource
                                              userInfo:@{
                                                  NSLocalizedDescriptionKey :
                                                      LDText(@"选中的内容已不可用，请重新选择显示器或窗口。",
                                                             @"The selection is no longer available. Choose a display or window again.")
                                              }]];
        return;
    }

    // Prefer a different screen to avoid recursively previewing this panel.
    NSScreen *screen = NSScreen.mainScreen;
    if (@available(macOS 15.2, *)) {
        if (filter.style == SCShareableContentStyleDisplay && filter.includedDisplays.count) {
            CGDirectDisplayID selected = filter.includedDisplays.firstObject.displayID;
            for (NSScreen *candidate in NSScreen.screens) {
                if ([candidate.deviceDescription[@"NSScreenNumber"] unsignedIntValue] != selected) {
                    screen = candidate;
                    break;
                }
            }
        }
    }
    NSRect visible = screen.visibleFrame;
    CGFloat scale = MIN(MIN(480, visible.size.width * 0.7) / size.width,
                        MIN(360, visible.size.height * 0.7) / size.height);
    NSRect rect =
        NSMakeRect(0, 0, MAX(180, round(size.width * scale)), MAX(100, round(size.height * scale)));
    self.panel = [[NSPanel alloc]
        initWithContentRect:rect
                  styleMask:NSWindowStyleMaskTitled | NSWindowStyleMaskClosable | NSWindowStyleMaskResizable
                    backing:NSBackingStoreBuffered
                      defer:NO];
    [self languageChanged:nil];
    self.panel.delegate = self;
    self.panel.releasedWhenClosed = NO;
    self.panel.floatingPanel = YES;
    self.panel.hidesOnDeactivate = NO;
    self.panel.level = NSFloatingWindowLevel;
    self.panel.movableByWindowBackground = YES;
    self.panel.collectionBehavior =
        NSWindowCollectionBehaviorCanJoinAllSpaces | NSWindowCollectionBehaviorFullScreenAuxiliary;
    self.panel.contentMinSize = NSMakeSize(180, 100);
    [self.panel setFrameTopLeftPoint:NSMakePoint(NSMaxX(visible) - self.panel.frame.size.width - 20,
                                                 NSMaxY(visible) - 20)];

    AVSampleBufferDisplayLayer *layer = [AVSampleBufferDisplayLayer layer];
    layer.videoGravity = AVLayerVideoGravityResizeAspect;
    layer.backgroundColor = NSColor.blackColor.CGColor;
    self.panel.contentView.layer = layer;
    self.panel.contentView.wantsLayer = YES;
    self.renderer = layer.sampleBufferRenderer;

    SCStreamConfiguration *config = [SCStreamConfiguration new];
    // Bound GPU memory even when a 6K display is selected.
    CGFloat ratio = MIN(MAX(1.0, filter.pointPixelScale), 1920.0 / MAX(size.width, size.height));
    config.width = 2 * MAX(1, round(size.width * ratio / 2));
    config.height = 2 * MAX(1, round(size.height * ratio / 2));
    config.minimumFrameInterval = CMTimeMake(1, 60);
    config.queueDepth = 3;
    config.scalesToFit = YES;
    config.preservesAspectRatio = YES;
    config.capturesAudio = NO;
    if (@available(macOS 15.0, *))
        config.captureMicrophone = NO;
    config.streamName = self.panel.title;
    SCStream *stream = [[SCStream alloc] initWithFilter:filter configuration:config delegate:self];
    NSError *error = nil;
    if (![stream addStreamOutput:self
                            type:SCStreamOutputTypeScreen
              sampleHandlerQueue:dispatch_get_main_queue()
                           error:&error]) {
        [self finishWithError:error];
        return;
    }
    self.stream = stream;
    [self.panel makeKeyAndOrderFront:nil];
    [stream startCaptureWithCompletionHandler:^(NSError *startError) {
        dispatch_async(dispatch_get_main_queue(), ^{
            if (self.stream != stream) {
                // The user closed the window while the start request was pending.
                if (!startError)
                    [stream stopCaptureWithCompletionHandler:nil];
            } else if (startError) {
                [self finishWithError:startError];
            }
        });
    }];
}

- (void)stream:(SCStream *)stream
    didOutputSampleBuffer:(CMSampleBufferRef)sample
                   ofType:(SCStreamOutputType)type {
    if (self.stream != stream || type != SCStreamOutputTypeScreen || !CMSampleBufferIsValid(sample))
        return;
    NSArray *attachments = (__bridge NSArray *)CMSampleBufferGetSampleAttachmentsArray(sample, NO);
    NSMutableDictionary *info = attachments.firstObject;
    NSNumber *status = info[SCStreamFrameInfoStatus];
    if (!status)
        return;
    switch (status.integerValue) {
    case SCFrameStatusStopped:
    case SCFrameStatusBlank:
    case SCFrameStatusSuspended:
        [self.renderer flushWithRemovalOfDisplayedImage:YES completionHandler:nil];
        return;
    case SCFrameStatusComplete:
    case SCFrameStatusStarted:
        break;
    default:
        return;
    }
    if (!CMSampleBufferGetImageBuffer(sample) || !CMSampleBufferDataIsReady(sample))
        return;
    if (self.renderer.status == AVQueuedSampleBufferRenderingStatusFailed)
        [self.renderer flush];
    if (!self.renderer.readyForMoreMediaData)
        return;
    info[(__bridge NSString *)kCMSampleAttachmentKey_DisplayImmediately] = @YES;
    [self.renderer enqueueSampleBuffer:sample];
}

@end
