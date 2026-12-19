//! Apple Silicon DDC/CI. See docs/ddc.md for the wire protocol and platform notes.
//! These calls block. Use a worker queue, never the AppKit event loop.
use crate::i18n::{tr, tr_format};
use std::{
    ffi::{c_char, c_void},
    ptr,
    sync::Mutex,
    thread::sleep,
    time::Duration,
};

// Keep a Get VCP request paired with its response across callers in this process.
static BUS: Mutex<()> = Mutex::new(());

/// Returns (current value, maximum) in the display's native units. Discrete
/// controls such as input selection may report zero for their maximum.
pub fn read(display: u32, code: u8) -> Result<(u16, u16), String> {
    validate(code, None)?;
    let _guard = BUS
        .lock()
        .map_err(|_| tr("DDC 通道已中断", "The DDC connection was interrupted"))?;
    Monitor::open(display)?.get(code)
}

/// Return the complete EDID, including all advertised extension blocks.
pub fn edid(display: u32) -> Result<Vec<u8>, String> {
    let _guard = BUS
        .lock()
        .map_err(|_| tr("DDC 通道已中断", "The DDC connection was interrupted"))?;
    let panel = Monitor::open(display)?;
    let mut bytes = panel.edid;
    // DDC2B can address the first two blocks directly. Read the second
    // block only when exporting and only when missing from the OS cache.
    if bytes[126] == 1 && bytes.len() == 128 {
        let mut ext = [0u8; 128];
        let status = unsafe { (panel.api.read)(panel.service.0, 0x50, 128, ext.as_mut_ptr(), 128) };
        if status == 0 {
            bytes.extend_from_slice(&ext);
        }
    }
    complete_edid(bytes)
}

fn complete_edid(mut bytes: Vec<u8>) -> Result<Vec<u8>, String> {
    if Identity::edid(&bytes).is_none() {
        return Err(tr("EDID 基础块无效", "Invalid EDID base block").into());
    }
    let expected = (bytes[126] as usize + 1) * 128;
    if bytes.len() < expected {
        return Err(tr(
            "读取的 EDID 缺少扩展块",
            "The EDID is missing one or more extension blocks",
        )
        .into());
    }
    bytes.truncate(expected);
    for (index, block) in bytes.chunks_exact(128).enumerate().skip(1) {
        if block.iter().all(|&b| b == 0) || block.iter().fold(0u8, |a, &b| a.wrapping_add(b)) != 0 {
            return Err(tr_format!(
                "EDID 扩展块 {index} 校验失败",
                "EDID extension block {index} failed validation"
            ));
        }
    }
    Ok(bytes)
}

/// Submit an absolute VCP value. DDC/CI Set VCP has no acknowledgement frame.
/// Requery continuous controls for confirmation in the calling application.
pub fn write(display: u32, code: u8, value: u16) -> Result<(), String> {
    validate(code, Some(value))?;
    set(display, code, value, false)
}

/// Scale a percentage and send it over the same connection used to read its range.
pub fn write_percent(display: u32, code: u8, value: u16) -> Result<(), String> {
    if !matches!(code, 0x10 | 0x12 | 0x62) || value > 100 {
        return Err(tr(
            "只能对亮度、对比度和音量设置 0–100 的百分比",
            "Use a percentage from 0 to 100 for brightness, contrast or volume",
        )
        .into());
    }
    set(display, code, value, true)
}

pub(crate) fn raw(value: u16, max: u16) -> Result<u16, String> {
    if value > 100 || max == 0 {
        return Err(tr(
            "百分比需在 0–100 之间，设备上限须大于零",
            "Use a percentage from 0 to 100. The display's maximum must be positive.",
        )
        .into());
    }
    Ok(((value as u32 * max as u32 + 50) / 100) as u16)
}

