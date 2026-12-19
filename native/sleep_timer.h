#import <Foundation/Foundation.h>

// Main-run-loop scheduler. The owner supplies the sleep action and warning UI.
// A non-nil clock makes the scheduler entirely manual for deterministic tests.
@interface LDSleepTimer : NSObject
@property(copy) void (^onChange)(void);
@property(copy) void (^onWarning)(NSInteger seconds);
@property(copy) void (^onFire)(void);
- (instancetype)initWithDefaults:(NSUserDefaults *)defaults clock:(NSDate * (^)(void))clock;
- (NSDictionary *)state;
- (NSString *)schedule:(NSDictionary *)request;
- (NSString *)cancel:(NSString *)identifier;
- (void)skipToday:(NSString *)identifier;
- (void)tick;
- (void)willSleep;
- (void)didWake;
- (void)clockChanged;
- (void)stop;
@end
