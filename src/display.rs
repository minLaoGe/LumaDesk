//! Read through CoreGraphics and ColorSync, without AppKit or a main-thread dependency.
//! Preview a mode with an app-scoped Quartz transaction. Confirm or revert it
//! by committing the new or original mode for the current login session.

use std::ffi::{c_char, c_void, CStr};
use std::ptr::{null, null_mut};

#[path = "power.rs"]
pub mod power;

#[derive(Debug, Clone, PartialEq)]
pub struct Mode {
    /// This is an I/O Kit mode ID, not a list index. Zero is valid.
    pub id: u32,
    pub width: u32,
    pub height: u32,
    /// Backing pixels, not necessarily the native physical panel size.
    pub pixel_width: u32,
    pub pixel_height: u32,
    /// A zero rate means the system did not report a fixed rate.
    pub hz: f64,
}

#[derive(Debug, Clone)]
pub struct Display {
    pub id: u32,
    pub uuid: String,
    pub name: String,
    pub builtin: bool,
    pub main: bool,
    /// In global desktop points, positive Y downwards.
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
    /// Only a mirror follower reports Some(source).
    pub mirror: Option<u32>,
    pub current: Mode,
    pub modes: Vec<Mode>,
}

type Cf = *const c_void;
type Config = *mut c_void;

#[repr(C)]
struct Bounds {
    x: f64,
    y: f64,
    width: f64,
    height: f64,
}

#[link(name = "CoreGraphics", kind = "framework")]
extern "C" {
    static kCGDisplayShowDuplicateLowResolutionModes: Cf;
    fn CGGetOnlineDisplayList(max: u32, ids: *mut u32, count: *mut u32) -> i32;
    fn CGDisplayIsBuiltin(display: u32) -> u32;
    fn CGDisplayIsMain(display: u32) -> u32;
    fn CGDisplayMirrorsDisplay(display: u32) -> u32;
    fn CGDisplayPrimaryDisplay(display: u32) -> u32;
    fn CGDisplayBounds(display: u32) -> Bounds;
    fn CGDisplayCopyDisplayMode(display: u32) -> Cf;
    fn CGDisplayCopyAllDisplayModes(display: u32, options: Cf) -> Cf;
    fn CGDisplayModeGetIODisplayModeID(mode: Cf) -> i32;
    fn CGDisplayModeGetWidth(mode: Cf) -> usize;
    fn CGDisplayModeGetHeight(mode: Cf) -> usize;
    fn CGDisplayModeGetPixelWidth(mode: Cf) -> usize;
    fn CGDisplayModeGetPixelHeight(mode: Cf) -> usize;
    fn CGDisplayModeGetRefreshRate(mode: Cf) -> f64;
    fn CGDisplayModeIsUsableForDesktopGUI(mode: Cf) -> bool;

    fn CGBeginDisplayConfiguration(out: *mut Config) -> i32;
    fn CGCancelDisplayConfiguration(config: Config) -> i32;
    fn CGCompleteDisplayConfiguration(config: Config, scope: u32) -> i32;
    fn CGConfigureDisplayWithDisplayMode(config: Config, id: u32, mode: Cf, options: Cf) -> i32;
    fn CGConfigureDisplayOrigin(config: Config, id: u32, x: i32, y: i32) -> i32;
    fn CGConfigureDisplayMirrorOfDisplay(config: Config, id: u32, source: u32) -> i32;
}

#[link(name = "CoreFoundation", kind = "framework")]
extern "C" {
    static kCFBooleanTrue: Cf;
    fn CFRelease(value: Cf);
    fn CFArrayGetCount(array: Cf) -> isize;
    fn CFArrayGetValueAtIndex(array: Cf, i: isize) -> Cf;
    fn CFDictionaryCreate(
        allocator: Cf,
        keys: *const Cf,
        values: *const Cf,
        count: isize,
        key_callbacks: Cf,
        value_callbacks: Cf,
    ) -> Cf;
    fn CFDictionaryGetValue(dict: Cf, key: Cf) -> Cf;
    fn CFUUIDCreateString(allocator: Cf, uuid: Cf) -> Cf;
    fn CFStringGetCString(value: Cf, buf: *mut c_char, size: isize, encoding: u32) -> u8;
    fn CFGetTypeID(value: Cf) -> usize;
    fn CFStringGetTypeID() -> usize;
}