fn set(display: u32, code: u8, mut value: u16, is_percent: bool) -> Result<(), String> {
    let _guard = BUS
        .lock()
        .map_err(|_| tr("DDC 通道已中断", "The DDC connection was interrupted"))?;
    let panel = Monitor::open(display)?;
    if matches!(code, 0x10 | 0x12 | 0x62) {
        let (_, limit) = panel.get(code)?;
        if is_percent {
            value = raw(value, limit)?;
        }
        if value > limit {
            return Err(tr_format!(
                "数值超出显示器范围 0–{limit}",
                "The display accepts values from 0 to {limit}"
            ));
        }
    }
    let result = panel.send(&set_packet(code, value));
    // The monitor needs time to apply the command before any further request.
    sleep(Duration::from_millis(55));
    result
}

fn validate(code: u8, value: Option<u16>) -> Result<(), String> {
    match (code, value) {
        (0x10 | 0x12 | 0x62, _) => Ok(()),
        (0x8d, None | Some(1 | 2)) => Ok(()),
        (0x60, None | Some(1..=0xff)) => Ok(()),
        (0x60 | 0x8d, _) => Err(tr("输入源或静音参数无效", "Invalid input or mute setting").into()),
        _ => Err(tr_format!(
            "未开放的 DDC 控制项 0x{code:02X}",
            "Unsupported DDC control 0x{code:02X}"
        )),
    }
}

// IOAVService supplies the I²C write address (0x6e) and host subaddress
// (0x51), so only include them in the checksum, not in the payload.
fn xor(seed: u8, bytes: &[u8]) -> u8 {
    bytes.iter().fold(seed, |acc, byte| acc ^ byte)
}

fn get_packet(code: u8) -> [u8; 4] {
    let mut frame = [0x82, 0x01, code, 0];
    frame[3] = xor(0x6e ^ 0x51, &frame[..3]);
    frame
}

fn set_packet(code: u8, value: u16) -> [u8; 6] {
    let [hi, lo] = value.to_be_bytes();
    let mut frame = [0x84, 0x03, code, hi, lo, 0];
    frame[5] = xor(0x6e ^ 0x51, &frame[..5]);
    frame
}

#[derive(Debug, PartialEq)]
enum Response {
    Value(u16, u16),
    Unsupported,
    Invalid,
}

