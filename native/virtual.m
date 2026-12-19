// Optional interfaces. Resolve at runtime so the rest of the app also works if they disappear.
#import <Foundation/Foundation.h>
#import <CoreGraphics/CoreGraphics.h>

@interface LDVirtualDescriptor : NSObject
@property(nonatomic) uint32_t vendorID, productID, serialNum, serialNumber;
@property(nonatomic, strong) NSString *name;
@property(nonatomic) CGSize sizeInMillimeters;
@property(nonatomic) uint32_t maxPixelsWide, maxPixelsHigh;
@property(nonatomic) CGPoint whitePoint, redPrimary, greenPrimary, bluePrimary;
@property(nonatomic, strong) dispatch_queue_t queue;
@end
@interface LDVirtualMode : NSObject
- (instancetype)initWithWidth:(uint32_t)width height:(uint32_t)height refreshRate:(double)rate;
@end
@interface LDVirtualSettings : NSObject
@property(nonatomic) uint32_t hiDPI;
@property(nonatomic, strong) NSArray *modes;
@end
@interface LDVirtualDisplay : NSObject
- (instancetype)initWithDescriptor:(id)descriptor;
- (BOOL)applySettings:(id)settings;
@property(nonatomic, readonly) uint32_t displayID;
@end

// Serial access from the Rust engine. The display lifetime is bound to the retained object.
static NSMutableDictionary<NSNumber *, LDVirtualDisplay *> *owned;
uint32_t ld_create_virtual(uint32_t w, uint32_t h, bool retina, uint32_t serial) {
    @autoreleasepool {
        @try {
            LDVirtualDescriptor *desc = [NSClassFromString(@"CGVirtualDisplayDescriptor") new];
            desc.queue = dispatch_get_global_queue(QOS_CLASS_USER_INITIATED, 0);
            desc.name = [NSString stringWithFormat:@"LumaDesk %u × %u", w, h];
            desc.vendorID = 0x4c44;
            desc.productID = 0x1001;
            desc.serialNum = serial;
            if ([desc respondsToSelector:@selector(setSerialNumber:)])
                desc.serialNumber = serial;
            desc.redPrimary = CGPointMake(0.64, 0.33);
            desc.greenPrimary = CGPointMake(0.30, 0.60);
            desc.bluePrimary = CGPointMake(0.15, 0.06);
            desc.whitePoint = CGPointMake(0.3127, 0.3290);
            desc.maxPixelsWide = retina ? 2 * w : w;
            desc.maxPixelsHigh = retina ? 2 * h : h;
            desc.sizeInMillimeters = CGSizeMake(w * 25.4 / 110., h * 25.4 / 110.);
            LDVirtualSettings *settings = [NSClassFromString(@"CGVirtualDisplaySettings") new];
            id mode = [[NSClassFromString(@"CGVirtualDisplayMode") alloc] initWithWidth:w
                                                                                 height:h
                                                                            refreshRate:60];
            if (!mode || !settings || !desc)
                return 0;
            settings.hiDPI = retina;
            settings.modes = @[ mode ];
            LDVirtualDisplay *screen =
                [[NSClassFromString(@"CGVirtualDisplay") alloc] initWithDescriptor:desc];
            if (![screen applySettings:settings] || !screen.displayID)
                return 0;
            if (!owned)
                owned = [NSMutableDictionary new];
            owned[@(screen.displayID)] = screen;
            return screen.displayID;
        } @catch (NSException *e) {
            return 0;
        }
    }
}
void ld_remove_virtual(uint32_t display) { [owned removeObjectForKey:@(display)]; }