#[link(name = "ColorSync", kind = "framework")]
extern "C" {
    static kColorSyncDisplayDeviceClass: Cf;
    static kColorSyncDeviceDescription: Cf;
    fn CGDisplayCreateUUIDFromDisplayID(display: u32) -> Cf;
    fn ColorSyncDeviceCopyDeviceInfo(class: Cf, uuid: Cf) -> Cf;
}

/// Only initialized with non-null objects returned by Create or Copy functions.
struct Owned(Cf);
impl Owned {
    unsafe fn new(value: Cf) -> Option<Self> {
        // Construct lazily: dropping an Owned(null) would call CFRelease(NULL).
        (!value.is_null()).then(|| Self(value))
    }
}

impl Drop for Owned {
    fn drop(&mut self) {
        unsafe { CFRelease(self.0) }
    }
}

unsafe fn cf_text(value: Cf) -> Option<String> {
    if value.is_null() || CFGetTypeID(value) != CFStringGetTypeID() {
        return None;
    }
    const UTF_8: u32 = 0x0800_0100;
    let mut buf = [0 as c_char; 1024];
    if CFStringGetCString(value, buf.as_mut_ptr(), buf.len() as isize, UTF_8) == 0 {
        return None;
    }
    let s = CStr::from_ptr(buf.as_ptr()).to_str().ok()?.trim();
    (!s.is_empty()).then(|| s.to_owned())
}

fn identity(id: u32, builtin: bool) -> (String, String) {
    unsafe {
        let uuid = Owned::new(CGDisplayCreateUUIDFromDisplayID(id));
        let key = uuid
            .as_ref()
            .and_then(|u| Owned::new(CFUUIDCreateString(null(), u.0)))
            .and_then(|s| cf_text(s.0))
            .unwrap_or_else(|| format!("cg-{id}"));
        let name = uuid
            .and_then(|u| {
                Owned::new(ColorSyncDeviceCopyDeviceInfo(
                    kColorSyncDisplayDeviceClass,
                    u.0,
                ))
            })
            .and_then(|dict| cf_text(CFDictionaryGetValue(dict.0, kColorSyncDeviceDescription)))
            .unwrap_or_else(|| {
                if builtin {
                    "内建显示器".into()
                } else {
                    format!("显示器 {id}")
                }
            });
        (key, name)
    }
}

unsafe fn describe(mode: Cf) -> Mode {
    let hz = CGDisplayModeGetRefreshRate(mode);
    Mode {
        id: CGDisplayModeGetIODisplayModeID(mode) as u32,
        width: CGDisplayModeGetWidth(mode) as u32,
        height: CGDisplayModeGetHeight(mode) as u32,
        pixel_width: CGDisplayModeGetPixelWidth(mode) as u32,
        pixel_height: CGDisplayModeGetPixelHeight(mode) as u32,
        hz: if hz.is_finite() && hz > 0.0 { hz } else { 0.0 },
    }
}

struct Modes {
    array: Owned,
}
impl Modes {
    fn get(id: u32) -> Result<Self, String> {
        unsafe {
            // Both entries are process-lifetime constants, no retain callbacks required.
            let options = Owned::new(CFDictionaryCreate(
                null(),
                &kCGDisplayShowDuplicateLowResolutionModes,
                &kCFBooleanTrue,
                1,
                null(),
                null(),
            ))
            .ok_or("无法创建显示模式选项")?;
            Owned::new(CGDisplayCopyAllDisplayModes(id, options.0))
                .map(|array| Self { array })
                .ok_or_else(|| format!("无法读取显示器 {id} 的可用模式"))
        }
    }

    // The array owns all mode references, including the one used during configuration.
    fn desktop_modes(&self) -> impl Iterator<Item = (Cf, Mode)> + '_ {
        let array = self.array.0;
        (0..unsafe { CFArrayGetCount(array) }).filter_map(move |i| unsafe {
            let raw = CFArrayGetValueAtIndex(array, i);
            if raw.is_null() || !CGDisplayModeIsUsableForDesktopGUI(raw) {
                return None;
            }
            let mode = describe(raw);
            (mode.width > 0 && mode.height > 0).then_some((raw, mode))
        })
    }
}

fn check(code: i32, action: &str) -> Result<(), String> {
    if code == 0 {
        Ok(())
    } else {
        Err(format!("{action}失败（CoreGraphics {code}）"))
    }
}

