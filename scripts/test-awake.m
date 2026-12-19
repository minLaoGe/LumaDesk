#import "../native/shell.m"
#import "../native/sleep_timer.m"
int ld_sleep_mac(void) { abort(); }
void ld_set_english(int english) {}
char *ld_request(const char *input) { abort(); }
void ld_free(char *s) { abort(); }
void ld_pip(void) { abort(); }
int main(void) {
    @autoreleasepool {
        Desk *controller = [Desk new];
        if (CGDisplayIsAsleep(CGMainDisplayID())) {
            puts("Display sleeping. Skipped.");
            return 0;
        }
        assert(!controller.sleepAssertion);
        assert([controller stayAwake:YES]);
        IOPMAssertionID token = controller.sleepAssertion;
        assert(token);
        CFDictionaryRef info = IOPMAssertionCopyProperties(token);
        assert(info);
        CFRelease(info);
        assert([controller stayAwake:YES]);
        assert(token == controller.sleepAssertion);
        assert([controller stayAwake:NO]);
        assert(!controller.sleepAssertion);
        puts("Same IOPM assertion created, queried and released successfully.");
    }
}
