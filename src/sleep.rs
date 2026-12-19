//! The only operation that puts the whole Mac to sleep. There is no direct
//! WebKit or CLI command for this. AppKit calls it when a saved timer expires.
#[link(name = "IOKit", kind = "framework")]
extern "C" {
    fn IOPMFindPowerManagement(port: u32) -> u32;
    fn IOPMSleepSystem(connection: u32) -> i32;
    fn IOServiceClose(connection: u32) -> i32;
}

#[no_mangle]
pub extern "C" fn ld_sleep_mac() -> i32 {
    unsafe {
        let connection = IOPMFindPowerManagement(0);
        if connection == 0 {
            return -1;
        }
        let result = IOPMSleepSystem(connection);
        IOServiceClose(connection);
        result
    }
}