fn online_ids() -> Result<Vec<u32>, String> {
    let mut count = 0;
    unsafe {
        check(
            CGGetOnlineDisplayList(0, null_mut(), &mut count),
            "获取显示器数量",
        )?;
        if count == 0 {
            return Ok(Vec::new());
        }
        let mut ids = vec![0; count as usize];
        check(
            CGGetOnlineDisplayList(count, ids.as_mut_ptr(), &mut count),
            "读取显示器列表",
        )?;
        ids.truncate(count as usize);
        Ok(ids)
    }
}

fn snapshot(id: u32) -> Result<Display, String> {
    let builtin = unsafe { CGDisplayIsBuiltin(id) != 0 };
    let main = unsafe { CGDisplayIsMain(id) != 0 };
    // A hardware follower may not be drawable. Ask Quartz for the primary
    // framebuffer as a fallback; an unmirrored display returns its own ID.
    let source = unsafe {
        match CGDisplayMirrorsDisplay(id) {
            0 => match CGDisplayPrimaryDisplay(id) {
                primary if primary != id => primary,
                _ => 0,
            },
            source => source,
        }
    };
    let bounds = unsafe { CGDisplayBounds(id) };
    let (uuid, name) = identity(id, builtin);

    // A hardware mirror may be online but not drawable. Such a follower
    // can still be unmirrored, even if only its source exposes a mode.
    let current = unsafe {
        let mode = Owned::new(CGDisplayCopyDisplayMode(id))
            .or_else(|| {
                if source == 0 {
                    None
                } else {
                    Owned::new(CGDisplayCopyDisplayMode(source))
                }
            })
            .ok_or_else(|| format!("无法读取 {name} 的当前模式，请刷新显示器列表"))?;
        describe(mode.0)
    };
    let mut modes: Vec<_> = match Modes::get(id) {
        Ok(modes) => modes.desktop_modes().map(|(_, mode)| mode).collect(),
        Err(_) if source != 0 => Vec::new(),
        Err(error) => return Err(error),
    };
    if !modes.iter().any(|m| m.id == current.id) {
        modes.push(current.clone());
    }
    Ok(Display {
        id,
        uuid,
        name,
        builtin,
        main,
        x: bounds.x as i32,
        y: bounds.y as i32,
        width: bounds.width as u32,
        height: bounds.height as u32,
        mirror: (source != 0).then_some(source),
        current,
        modes,
    })
}

pub fn list() -> Result<Vec<Display>, String> {
    let mut views = Vec::new();
    for id in online_ids()? {
        match snapshot(id) {
            Ok(display) => views.push(display),
            // Do not lose every remaining display if one was just unplugged.
            Err(_) if !online_ids()?.contains(&id) => continue,
            Err(error) => return Err(error),
        }
    }
    views.sort_by_key(|d| !d.main);
    Ok(views)
}

// CGDisplayConfiguration.h, CGConfigureOption. Never alter the permanent profile.
#[derive(Copy, Clone, PartialEq)]
#[repr(u32)]
enum Scope {
    Preview = 0,
    Session = 1,
}

fn configure(scope: Scope, stage: impl FnOnce(Config) -> Result<(), String>) -> Result<(), String> {
    let mut config = null_mut();
    unsafe {
        check(CGBeginDisplayConfiguration(&mut config), "开始显示配置")?;
        if config.is_null() {
            return Err("系统未返回显示配置".into());
        }
        if let Err(error) = stage(config) {
            CGCancelDisplayConfiguration(config);
            return Err(error);
        }
        // Complete consumes the configuration whether it succeeds or fails.
        check(
            CGCompleteDisplayConfiguration(config, scope as u32),
            "应用显示配置",
        )
    }
}

fn find(views: &[Display], id: u32) -> Result<&Display, String> {
    views
        .iter()
        .find(|d| d.id == id && id != 0)
        .ok_or_else(|| format!("显示器 {id} 不在线，请刷新显示器列表"))
}

fn independent(views: &[Display], id: u32) -> Result<&Display, String> {
    let display = find(views, id)?;
    if display.mirror.is_some() {
        return Err("请先解除此显示器的镜像".into());
    }
    Ok(display)
}

/// If the app quits before confirmation, macOS reverts an app-only change.
pub fn preview_mode(id: u32, mode: u32) -> Result<(), String> {
    apply_mode(id, mode, Scope::Preview)
}

/// Always stage the mode, even if already active as a temporary preview.
pub fn set_mode(id: u32, mode: u32) -> Result<(), String> {
    apply_mode(id, mode, Scope::Session)
}