fn parse(code: u8, mut bytes: [u8; 11]) -> Response {
    // Certain firmware versions echo the host subaddress in the length
    // field. Accept only if the original length restores the checksum.
    if bytes[1] == 0x51 {
        bytes[1] = 0x88;
    }
    if bytes[..3] != [0x6e, 0x88, 0x02] || bytes[4] != code || xor(0x50, &bytes) != 0 {
        return Response::Invalid;
    }
    match bytes[3] {
        0 => {
            let maximum = u16::from_be_bytes([bytes[6], bytes[7]]);
            let current = u16::from_be_bytes([bytes[8], bytes[9]]);
            if matches!(code, 0x10 | 0x12 | 0x62) && (maximum == 0 || current > maximum) {
                return Response::Invalid;
            }
            Response::Value(current, maximum)
        }
        1 => Response::Unsupported,
        _ => Response::Invalid,
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Identity {
    vendor: u32,
    model: u32,
    serial: u32,
}

impl Identity {
    fn edid(data: &[u8]) -> Option<Self> {
        let base = data.get(..128)?;
        if base[..8] != [0, 255, 255, 255, 255, 255, 255, 0]
            || base.iter().fold(0u8, |a, &b| a.wrapping_add(b)) != 0
        {
            return None;
        }
        Some(Self {
            vendor: u16::from_be_bytes([base[8], base[9]]) as u32,
            model: u16::from_le_bytes([base[10], base[11]]) as u32,
            serial: u32::from_le_bytes([base[12], base[13], base[14], base[15]]),
        })
    }

    fn from_cg(id: u32) -> Self {
        unsafe {
            Self {
                vendor: CGDisplayVendorNumber(id),
                model: CGDisplayModelNumber(id),
                serial: CGDisplaySerialNumber(id),
            }
        }
    }

    fn same_model(self, other: Self) -> bool {
        self.vendor == other.vendor && self.model == other.model
    }

    /// An alphanumeric serial in an EDID descriptor is not interchangeable
    /// with the 32-bit CG serial. If either number is missing, fall back
    /// only when both CG and IOKit can rule out a second matching product.
    fn matches(self, other: Self, unique_cg: bool, unique_ddc: bool) -> bool {
        if !self.same_model(other) {
            return false;
        }
        if [self.serial, other.serial]
            .iter()
            .any(|&s| s == 0 || s == u32::MAX)
        {
            return unique_cg && unique_ddc;
        }
        self.serial == other.serial
    }

    fn unique_target(display: u32) -> Result<(Self, bool), String> {
        let mut list = [0u32; 64];
        let mut count = 0;
        if unsafe { CGGetOnlineDisplayList(list.len() as u32, list.as_mut_ptr(), &mut count) } != 0
            || count as usize >= list.len()
        {
            return Err(tr(
                "无法确认在线显示器列表",
                "Could not verify the list of connected displays",
            )
            .into());
        }
        let online = &list[..count as usize];
        if !online.contains(&display) {
            return Err(tr(
                "显示器已断开，请刷新列表",
                "The display is disconnected. Refresh the list.",
            )
            .into());
        }
        if unsafe { CGDisplayIsBuiltin(display) } != 0 {
            return Err(tr(
                "DDC/CI 仅适用于外接显示器",
                "DDC/CI is available only on external displays",
            )
            .into());
        }
        let target = Self::from_cg(display);
        if target.vendor == 0 {
            return Err(tr(
                "显示器缺少硬件标识，无法安全选择 DDC 通道",
                "The display has no hardware ID. Cannot select a DDC channel safely.",
            )
            .into());
        }
        let mut only_model = true;
        for &id in online {
            if id == display {
                continue;
            }
            let other = Self::from_cg(id);
            if other == target {
                return Err(tr(
                    "显示器硬件标识重复，无法安全选择 DDC 通道",
                    "Multiple displays share a hardware ID. Cannot select a DDC channel safely.",
                )
                .into());
            }
            if target.same_model(other) {
                only_model = false;
            }
        }
        Ok((target, only_model))
    }
}

type Ref = *const c_void;
type Create = unsafe extern "C" fn(Ref, u32) -> Ref;
type CopyEdid = unsafe extern "C" fn(Ref, *mut Ref) -> i32;
type Read = unsafe extern "C" fn(Ref, u32, u32, *mut u8, u32) -> i32;
type SendFrame = unsafe extern "C" fn(Ref, u32, u32, *const u8, u32) -> i32;

struct Api {
    create: Create,
    copy_edid: CopyEdid,
    read: Read,
    send: SendFrame,
}

impl Api {
    fn load() -> Result<Self, String> {
        // These IOKit exports lack public headers. Loading lazily allows the
        // rest of the app to run if a future macOS update removes them.
        macro_rules! load {
            ($name:literal, $ty:ty) => {{
                let symbol = unsafe {
                    dlsym(
                        (-2isize) as *mut c_void,
                        concat!($name, "\0").as_ptr().cast(),
                    )
                };
                if symbol.is_null() {
                    return Err(tr_format!(
                        "此系统缺少 DDC 接口 {}",
                        "DDC interface {} is unavailable on this system",
                        $name
                    ));
                }
                unsafe { std::mem::transmute::<*mut c_void, $ty>(symbol) }
            }};
        }
        Ok(Self {
            create: load!("IOAVServiceCreateWithService", Create),
            copy_edid: load!("IOAVServiceCopyEDID", CopyEdid),
            read: load!("IOAVServiceReadI2C", Read),
            send: load!("IOAVServiceWriteI2C", SendFrame),
        })
    }
}

struct Monitor {
    service: Owned,
    edid: Vec<u8>,
    chip: u32,
    api: Api,
}

impl Monitor {
    fn open(display: u32) -> Result<Self, String> {
        let (target, unique_cg) = Identity::unique_target(display)?;
        let api = Api::load()?;
        let mut candidates = Vec::new();
        let mut unreadable = false;
        let iter = proxies()?;
        loop {
            let entry = Io(unsafe { IOIteratorNext(iter.0) });
            if entry.0 == 0 {
                break;
            }
            if !entry.property_is("Location", "External") {
                continue;
            }
            let Some(service) = Owned::new(unsafe { (api.create)(ptr::null(), entry.0) }) else {
                unreadable = true;
                continue;
            };
            let Some(edid) = read_edid(&api, service.0) else {
                unreadable = true;
                continue;
            };
            let Some(identity) = Identity::edid(&edid) else {
                unreadable = true;
                continue;
            };
            if !target.same_model(identity) {
                continue;
            }
            // The built-in HDMI bridge on some M-series Macs requires
            // routing via a different chip address than DisplayPort.
            let chip = if entry
                .parent()
                .is_some_and(|p| p.property_is("EPICProviderClass", "AppleDCPMCDP29XX"))
            {
                0xb7
            } else {
                0x37
            };
            candidates.push((identity, service, chip, edid));
        }
        let unique_ddc = !unreadable && candidates.len() == 1;
        let mut matches = candidates
            .into_iter()
            .filter(|(id, ..)| target.matches(*id, unique_cg, unique_ddc));
        let (_, service, chip, edid) = matches
            .next()
            .ok_or(tr("未匹配唯一 DDC 通道，请确认外屏已启用 DDC/CI 且线缆支持", "Could not identify a unique DDC channel. Enable DDC/CI on the monitor and check cable support."))?;
        if matches.next().is_some() {
            return Err(tr(
                "多个 DDC 通道对应同一显示器，已取消操作",
                "Multiple DDC channels match this display. Operation canceled.",
            )
            .into());
        }
        if unsafe { IOIteratorIsValid(iter.0) } == 0
            || (target, unique_cg) != Identity::unique_target(display)?
        {
            return Err(tr(
                "显示器连接已改变，请刷新后重试",
                "The display connection has changed. Refresh and try again.",
            )
            .into());
        }
        Ok(Self {
            service,
            chip,
            edid,
            api,
        })
    }

    fn send(&self, frame: &[u8]) -> Result<(), String> {
        let status = unsafe {
            (self.api.send)(
                self.service.0,
                self.chip,
                0x51,
                frame.as_ptr(),
                frame.len() as u32,
            )
        };
        if status == 0 {
            Ok(())
        } else {
            Err(tr_format!(
                "DDC 发送失败（0x{status:08X}）",
                "Could not send the DDC command (0x{status:08X})"
            ))
        }
    }

    fn get(&self, code: u8) -> Result<(u16, u16), String> {
        let query = get_packet(code);
        for (offset, delay) in [(0, 50), (0x51, 90)] {
            sleep(Duration::from_millis(12));
            if let Err(error) = self.send(&query) {
                if offset == 0 {
                    continue;
                }
                return Err(error);
            }
            sleep(Duration::from_millis(delay));
            let mut reply = [0u8; 11];
            let status = unsafe {
                (self.api.read)(
                    self.service.0,
                    self.chip,
                    offset,
                    reply.as_mut_ptr(),
                    reply.len() as u32,
                )
            };
            if status != 0 {
                if offset == 0 {
                    continue;
                }
                return Err(tr_format!(
                    "DDC 读取失败（0x{status:08X}）",
                    "Could not read the DDC response (0x{status:08X})"
                ));
            }
            match parse(code, reply) {
                Response::Value(current, max) => return Ok((current, max)),
                Response::Unsupported => {
                    return Err(tr_format!(
                        "外屏不支持 DDC 控制项 0x{code:02X}",
                        "The monitor does not support DDC control 0x{code:02X}"
                    ))
                }
                Response::Invalid => continue,
            }
        }
        Err(tr_format!(
            "DDC 0x{code:02X} 未收到有效响应，请检查显示器设置或线缆",
            "No valid response for DDC control 0x{code:02X}. Check the monitor settings and cable."
        ))
    }
}

fn read_edid(api: &Api, service: Ref) -> Option<Vec<u8>> {
    let mut data = ptr::null();
    let status = unsafe { (api.copy_edid)(service, &mut data) };
    if let Some(data) = Owned::new(data) {
        unsafe {
            if status == 0
                && CFGetTypeID(data.0) == CFDataGetTypeID()
                && (128..=32768).contains(&CFDataGetLength(data.0))
            {
                let bytes = CFDataGetBytePtr(data.0);
                if !bytes.is_null() {
                    let slice = std::slice::from_raw_parts(bytes, CFDataGetLength(data.0) as usize);
                    if Identity::edid(slice).is_some() {
                        return Some(slice.to_vec());
                    }
                }
            }
        }
    }
    // Some adapters do not populate the cached EDID in IOAVService.
    let mut base = [0u8; 128];
    let status = unsafe { (api.read)(service, 0x50, 0, base.as_mut_ptr(), 128) };
    (status == 0).then(|| base.to_vec())
}

struct Owned(Ref);
impl Owned {
    fn new(raw: Ref) -> Option<Self> {
        if raw.is_null() {
            None
        } else {
            Some(Self(raw))
        }
    }
    fn string(s: &str) -> Option<Self> {
        Self::new(unsafe {
            CFStringCreateWithBytes(ptr::null(), s.as_ptr(), s.len() as isize, 0x08000100, 0)
        })
    }
}
impl Drop for Owned {
    fn drop(&mut self) {
        unsafe { CFRelease(self.0) };
    }
}

struct Io(u32);
impl Drop for Io {
    fn drop(&mut self) {
        if self.0 != 0 {
            unsafe { IOObjectRelease(self.0) };
        }
    }
}
impl Io {
    fn property_is(&self, key: &str, value: &str) -> bool {
        let Some(key) = Owned::string(key) else { return false };
        let Some(expected) = Owned::string(value) else { return false };
        let property = unsafe { IORegistryEntryCreateCFProperty(self.0, key.0, ptr::null(), 0) };
        let Some(property) = Owned::new(property) else { return false };
        unsafe { CFEqual(property.0, expected.0) != 0 }
    }
    fn parent(&self) -> Option<Self> {
        let mut parent = 0;
        let status = unsafe {
            IORegistryEntryGetParentEntry(self.0, b"IOService\0".as_ptr().cast(), &mut parent)
        };
        if status == 0 && parent != 0 {
            Some(Self(parent))
        } else {
            None
        }
    }
}

fn proxies() -> Result<Io, String> {
    let mut iter = 0;
    // IOServiceGetMatchingServices consumes the matching dictionary.
    let matching = unsafe { IOServiceMatching(b"DCPAVServiceProxy\0".as_ptr().cast()) };
    if matching.is_null()
        || unsafe { IOServiceGetMatchingServices(0, matching, &mut iter) } != 0
        || iter == 0
    {
        return Err(tr(
            "无法获取外屏 DDC 接口",
            "Could not access the monitor's DDC interface",
        )
        .into());
    }
    Ok(Io(iter))
}

extern "C" {
    fn dlsym(handle: *mut c_void, symbol: *const c_char) -> *mut c_void;
}

#[link(name = "IOKit", kind = "framework")]
extern "C" {
    fn IOServiceMatching(name: *const c_char) -> Ref;
    fn IOServiceGetMatchingServices(port: u32, matching: Ref, iter: *mut u32) -> i32;
    fn IOIteratorNext(iter: u32) -> u32;
    fn IOIteratorIsValid(iter: u32) -> u32;
    fn IOObjectRelease(obj: u32) -> i32;
    fn IORegistryEntryCreateCFProperty(obj: u32, key: Ref, allocator: Ref, options: u32) -> Ref;
    fn IORegistryEntryGetParentEntry(obj: u32, plane: *const c_char, parent: *mut u32) -> i32;
}

#[link(name = "CoreFoundation", kind = "framework")]
extern "C" {
    fn CFRelease(value: Ref);
    fn CFEqual(a: Ref, b: Ref) -> u8;
    fn CFGetTypeID(value: Ref) -> usize;
    fn CFDataGetTypeID() -> usize;
    fn CFDataGetLength(data: Ref) -> isize;
    fn CFDataGetBytePtr(data: Ref) -> *const u8;
    fn CFStringCreateWithBytes(
        alloc: Ref,
        bytes: *const u8,
        count: isize,
        encoding: u32,
        external: u8,
    ) -> Ref;
}

#[link(name = "CoreGraphics", kind = "framework")]
extern "C" {
    fn CGGetOnlineDisplayList(capacity: u32, displays: *mut u32, count: *mut u32) -> i32;
    fn CGDisplayVendorNumber(display: u32) -> u32;
    fn CGDisplayModelNumber(display: u32) -> u32;
    fn CGDisplaySerialNumber(display: u32) -> u32;
    fn CGDisplayIsBuiltin(display: u32) -> u32;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vcp_request_vectors() {
        assert_eq!(get_packet(0x10), [0x82, 1, 0x10, 0xac]);
        assert_eq!(set_packet(0x10, 50), [0x84, 3, 0x10, 0, 50, 0x9a]);
        assert_eq!(set_packet(0x12, 0x1234), [0x84, 3, 0x12, 0x12, 0x34, 0x8c]);
    }

    #[test]
    fn reject_wrong_feature_corruption_or_empty_reply() {
        let mut frame = [0x6e, 0x88, 2, 0, 0x10, 0, 0, 100, 0, 50, 0xf2];
        assert_eq!(parse(0x10, frame), Response::Value(50, 100));
        assert_eq!(parse(0x12, frame), Response::Invalid);
        frame[1] = 0x51;
        assert_eq!(parse(0x10, frame), Response::Value(50, 100));
        frame[9] ^= 1;
        assert_eq!(parse(0x10, frame), Response::Invalid);
        assert_eq!(parse(0x10, [0; 11]), Response::Invalid);
    }

    #[test]
    fn discrete_and_unknown_vcp() {
        let mut frame = [0x6e, 0x88, 2, 0, 0x60, 0, 0, 0, 0, 17, 0];
        frame[10] = xor(0x50, &frame[..10]);
        assert_eq!(parse(0x60, frame), Response::Value(17, 0));
        frame[3] = 1;
        frame[10] ^= 1;
        assert_eq!(parse(0x60, frame), Response::Unsupported);
        assert!(validate(0x8d, Some(0)).is_err());
        assert!(validate(0x8d, Some(1)).is_ok());
        assert!(validate(0x60, Some(0x100)).is_err());
        assert!(validate(0xd6, Some(4)).is_err());
        assert!(write_percent(0, 0x60, 1).is_err());
        assert!(write_percent(0, 0x8d, 2).is_err());
        assert!(write_percent(0, 0x10, 101).is_err());
        assert_eq!(raw(50, 255).unwrap(), 128);
    }

    #[test]
    fn serial_fallback_requires_unique_product_on_both_sides() {
        let display = Identity {
            vendor: 0x4c2d,
            model: 0x1017,
            serial: 7,
        };
        let unnumbered = Identity {
            serial: 0,
            ..display
        };
        let different = Identity {
            serial: 8,
            ..display
        };
        let another = Identity {
            vendor: 42,
            ..display
        };
        assert!(display.matches(display, false, false));
        assert!(display.matches(unnumbered, true, true));
        assert!(unnumbered.matches(display, true, true));
        assert!(!unnumbered.matches(unnumbered, true, false));
        assert!(!display.matches(unnumbered, false, true));
        assert!(!display.matches(unnumbered, true, false));
        assert!(!display.matches(different, true, true));
        assert!(!display.matches(another, true, true));
    }

    #[test]
    fn identity_and_edid_export_require_valid_blocks() {
        let mut data = vec![0u8; 128];
        data[..16].copy_from_slice(&[
            0, 255, 255, 255, 255, 255, 255, 0, 0x4c, 0x2d, 0x17, 0x10, 1, 2, 3, 4,
        ]);
        data[126] = 1;
        data[127] = 0u8.wrapping_sub(data[..127].iter().fold(0u8, |a, &b| a.wrapping_add(b)));
        assert_eq!(
            Identity::edid(&data),
            Some(Identity {
                vendor: 19501,
                model: 4119,
                serial: 0x04030201
            })
        );
        assert!(complete_edid(data.clone()).is_err());
        data.resize(256, 0);
        assert!(complete_edid(data.clone()).is_err());
        data[128] = 2;
        data[255] = 254;
        assert_eq!(complete_edid(data.clone()).unwrap(), data);
        data[135] ^= 1;
        assert!(complete_edid(data.clone()).is_err());
        data[9] ^= 1;
        assert!(Identity::edid(&data).is_none());
        assert!(Identity::edid(&data[..127]).is_none());
    }
}