fn apply_mode(id: u32, mode: u32, scope: Scope) -> Result<(), String> {
    let views = list()?;
    let display = independent(&views, id)?;
    let modes = Modes::get(id)?;
    if scope == Scope::Preview
        && !modes
            .desktop_modes()
            .any(|(_, m)| m.id == display.current.id)
    {
        return Err("原显示模式无法安全还原，请刷新列表后再试".into());
    }
    let (raw, _) = modes
        .desktop_modes()
        .find(|(_, m)| m.id == mode)
        .ok_or_else(|| format!("显示器 {id} 不支持模式 {mode}，请刷新列表"))?;
    configure(scope, |config| unsafe {
        check(
            CGConfigureDisplayWithDisplayMode(config, id, raw, null()),
            "设置显示模式",
        )
    })
}

fn translated_origins(views: &[Display], id: u32) -> Result<Vec<(u32, i32, i32)>, String> {
    let origin = independent(views, id)?;
    views
        .iter()
        .filter(|d| d.mirror.is_none())
        .map(|d| {
            let x = d.x.checked_sub(origin.x).ok_or("横坐标超出范围")?;
            let y = d.y.checked_sub(origin.y).ok_or("纵坐标超出范围")?;
            Ok((d.id, x, y))
        })
        .collect()
}

fn same_screen(expected: &Display, id: u32, uuid: &str) -> bool {
    // A fallback cg-<number> cannot detect a new screen reusing this slot.
    id != 0
        && expected.id == id
        && !uuid.is_empty()
        && !uuid.starts_with("cg-")
        && uuid != "00000000-0000-0000-0000-000000000000"
        && expected.uuid == uuid
}

fn same_geometry(a: &Display, b: &Display) -> bool {
    same_screen(a, b.id, &b.uuid)
        && a.builtin == b.builtin
        && a.main == b.main
        && a.mirror == b.mirror
        && (a.x, a.y, a.width, a.height) == (b.x, b.y, b.width, b.height)
}

fn layout_unchanged(before: &[Display], now: &[Display]) -> bool {
    before.len() == now.len()
        && before
            .iter()
            .all(|a| now.iter().any(|b| same_geometry(a, b)))
}

fn stage_origins(
    config: Config,
    before: &[Display],
    origins: &[(u32, i32, i32)],
) -> Result<(), String> {
    // Check again inside the transaction, before staging even the first move.
    if !layout_unchanged(before, &list()?) {
        return Err("显示器连接或排列已变化，请刷新后重试".into());
    }
    // Quartz silently breaks mirroring when a follower's origin is set.
    for &(screen, x, y) in origins {
        check(
            unsafe { CGConfigureDisplayOrigin(config, screen, x, y) },
            "设置显示器排列",
        )?;
    }
    Ok(())
}

pub fn set_main(d: &Display) -> Result<(), String> {
    extern "C" {
        fn CGMainDisplayID() -> u32;
    }
    let views = list()?;
    let current = independent(&views, d.id)?;
    if !same_geometry(d, current) {
        return Err("目标显示器或排列已变化，请重新选择主屏".into());
    }
    if current.main {
        return Ok(());
    }
    let origins = translated_origins(&views, d.id)?;
    configure(Scope::Session, |config| {
        stage_origins(config, &views, &origins)
    })?;

    // WindowServer may publish the new primary after the commit returns.
    for attempt in 0..=12 {
        if attempt != 0 {
            std::thread::sleep(std::time::Duration::from_millis(80));
        }
        let main = unsafe { CGMainDisplayID() };
        if main == d.id && same_screen(d, main, &identity(main, d.builtin).0) {
            return Ok(());
        }
    }
    Err("macOS 尚未将所选显示器设为主屏，请刷新显示器列表后重试".into())
}

pub fn move_to(views: &[Display], id: u32, x: i32, y: i32) -> Result<(), String> {
    if !validate_origin(views, id, x, y)? {
        return Ok(());
    }
    configure(Scope::Session, |config| {
        stage_origins(config, views, &[(id, x, y)])
    })
}

fn validate_origin(views: &[Display], id: u32, x: i32, y: i32) -> Result<bool, String> {
    let screen = independent(views, id)?;
    if (x, y) == (screen.x, screen.y) {
        return Ok(false);
    }
    if screen.main || (x, y) == (0, 0) {
        return Err("主显示器的原点固定为 (0, 0)，请移动副屏或更换主屏".into());
    }
    // Accept arbitrary alignments. Quartz closes gaps and resolves overlaps.
    let span_x: i64 = views.iter().map(|d| i64::from(d.width)).sum();
    let span_y: i64 = views.iter().map(|d| i64::from(d.height)).sum();
    if i64::from(x).abs() > span_x || i64::from(y).abs() > span_y {
        return Err("坐标超出当前桌面可排列范围".into());
    }
    Ok(true)
}

// Positive overlap means the projected intervals share desktop points.
// Calculate in i64 so an extreme coordinate cannot wrap into the desktop.
fn overlap(a: i32, a_len: u32, b: i32, b_len: u32) -> i64 {
    let (a, b) = (i64::from(a), i64::from(b));
    (a + i64::from(a_len)).min(b + i64::from(b_len)) - a.max(b)
}

type Origin = (u32, i32, i32);

fn drag_origins(views: &[Display], id: u32, x: i32, y: i32) -> Result<Vec<Origin>, String> {
    let target = independent(views, id)?;
    if (x, y) == (target.x, target.y) {
        return Ok(Vec::new());
    }
    let mut attached = false;
    let mut origins = Vec::new();
    for other in views.iter().filter(|s| s.id != id && s.mirror.is_none()) {
        let dx = overlap(x, target.width, other.x, other.width);
        let dy = overlap(y, target.height, other.y, other.height);
        if dx > 0 && dy > 0 {
            return Err("显示器不能重叠，请将边缘对齐".into());
        }
        attached |= (dx == 0 && dy > 0) || (dy == 0 && dx > 0);
        if target.main {
            // Dragging the primary translates the coordinate system, leaving
            // the primary at (0, 0) and every other independent pair intact.
            origins.push((
                other.id,
                other.x.checked_sub(x).ok_or("横坐标超出范围")?,
                other.y.checked_sub(y).ok_or("纵坐标超出范围")?,
            ));
        }
    }
    if !attached {
        return Err("请将屏幕边缘贴到另一台独立显示器上".into());
    }
    if !target.main {
        origins.push((id, x, y));
    }
    Ok(origins)
}

fn arranged(before: &[Display], now: &[Display], origins: &[Origin]) -> bool {
    before.len() == now.len()
        && before.iter().all(|old| {
            let Ok(screen) = find(now, old.id) else {
                return false;
            };
            let expected = origins
                .iter()
                .find(|o| o.0 == old.id)
                .map(|&(_, x, y)| (x, y))
                .unwrap_or((old.x, old.y));
            same_screen(old, screen.id, &screen.uuid)
                && old.main == screen.main
                && old.mirror == screen.mirror
                && (old.mirror.is_some()
                    || (expected == (screen.x, screen.y)
                        && (old.width, old.height) == (screen.width, screen.height)))
        })
}

// During reconfiguration an intermediate enumeration can omit a display or
// report no usable mode. A commit alone does not prove the requested result.
fn wait_for_layout(check: impl Fn(&[Display]) -> bool, message: &str) -> Result<(), String> {
    for attempt in 0..=15 {
        if attempt > 0 {
            std::thread::sleep(std::time::Duration::from_millis(80));
        }
        if list().is_ok_and(|now| check(&now)) {
            return Ok(());
        }
    }
    Err(message.into())
}

pub fn arrange(views: &[Display], id: u32, x: i32, y: i32) -> Result<(), String> {
    let origins = drag_origins(views, id, x, y)?;
    if origins.is_empty() {
        return Ok(());
    }
    configure(Scope::Session, |config| {
        stage_origins(config, views, &origins)
    })?;
    wait_for_layout(
        |now| arranged(views, now, &origins),
        "macOS 返回的排列与拖动位置不一致，请刷新后检查屏幕边缘是否相接",
    )
}

fn validate_mirror(views: &[Display], id: u32, source: Option<u32>) -> Result<bool, String> {
    let target = find(views, id)?;
    if let Some(other) = source {
        if target.main {
            return Err("主屏不能跟随其他显示器，请先更换主屏".into());
        }
        if id == other {
            return Err("不能镜像同一台显示器".into());
        }
        independent(views, other)?;
        if views.iter().any(|d| d.mirror == Some(id)) {
            return Err("此显示器正作为镜像源，请先解除已有镜像".into());
        }
    } else if views.iter().any(|d| d.mirror == Some(id)) {
        return Err("请在显示副本的屏幕上切回扩展模式".into());
    }
    Ok(target.mirror != source)
}

// Other apps can create virtual displays too. On affected macOS versions
// putting one on the follower side can crash WindowServer (SimpleDisplay,
// docs/real-disable-vm). The source side is safe and detaching stays allowed.
fn virtual_follower(id: u32) -> bool {
    extern "C" {
        fn dlsym(lib: *mut c_void, name: *const c_char) -> *mut c_void;
        fn CFStringCreateWithCString(alloc: Cf, s: *const c_char, encoding: u32) -> Cf;
    }
    unsafe {
        let symbol = dlsym(
            (-2isize) as *mut c_void,
            b"CoreDisplay_DisplayCreateInfoDictionary\0".as_ptr().cast(),
        );
        if symbol.is_null() {
            return false;
        }
        let info: unsafe extern "C" fn(u32) -> Cf = std::mem::transmute(symbol);
        let Some(dict) = Owned::new(info(id)) else {
            return false;
        };
        let key = CFStringCreateWithCString(
            null(),
            b"kCGDisplayIsVirtualDevice\0".as_ptr().cast(),
            0x0800_0100,
        );
        Owned::new(key).is_some_and(|k| CFDictionaryGetValue(dict.0, k.0) == kCFBooleanTrue)
    }
}

fn stage_mirror(
    config: Config,
    before: &[Display],
    id: u32,
    source: Option<u32>,
) -> Result<(), String> {
    if !layout_unchanged(before, &list()?) {
        return Err("显示器连接或排列已变化，请重新选择镜像源".into());
    }
    if source.is_some() && virtual_follower(id) {
        return Err("虚拟屏只能作为镜像源，请选择实体屏显示副本".into());
    }
    check(
        unsafe { CGConfigureDisplayMirrorOfDisplay(config, id, source.unwrap_or(0)) },
        "切换镜像",
    )
}

fn mirror_applied(before: &[Display], now: &[Display], id: u32, source: Option<u32>) -> bool {
    let still_present = |i| {
        find(before, i)
            .is_ok_and(|expected| now.iter().any(|d| same_screen(expected, d.id, &d.uuid)))
    };
    if !still_present(id) {
        return false;
    }
    match source {
        Some(src) => {
            still_present(src)
                && find(now, id).is_ok_and(|target| target.mirror == Some(src))
                && independent(now, src).is_ok()
        }
        None => independent(now, id).is_ok() && !now.iter().any(|d| d.mirror == Some(id)),
    }
}

pub fn mirror(views: &[Display], id: u32, source: Option<u32>) -> Result<(), String> {
    if !validate_mirror(views, id, source)? {
        return Ok(());
    }
    configure(Scope::Session, |config| {
        stage_mirror(config, views, id, source)
    })?;
    wait_for_layout(
        |now| mirror_applied(views, now, id, source),
        "未能确认显示器的镜像状态，请刷新后检查实际设置",
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    static STAGING: std::sync::Mutex<()> = std::sync::Mutex::new(());

    fn setup() -> Vec<Display> {
        let mode = Mode {
            id: 0,
            width: 1920,
            height: 1080,
            pixel_width: 3840,
            pixel_height: 2160,
            hz: 60.0,
        };
        let main = Display {
            id: 1,
            uuid: "a".into(),
            name: "A".into(),
            builtin: false,
            main: true,
            x: 0,
            y: 0,
            width: 1920,
            height: 1080,
            mirror: None,
            current: mode.clone(),
            modes: vec![mode],
        };
        let secondary = Display {
            id: 2,
            uuid: "b".into(),
            name: "B".into(),
            main: false,
            x: -1920,
            y: 360,
            ..main.clone()
        };
        let follower = Display {
            id: 3,
            uuid: "c".into(),
            name: "C".into(),
            main: false,
            mirror: Some(1),
            ..main.clone()
        };
        vec![main, secondary, follower]
    }

    #[test]
    fn null_cf_references_can_be_handled_without_releasing_them() {
        assert!(unsafe { Owned::new(null()) }.is_none());
    }

    #[test]
    fn main_selection_preserves_spacing_and_skips_mirror_followers() {
        let views = setup();
        assert_eq!(
            translated_origins(&views, 2).unwrap(),
            [(1, 1920, -360), (2, 0, 0)]
        );
        assert!(translated_origins(&views, 3).is_err());
        assert!(translated_origins(&views, 99).is_err());
    }

    #[test]
    fn main_identity_requires_both_the_slot_and_a_real_uuid() {
        let mut target = setup().remove(1);
        assert!(same_screen(&target, 2, "b"));
        assert!(!same_screen(&target, 1, "b"));
        assert!(!same_screen(&target, 2, "a"));
        for fallback in ["", "cg-2", "00000000-0000-0000-0000-000000000000"] {
            target.uuid = fallback.into();
            assert!(!same_screen(&target, 2, fallback));
        }
    }

    #[test]
    fn main_guard_detects_new_screens_reused_slots_and_layout_changes() {
        let before = setup();
        let mut now = before.clone();
        now.reverse();
        assert!(layout_unchanged(&before, &now));
        assert!(!layout_unchanged(&before, &before[..1]));
        assert!(!layout_unchanged(&before[..1], &before));
        for change in [
            |d: &mut Display| d.uuid = "replacement".into(),
            |d: &mut Display| d.id = 42,
            |d: &mut Display| d.x += 1,
            |d: &mut Display| d.y -= 1,
            |d: &mut Display| d.width += 1,
            |d: &mut Display| d.height -= 1,
            |d: &mut Display| d.main = false,
            |d: &mut Display| d.mirror = Some(2),
        ] {
            let mut now = before.clone();
            change(&mut now[0]);
            assert!(!layout_unchanged(&before, &now));
        }
    }

    // No path through this helper calls CGCompleteDisplayConfiguration.
    fn stage_then_cancel(stage: impl FnOnce(Config) -> Result<(), String>) {
        let mut config = null_mut();
        assert_eq!(unsafe { CGBeginDisplayConfiguration(&mut config) }, 0);
        assert!(!config.is_null());
        let staged = stage(config);
        let cancelled = unsafe { CGCancelDisplayConfiguration(config) };
        assert_eq!(cancelled, 0);
        staged.unwrap();
    }

    #[test]
    #[ignore = "requires two independent displays; stages the origins and cancels without committing"]
    fn stage_main_and_cancel() {
        let _lock = STAGING.lock().unwrap();
        let before = list().unwrap();
        let Some(target) = before.iter().find(|d| !d.main && d.mirror.is_none()) else {
            eprintln!("No independent secondary display available");
            return;
        };
        let origins = translated_origins(&before, target.id).unwrap();
        stage_then_cancel(|config| stage_origins(config, &before, &origins));
        assert!(layout_unchanged(&before, &list().unwrap()));
    }

    #[test]
    #[ignore = "requires two independent displays; no layout or mirror change is committed"]
    fn stage_arrangement_and_mirror_then_cancel() {
        let _lock = STAGING.lock().unwrap();
        let before = list().unwrap();
        if before.len() != 2 || before.iter().any(|d| d.mirror.is_some()) {
            eprintln!("Requires exactly two independent screens");
            return;
        }
        let primary = before.iter().find(|d| d.main).unwrap();
        // Never stage the virtual-as-follower direction, even in a dry run.
        let Some(target) = before.iter().find(|d| !d.main && d.builtin) else {
            eprintln!("Requires the laptop panel as secondary");
            return;
        };
        let right = i32::try_from(primary.width).unwrap();
        let x = if target.x == right {
            -i32::try_from(target.width).unwrap()
        } else {
            right
        };
        let origins = drag_origins(&before, target.id, x, 0).unwrap();
        stage_then_cancel(|config| stage_origins(config, &before, &origins));
        assert!(layout_unchanged(&before, &list().unwrap()));
        assert!(validate_mirror(&before, target.id, Some(primary.id)).unwrap());
        stage_then_cancel(|config| stage_mirror(config, &before, target.id, Some(primary.id)));
        assert!(layout_unchanged(&before, &list().unwrap()));
    }

    #[test]
    fn coordinate_overflow_is_rejected_before_starting_a_transaction() {
        let mut views = setup();
        views[1].x = i32::MIN;
        assert!(translated_origins(&views, 2).is_err());
        assert!(validate_origin(&views, 2, 100, i32::MIN).is_err());
    }

    #[test]
    fn origin_requires_an_independent_screen_and_preserves_the_main_screen() {
        let views = setup();
        assert!(validate_origin(&views, 1, 1, 1).is_err());
        assert!(validate_origin(&views, 2, 0, 0).is_err());
        assert!(validate_origin(&views, 3, 0, 1080).is_err());
        assert!(!validate_origin(&views, 2, -1920, 360).unwrap());
        for (x, y) in [(-1920, 0), (1920, 0), (0, 1080), (0, -1080)] {
            assert!(validate_origin(&views, 2, x, y).unwrap());
        }
    }

    #[test]
    fn secondary_drag_accepts_a_single_point_of_edge_contact_and_rejects_bad_positions() {
        let views = setup();
        assert_eq!(
            drag_origins(&views, 2, 1920, 1079).unwrap(),
            [(2, 1920, 1079)]
        );
        assert_eq!(
            drag_origins(&views, 2, 50, -1080).unwrap(),
            [(2, 50, -1080)]
        );
        assert!(drag_origins(&views, 2, -1920, 360).unwrap().is_empty());
        for (x, y) in [
            (0, 0),
            (1919, 0),
            (1921, 0),
            (1920, 1080),
            (i32::MIN, i32::MAX),
        ] {
            assert!(drag_origins(&views, 2, x, y).is_err());
        }
        assert!(drag_origins(&views, 1, i32::MAX, i32::MIN).is_err());
        assert!(drag_origins(&views, 3, 1920, 0).is_err());
        assert!(drag_origins(&views[..1], 1, 0, -1080).is_err());
    }

    #[test]
    fn dragging_main_translates_other_screens_and_preserves_mirror_group() {
        let mut views = setup();
        views.push(Display {
            id: 4,
            uuid: "four".into(),
            x: -3840,
            ..views[1].clone()
        });
        let origins = drag_origins(&views, 1, -1920, -720).unwrap();
        assert_eq!(origins, [(2, 0, 1080), (4, -1920, 1080)]);
        assert!(!arranged(&views, &views, &origins));
        let mut now = views.clone();
        for &(id, x, y) in &origins {
            let d = now.iter_mut().find(|s| s.id == id).unwrap();
            d.x = x;
            d.y = y;
        }
        assert!(arranged(&views, &now, &origins));
        now[2].mirror = None;
        assert!(!arranged(&views, &now, &origins));
        now[2].mirror = Some(1);
        now[1].uuid = "replaced".into();
        assert!(!arranged(&views, &now, &origins));
    }

    #[test]
    fn mirror_topology_rejects_loops_and_allows_unmirroring() {
        let views = setup();
        assert!(validate_mirror(&views, 2, Some(2)).is_err());
        assert!(validate_mirror(&views, 2, Some(3)).is_err());
        assert!(validate_mirror(&views, 1, Some(2)).is_err());
        assert!(validate_mirror(&views, 2, Some(0)).is_err());
        assert!(validate_mirror(&views, 4, None).is_err());
        assert!(validate_mirror(&views, 3, None).unwrap());
        assert!(validate_mirror(&views, 2, Some(1)).unwrap());
        assert!(!validate_mirror(&views, 3, Some(1)).unwrap());
        assert!(validate_mirror(&views[..2], 1, Some(2)).is_err());
        assert!(validate_mirror(&views, 1, None).is_err());
    }

    #[test]
    fn mirror_readback_requires_the_expected_direction_and_both_identities() {
        let views = setup();
        let mut now = views.clone();
        now[1].mirror = Some(1);
        assert!(mirror_applied(&views, &now, 2, Some(1)));
        assert!(!mirror_applied(&views, &now, 2, None));
        assert!(!mirror_applied(&views, &now[..1], 2, Some(1)));
        assert!(!mirror_applied(&views, &now, 1, Some(2)));
        assert!(mirror_applied(&now, &views, 2, None));
        now[0].uuid = "replaced".into();
        assert!(!mirror_applied(&views, &now, 2, Some(1)));
        now[0].uuid = views[0].uuid.clone();
        now[1].uuid = "replaced".into();
        assert!(!mirror_applied(&views, &now, 2, Some(1)));
    }

    #[test]
    #[ignore = "requires an active macOS desktop and an attached screen"]
    fn read_only_live_display_enumeration() {
        let views = list().unwrap();
        assert!(views[0].main);
        for display in views {
            assert_ne!(display.id, 0);
            assert!(!display.uuid.is_empty());
            assert!(!display.name.is_empty());
            assert!(display.modes.iter().any(|m| m.id == display.current.id));
            assert!(display.modes.iter().all(|m| m.hz.is_finite()));
        }
    }
}
