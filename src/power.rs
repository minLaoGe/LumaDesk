//! Soft-disconnect only explicitly selected secondary physical displays.
//! A sleeping screen, an unplugged cable, and a display disconnected by another
//! application must never be mistaken for one of our own recovery entries.
use super::*;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::HashSet;
use std::io::Write;
use std::os::unix::fs::OpenOptionsExt;
use std::path::PathBuf;
use std::sync::OnceLock;
use std::time::Duration;

type Enumerate = unsafe extern "C" fn(u32, *mut u32, *mut u32) -> i32;
type Enable = unsafe extern "C" fn(Config, u32, bool) -> i32;
type Info = unsafe extern "C" fn(u32) -> Cf;

#[link(name = "Security", kind = "framework")]
extern "C" {
    fn SessionGetInfo(session: u32, current: *mut u32, flags: *mut u32) -> i32;
}
extern "C" {
    fn dlsym(lib: *mut c_void, name: *const c_char) -> *mut c_void;
    fn dlopen(path: *const c_char, flags: i32) -> *mut c_void;
    fn sysctlbyname(
        key: *const c_char,
        buf: *mut c_void,
        size: *mut usize,
        val: *const c_void,
        n: usize,
    ) -> i32;
    fn CGDisplayIsActive(id: u32) -> u32;
    fn CGDisplayIsOnline(id: u32) -> u32;
    fn CGDisplayIsInMirrorSet(id: u32) -> u32;
    fn CGDisplayIsAsleep(id: u32) -> u32;
    fn CGDisplayVendorNumber(id: u32) -> u32;
    fn CGDisplayModelNumber(id: u32) -> u32;
    fn CGDisplaySerialNumber(id: u32) -> u32;
    fn CFStringCreateWithCString(alloc: Cf, s: *const c_char, encoding: u32) -> Cf;
    static kCFBooleanFalse: Cf;
}

struct Api {
    enumerate: Enumerate,
    enable: Enable,
    info: Info,
}

impl Api {
    fn get() -> Result<&'static Self, String> {
        static API: OnceLock<Option<Api>> = OnceLock::new();
        API.get_or_init(|| unsafe {
            // Retain frameworks for the lifetime of the resolved function pointers.
            let sky = dlopen(
                b"/System/Library/PrivateFrameworks/SkyLight.framework/SkyLight\0"
                    .as_ptr()
                    .cast(),
                6,
            );
            let core = dlopen(
                b"/System/Library/Frameworks/CoreDisplay.framework/CoreDisplay\0"
                    .as_ptr()
                    .cast(),
                6,
            );
            let resolve = |lib: *mut c_void, choices: &[&[u8]]| {
                [lib, (-2isize) as *mut c_void]
                    .into_iter()
                    .filter(|h| !h.is_null())
                    .find_map(|h| {
                        choices
                            .iter()
                            .map(|s| dlsym(h, s.as_ptr().cast()))
                            .find(|p| !p.is_null())
                    })
            };
            let enumerate = resolve(sky, &[b"CGSGetDisplayList\0", b"SLSGetDisplayList\0"])?;
            let enable = resolve(
                sky,
                &[
                    b"CGSConfigureDisplayEnabled\0",
                    b"SLSConfigureDisplayEnabled\0",
                ],
            )?;
            let info = resolve(core, &[b"CoreDisplay_DisplayCreateInfoDictionary\0"])?;
            Some(Self {
                enumerate: std::mem::transmute::<*mut c_void, Enumerate>(enumerate),
                enable: std::mem::transmute::<*mut c_void, Enable>(enable),
                info: std::mem::transmute::<*mut c_void, Info>(info),
            })
        })
        .as_ref()
        .ok_or_else(|| {
            tr(
                "此版本的 macOS 未提供副屏开关接口",
                "This version of macOS cannot switch secondary displays on or off",
            )
            .into()
        })
    }

    fn slots(&self) -> Result<Vec<u32>, String> {
        let mut ids = [0u32; 128];
        let mut n = 0;
        check(
            unsafe { (self.enumerate)(ids.len() as u32, ids.as_mut_ptr(), &mut n) },
            tr("读取显示器通道", "read display channels"),
        )?;
        if n as usize >= ids.len() {
            return Err(tr(
                "无法取得完整显示器列表",
                "Could not retrieve the full display list",
            )
            .into());
        }
        Ok(ids[..n as usize]
            .iter()
            .copied()
            .filter(|x| *x != 0)
            .collect())
    }
    fn physical(&self, id: u32) -> bool {
        if unsafe { CGDisplayIsBuiltin(id) == 1 } {
            return true;
        }
        let tag = Tag::read(id);
        if tag.vendor == 0
            || tag.model == 0
            || tag.vendor == 0x4c44
            || (tag.vendor, tag.model) == (0x756e6b6e, 0x76697274)
        {
            return false;
        }
        unsafe {
            let Some(dict) = Owned::new((self.info)(id)) else {
                return false;
            };
            // Require explicitly physical output. AirPlay and virtual displays
            // are not safe fallback screens if the laptop panel is disabled.
            let flags = [
                "kCGDisplayIsVirtualDevice\0",
                "kCGDisplayIsAirPlay\0",
                "kCGDisplayIsDFR\0",
                "kCGDisplayIsHydraDestinationDisplay\0",
            ];
            flags.iter().enumerate().all(|(i, key)| {
                let text = CFStringCreateWithCString(null(), key.as_ptr().cast(), 0x0800_0100);
                let Some(k) = Owned::new(text) else {
                    return false;
                };
                let value = CFDictionaryGetValue(dict.0, k.0);
                value == kCFBooleanFalse || (i >= 2 && value.is_null())
            })
        }
    }
    fn eligible(&self, id: u32) -> bool {
        unsafe { drawable(id) && CGDisplayIsInMirrorSet(id) == 0 && self.physical(id) }
    }
    fn slot_uuid(&self, id: u32) -> Option<String> {
        unsafe {
            let dict = Owned::new((self.info)(id))?;
            let key = Owned::new(CFStringCreateWithCString(
                null(),
                b"kCGDisplayUUID\0".as_ptr().cast(),
                0x0800_0100,
            ))?;
            cf_text(CFDictionaryGetValue(dict.0, key.0)).filter(|uuid| reliable_uuid(uuid))
        }
    }
    fn change(
        &self,
        id: u32,
        enabled: bool,
        guard: impl FnOnce() -> Result<(), String>,
    ) -> Result<(), String> {
        configure(Scope::Session, |config| {
            guard()?;
            check(
                unsafe { (self.enable)(config, id, enabled) },
                if enabled {
                    tr("恢复副屏", "reconnect the secondary display")
                } else {
                    tr("关闭副屏", "disconnect the secondary display")
                },
            )
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
struct Tag {
    vendor: u32,
    model: u32,
    serial: u32,
    builtin: bool,
}
impl Tag {
    fn read(id: u32) -> Self {
        unsafe {
            Self {
                vendor: CGDisplayVendorNumber(id),
                model: CGDisplayModelNumber(id),
                serial: CGDisplaySerialNumber(id),
                builtin: CGDisplayIsBuiltin(id) == 1,
            }
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct Monitor {
    id: u32,
    uuid: String,
    tag: Tag,
}

impl Monitor {
    fn capture(d: &Display) -> Self {
        Self {
            id: d.id,
            uuid: d.uuid.clone(),
            tag: Tag::read(d.id),
        }
    }
    fn active_as(&self, api: &Api, main: bool) -> bool {
        reliable_uuid(&self.uuid)
            && api.eligible(self.id)
            && Tag::read(self.id) == self.tag
            && identity(self.id, self.tag.builtin).0 == self.uuid
            && unsafe { CGDisplayIsMain(self.id) == u32::from(main) }
    }
    // On Apple Silicon an offline display often loses its public UUID.
    // Re-resolve the hardware every time, never blindly reuse a stale CG ID.
    fn locate(&self, slots: &[(u32, Tag)]) -> Result<u32, String> {
        let candidates: Vec<_> = slots
            .iter()
            .filter(|(_, t)| {
                t.builtin == self.tag.builtin
                    && (t.builtin
                        || (t.vendor != 0
                            && t.model != 0
                            && t.vendor == self.tag.vendor
                            && t.model == self.tag.model
                            && (t.serial == 0
                                || self.tag.serial == 0
                                || t.serial == self.tag.serial)))
            })
            .collect();
        match candidates.as_slice() {
            [(id, t)]
                if t.builtin
                    || *id == self.id
                    || (t.serial != 0 && t.serial == self.tag.serial) =>
            {
                Ok(*id)
            }
            [] => Err(tr("未找到原副屏，请检查连接或重新插拔视频线", "Could not find the original secondary display. Check the connection or reconnect the video cable.").into()),
            _ => Err(tr("无法唯一识别原副屏，请检查连接后重试", "Could not identify the original secondary display unambiguously. Check the connection and try again.").into()),
        }
    }
    // Some offline slots lose their vendor, product or serial. Only a unique
    // non-placeholder UUID can fill in missing fields, never override them.
    fn locate_by_uuid(
        &self,
        slots: &[(u32, Tag)],
        uuid: impl Fn(u32) -> Option<String>,
    ) -> Option<u32> {
        if self.tag.builtin || !reliable_uuid(&self.uuid) {
            return None;
        }
        let mut matches = slots
            .iter()
            .filter(|(id, _)| uuid(*id).is_some_and(|u| u.eq_ignore_ascii_case(&self.uuid)));
        let &(id, t) = matches.next()?;
        (matches.next().is_none()
            && !t.builtin
            && (t.vendor == 0 || t.model == 0 || t.serial == 0)
            && (t.vendor == 0 || t.vendor == self.tag.vendor)
            && (t.model == 0 || t.model == self.tag.model)
            && (t.serial == 0 || self.tag.serial == 0 || t.serial == self.tag.serial))
            .then_some(id)
    }
    fn resolve(&self, api: &Api) -> Result<u32, String> {
        let slots = api
            .slots()?
            .into_iter()
            .map(|id| (id, Tag::read(id)))
            .collect::<Vec<_>>();
        let slot_uuid = |id| api.slot_uuid(id);
        let id = match self.locate(&slots) {
            Ok(id) => id,
            Err(e) => self
                .locate_by_uuid(&slots, slot_uuid)
                .filter(|id| unsafe { CGDisplayIsOnline(*id) == 0 })
                .ok_or(e)?,
        };
        let matches = if unsafe { CGDisplayIsOnline(id) == 1 } {
            identity(id, self.tag.builtin).0 == self.uuid
        } else if let Some(uuid) = slot_uuid(id) {
            uuid.eq_ignore_ascii_case(&self.uuid)
        } else {
            // If the private UUID is missing too, require an intact hardware tag.
            Tag::read(id) == self.tag || (self.tag.builtin && Tag::read(id).builtin)
        };
        if !matches {
            return Err(tr(
                "原副屏的设备标识已改变，请重新检测",
                "The secondary display's hardware ID has changed. Scan for displays again.",
            )
            .into());
        }
        Ok(id)
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct Saved {
    #[serde(flatten)]
    target: Monitor,
    name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    replacement: Option<Monitor>,
}

impl Saved {
    fn row(&self) -> Value {
        json!({"id":self.target.id,"uuid":self.target.uuid,"name":self.name,"builtin":self.target.tag.builtin})
    }
    fn capture(d: &Display) -> Self {
        Self {
            target: Monitor::capture(d),
            name: d.name.clone(),
            replacement: None,
        }
    }
    // A reconnect or a failed handoff may undo a role change. Never
    // overrule another selected primary, or infer intent from a legacy entry.
    fn restore_role(&self, api: &Api, owned: &HashSet<u32>) -> Result<(), String> {
        let Some(main) = &self.replacement else { return Ok(()) };
        if !main.active_as(api, true) || self.status() != Panel::Ready {
            return Ok(());
        }
        let views = list()?;
        let mut original = self.target.clone();
        // Re-enabling a monitor can assign it a different CGDirectDisplayID.
        // Rebind by UUID, then verify the tag and uniqueness in the fresh list.
        original.id = self.target.resolve(api)?;
        let promote = verify_pair(&views, main, &original, owned, |id| {
            api.eligible(id).then(|| Tag::read(id))
        })?;
        set_main_from(&views, promote, || {})
    }
    fn status(&self) -> Panel {
        let Ok(ids) = online_ids() else { return Panel::Unknown };
        for id in ids {
            let builtin = unsafe { CGDisplayIsBuiltin(id) == 1 };
            if builtin == self.target.tag.builtin && identity(id, builtin).0 == self.target.uuid {
                return if drawable(id) {
                    Panel::Ready
                } else {
                    Panel::Starting
                };
            }
        }
        Panel::Absent
    }
    fn restore(&self, api: &Api) -> Result<(), String> {
        let mut reason = tr(
            "系统尚未重新连接副屏",
            "macOS has not reconnected the secondary display",
        )
        .to_string();
        for _ in 0..3 {
            if self.status() == Panel::Ready {
                return Ok(());
            }
            let result = self.target.resolve(api).and_then(|id| {
                // Online during a mode negotiation is not yet a usable desktop.
                if unsafe { CGDisplayIsOnline(id) == 1 } {
                    return Ok(());
                }
                api.change(id, true, || {
                    if self.target.resolve(api)? != id {
                        return Err(
                            tr("显示器连接已变更", "The display connection has changed").into()
                        );
                    }
                    Ok(())
                })
            });
            if let Err(e) = result {
                reason = e;
            }
            // Even a nonzero commit result can be followed by a successful
            // transition. Keep the recovery entry until the desktop is back.
            if wait_for_panel(16, || self.status(), || std::thread::sleep(POLL)) {
                return Ok(());
            }
        }
        Err(tr_format!(
            "{}：{reason}。请检查线缆或打开笔记本上盖后重试。",
            "{} — {reason}\nCheck the cable or open the laptop lid and try again.",
            self.name
        ))
    }
}

const POLL: Duration = Duration::from_millis(100);
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
enum Panel {
    Unknown,
    Absent,
    Starting,
    Ready,
}

fn drawable(id: u32) -> bool {
    unsafe {
        if CGDisplayIsOnline(id) != 1 || CGDisplayIsActive(id) != 1 || CGDisplayIsAsleep(id) != 0 {
            return false;
        }
        let bounds = CGDisplayBounds(id);
        bounds.width > 1.0 && bounds.height > 1.0
    }
}

fn wait_for_panel(
    attempts: usize,
    mut status: impl FnMut() -> Panel,
    mut tick: impl FnMut(),
) -> bool {
    let mut stable = 0;
    for _ in 0..attempts {
        tick();
        stable = if status() == Panel::Ready {
            stable + 1
        } else {
            0
        };
        if stable >= 3 {
            return true;
        }
    }
    false
}

#[derive(Debug, PartialEq, Eq)]
enum Disconnect {
    Confirmed,
    LostMain,
    Unconfirmed,
}

fn check_disconnect(
    mut sample: impl FnMut() -> (bool, Panel),
    mut tick: impl FnMut(),
) -> Disconnect {
    let mut stable = 0;
    let mut missing = 0;
    for _ in 0..30 {
        tick();
        let (main_ok, target) = sample();
        // A mode set can temporarily blank both outputs. A single sample
        // must neither undo a successful switch nor confirm a transient one.
        missing = if main_ok { 0 } else { missing + 1 };
        if missing >= 3 {
            return Disconnect::LostMain;
        }
        stable = if main_ok && target == Panel::Absent {
            stable + 1
        } else {
            0
        };
        if stable >= 5 {
            return Disconnect::Confirmed;
        }
    }
    Disconnect::Unconfirmed
}

fn allowed(
    screens: &[Display],
    target: u32,
    owned: &HashSet<u32>,
    usable: impl Fn(u32) -> bool,
) -> Result<u32, String> {
    let d = find(screens, target)?;
    if d.main {
        return Err(tr("主屏不能关闭", "The main display cannot be turned off").into());
    }
    if owned.contains(&d.id) {
        return Err(tr("虚拟屏请使用移除功能", "Use Remove for virtual displays").into());
    }
    if d.mirror.is_some() || screens.iter().any(|x| x.mirror == Some(d.id)) {
        return Err(tr("请先解除镜像", "Stop mirroring first").into());
    }
    if !usable(d.id) || !reliable_uuid(&d.uuid) {
        return Err(tr(
            "副屏未唤醒或无法确认其物理连接",
            "The secondary display is asleep or its physical connection could not be verified",
        )
        .into());
    }
    screens
        .iter()
        .find(|s| {
            s.main && s.id != target && !owned.contains(&s.id) && s.mirror.is_none() && usable(s.id)
        })
        .map(|s| s.id)
        .ok_or(
            tr(
                "请保留一台已唤醒且独立工作的实体主屏",
                "Keep an independent physical main display awake and connected",
            )
            .into(),
        )
}

// Only operate on one unambiguous, independent pair. The same check applies
// in both directions, including after the old main has become a secondary.
fn verify_pair<'a>(
    screens: &'a [Display],
    main: &Monitor,
    secondary: &Monitor,
    owned: &HashSet<u32>,
    probe: impl Fn(u32) -> Option<Tag>,
) -> Result<&'a Display, String> {
    let changed = tr(
        "主屏或替代屏已变化，请刷新后重试",
        "The main or replacement display has changed. Refresh and try again.",
    );
    if screens.iter().filter(|d| d.main).count() != 1 || main.id == secondary.id {
        return Err(changed.into());
    }
    for expected in [main, secondary] {
        let d = find(screens, expected.id)?;
        if !same_screen(d, expected.id, &expected.uuid)
            || d.main != (expected.id == main.id)
            || d.builtin != expected.tag.builtin
            || screens.iter().filter(|s| s.uuid == d.uuid).count() != 1
            || screens.iter().any(|s| s.mirror == Some(d.id))
        {
            return Err(changed.into());
        }
    }
    let physical = |id| {
        let expected = if id == main.id { main } else { secondary };
        id == expected.id && probe(id) == Some(expected.tag)
    };
    allowed(screens, secondary.id, owned, physical)?;
    find(screens, secondary.id)
}

#[derive(Serialize, Deserialize, Default)]
pub struct Power {
    session: String,
    saved: Vec<Saved>,
}

fn session() -> Result<String, String> {
    let mut boot = [0u8; 64];
    let mut len = boot.len();
    let mut login = 0u32;
    unsafe {
        if sysctlbyname(
            b"kern.bootsessionuuid\0".as_ptr().cast(),
            boot.as_mut_ptr().cast(),
            &mut len,
            null(),
            0,
        ) != 0
            || SessionGetInfo(u32::MAX, &mut login, null_mut()) != 0
            || login == 0
            || len == 0
            || len > boot.len()
        {
            return Err(tr("无法确认当前登录会话，已停用关闭副屏功能", "Unable to verify the current login session. Turning off secondary displays is disabled.").into());
        }
    }
    Ok(format!(
        "{}-{login}",
        String::from_utf8_lossy(&boot[..len]).trim_end_matches('\0')
    ))
}

fn path() -> Result<PathBuf, String> {
    Ok(PathBuf::from(
        std::env::var_os("HOME")
            .ok_or(tr("缺少用户目录", "Could not locate the home directory"))?,
    )
    .join("Library/Application Support/LumaDesk/suspended.json"))
}

impl Power {
    // Render the same capability checks in the read-only preview. Never load,
    // prune or restore the running application's saved screens from here.
    pub fn preview(&mut self) -> Result<(), String> {
        self.session = session()?;
        Ok(())
    }
    pub fn startup(&mut self) -> Result<(), String> {
        let current = session()?;
        match std::fs::read(path()?) {
            Ok(bytes) => {
                let previous: Self = serde_json::from_slice(&bytes).map_err(|_| {
                    tr(
                        "无法读取副屏恢复记录",
                        "Could not read the secondary display recovery record",
                    )
                })?;
                if previous.session == current {
                    self.saved = previous.saved
                }
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => return Err(e.to_string()),
        }
        self.session = current;
        self.topology(&HashSet::new())
    }
    fn persist(&self) -> Result<(), String> {
        if self.session.is_empty() {
            return Err(tr(
                "当前会话的恢复功能尚未就绪",
                "Display recovery is not ready for this login session",
            )
            .into());
        }
        let file = path()?;
        let tmp = file.with_extension(format!("{}.tmp", std::process::id()));
        let data = serde_json::to_vec(self).map_err(|e| e.to_string())?;
        std::fs::create_dir_all(file.parent().unwrap())
            .and_then(|_| {
                std::fs::OpenOptions::new()
                    .create_new(true)
                    .write(true)
                    .mode(0o600)
                    .open(&tmp)
            })
            .and_then(|mut f| {
                f.write_all(&data)?;
                f.sync_all()
            })
            .and_then(|_| std::fs::rename(&tmp, &file))
            .map_err(|e| {
                tr_format!(
                    "无法保存副屏恢复记录：{e}",
                    "Could not save the secondary display recovery record ({e})"
                )
            })
    }
    pub fn rows(&self) -> Value {
        Value::Array(
            self.saved
                .iter()
                .filter(|s| s.status() == Panel::Absent)
                .map(Saved::row)
                .collect(),
        )
    }
    pub fn reason(&self, screens: &[Display], id: u32, owned: &HashSet<u32>) -> Option<String> {
        let api = match Api::get() {
            Ok(api) => api,
            Err(e) => return Some(e),
        };
        if self.session.is_empty() {
            return Some(tr("恢复功能尚未就绪", "Display recovery is not ready").into());
        }
        allowed(screens, id, owned, |i| api.eligible(i)).err()
    }
    fn prune(&mut self) -> Result<(), String> {
        let n = self.saved.len();
        self.saved.retain(|x| x.status() != Panel::Ready);
        if self.saved.len() != n {
            self.persist()?
        }
        Ok(())
    }
    pub fn disconnect(&mut self, d: &Display, owned: &HashSet<u32>) -> Result<(), String> {
        self.disconnect_secondary(&Saved::capture(d), owned, || Ok(()))
    }
    pub fn disconnect_main(
        &mut self,
        d: &Display,
        replacement: &Display,
        owned: &HashSet<u32>,
        prepare: impl FnOnce() -> Result<(), String>,
    ) -> Result<(), String> {
        if self.session.is_empty() || self.session != session()? {
            return Err(tr(
                "当前会话的恢复功能尚未就绪",
                "Display recovery is not ready for this login session",
            )
            .into());
        }
        let api = Api::get()?;
        let mut saved = Saved::capture(d);
        let next = Monitor::capture(replacement);
        let views = list()?;
        let promote = verify_pair(&views, &saved.target, &next, owned, |id| {
            api.eligible(id).then(|| Tag::read(id))
        })?;
        if !same_geometry(d, find(&views, d.id)?)
            || !same_geometry(replacement, promote)
            || saved.target.resolve(api)? != d.id
        {
            return Err(tr(
                "原主屏已变化，未关闭显示器",
                "The original main display changed. No display was disconnected.",
            )
            .into());
        }
        saved.replacement = Some(next.clone());
        let mut submitted = false;
        let result = set_main_from(&views, promote, || submitted = true).and_then(|()| {
            let status = || {
                if next.active_as(api, true) && saved.target.active_as(api, false) {
                    Panel::Ready
                } else {
                    Panel::Starting
                }
            };
            if !wait_for_panel(15, status, || std::thread::sleep(POLL)) {
                return Err(tr(
                    "未能确认替代屏已稳定接管主屏，未关闭显示器",
                    "The new main display was not stable. No display was disconnected.",
                )
                .into());
            }
            self.disconnect_secondary(&saved, owned, prepare)
        });
        if let Err(reason) = result {
            if !submitted {
                return Err(reason);
            }
            // A failed Quartz commit may still have changed the primary.
            saved.restore_role(api, owned).map_err(|rollback| {
                tr_format!(
                    "{reason}。未能恢复原主屏，{rollback}",
                    "{reason} Could not restore the original main display ({rollback})"
                )
            })?;
            return Err(reason);
        }
        Ok(())
    }
    fn disconnect_secondary(
        &mut self,
        saved: &Saved,
        owned: &HashSet<u32>,
        prepare: impl FnOnce() -> Result<(), String>,
    ) -> Result<(), String> {
        let api = Api::get()?;
        self.prune()?;
        let screens = list()?;
        let d = &saved.target;
        let main = if let Some(next) = &saved.replacement {
            verify_pair(&screens, next, d, owned, |id| {
                api.eligible(id).then(|| Tag::read(id))
            })?;
            next.id
        } else {
            allowed(&screens, d.id, owned, |i| api.eligible(i))?
        };
        let parent = Tag::read(main);
        let main_ok = || {
            if let Some(next) = &saved.replacement {
                next.active_as(api, true)
            } else {
                api.eligible(main) && Tag::read(main) == parent
            }
        };
        if d.resolve(api)? != d.id
            || !d.active_as(api, false)
            || !main_ok()
            || saved.status() != Panel::Ready
        {
            return Err(tr(
                "副屏标识已变化，请重新检测",
                "The secondary display ID has changed. Scan for displays again.",
            )
            .into());
        }
        prepare()?;
        self.saved.push(saved.clone());
        if let Err(e) = self.persist() {
            self.saved.pop();
            return Err(e);
        }
        let mut checked = false;
        let result = api.change(d.id, false, || {
            if !main_ok()
                || d.resolve(api)? != d.id
                || !d.active_as(api, false)
                || saved.status() != Panel::Ready
                || unsafe { CGDisplayIsMain(main) != 1 || CGDisplayIsMain(d.id) != 0 }
            {
                return Err(tr(
                    "屏幕状态已变化，未关闭副屏",
                    "The display state changed. The secondary display was left on.",
                )
                .into());
            }
            checked = true;
            Ok(())
        });
        if !checked {
            self.saved.pop();
            self.persist()?;
            return result;
        }
        // The WindowServer may change the layout even on a commit error.
        // Keep the recovery record until the target is positively back online.
        match check_disconnect(|| (main_ok(), saved.status()), || std::thread::sleep(POLL)) {
            Disconnect::Confirmed => Ok(()),
            Disconnect::LostMain => {
                saved.restore(api)?;
                self.prune()?;
                Err(tr(
                    "主屏连接发生变化，已恢复副屏",
                    "The main display connection changed. The secondary display has been restored.",
                )
                .into())
            }
            Disconnect::Unconfirmed => {
                self.prune()?;
                result?;
                Err(tr("系统未确认副屏已关闭，请重新检测显示器", "macOS did not confirm that the secondary display is off. Scan for displays again.").into())
            }
        }
    }
    pub fn reconnect(&mut self, id: u32, uuid: &str, owned: &HashSet<u32>) -> Result<(), String> {
        let saved = self
            .saved
            .iter()
            .find(|s| s.target.id == id && s.target.uuid == uuid)
            .ok_or(tr(
                "没有对应的副屏恢复记录",
                "No matching secondary display recovery record",
            ))?;
        let result = Self::restore_saved(saved, Api::get()?, owned);
        self.prune()?;
        result
    }
    fn restore_saved(saved: &Saved, api: &Api, owned: &HashSet<u32>) -> Result<(), String> {
        let restore_role = saved
            .replacement
            .as_ref()
            .is_some_and(|m| m.active_as(api, true) && saved.status() == Panel::Absent);
        saved.restore(api)?;
        if restore_role {
            saved.restore_role(api, owned).map_err(|reason| {
                tr_format!(
                    "显示器已重新连接，但未能恢复为主屏，{reason}",
                    "The display reconnected but could not be made the main display ({reason})"
                )
            })
        } else {
            Ok(())
        }
    }
    pub fn restore_all(&mut self, owned: &HashSet<u32>) -> Result<(), String> {
        if self.saved.is_empty() {
            return Ok(());
        }
        let api = Api::get()?;
        let errors = self
            .saved
            .iter()
            .rev()
            .filter_map(|s| Self::restore_saved(s, api, owned).err())
            .collect::<Vec<_>>();
        self.prune()?;
        if !errors.is_empty() {
            return Err(errors.join(tr("，", "\n")));
        }
        Ok(())
    }
    pub fn topology(&mut self, owned: &HashSet<u32>) -> Result<(), String> {
        self.prune()?;
        if self.saved.is_empty() {
            return Ok(());
        }
        let api = Api::get()?;
        // System sleep does not remove a real display. Avoid changing the
        // user's layout or attempting to wake a sleeping Mac in that case.
        let connected = online_ids()?.into_iter().any(|id| {
            !owned.contains(&id)
                && api.physical(id)
                && (drawable(id) || unsafe { CGDisplayIsAsleep(id) == 1 })
        });
        if !connected {
            self.restore_all(owned)?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample(id: u32, main: bool) -> Display {
        Display {
            id,
            uuid: format!("device-{id}"),
            builtin: id == 1,
            main,
            mirror: None,
            name: format!("Device {id}"),
            current: Mode {
                id: 1,
                width: 1920,
                height: 1080,
                pixel_width: 3840,
                pixel_height: 2160,
                hz: 60.0,
            },
            modes: vec![],
            width: 1920,
            height: 1080,
            x: 0,
            y: 0,
        }
    }

    #[test]
    fn only_a_secondary_can_be_switched_off() {
        let mut screens = vec![sample(1, true), sample(2, false)];
        let none = HashSet::new();
        assert!(allowed(&screens, 1, &none, |_| true).is_err());
        assert!(allowed(&screens[..1], 1, &none, |_| true).is_err());
        assert!(allowed(&screens[..1], 2, &none, |_| true).is_err());
        assert_eq!(allowed(&screens, 2, &none, |_| true), Ok(1));
        screens[1].main = true;
        screens[0].main = false;
        assert!(allowed(&screens, 2, &none, |_| true).is_err());
        assert_eq!(allowed(&screens, 1, &none, |_| true), Ok(2));
    }

    #[test]
    fn keep_an_awake_physical_main_display() {
        let mut screens = vec![sample(1, true), sample(2, false)];
        for excluded in [1, 2] {
            assert!(allowed(&screens, 2, &HashSet::from([excluded]), |_| true).is_err());
            assert!(allowed(&screens, 2, &HashSet::new(), |id| id != excluded).is_err());
        }
        screens[1].mirror = Some(1);
        assert!(allowed(&screens, 2, &HashSet::new(), |_| true).is_err());
        screens[1].mirror = None;
        screens.push(sample(3, false));
        screens[2].mirror = Some(2);
        assert!(allowed(&screens, 2, &HashSet::new(), |_| true).is_err());
    }

    #[test]
    fn stale_or_ambiguous_channels_do_not_restore_another_monitor() {
        let tag = Tag {
            vendor: 10,
            model: 20,
            serial: 30,
            builtin: false,
        };
        let old = Monitor {
            id: 2,
            uuid: "uuid2".into(),
            tag,
        };
        assert!(old.locate(&[]).is_err());
        assert_eq!(old.locate(&[(2, tag)]), Ok(2));
        assert_eq!(old.locate(&[(9, tag)]), Ok(9));
        assert!(old.locate(&[(2, Tag { serial: 40, ..tag })]).is_err());
        assert!(old.locate(&[(9, Tag { serial: 0, ..tag })]).is_err());
        assert!(old.locate(&[(2, tag), (3, tag)]).is_err());
        assert!(old
            .locate(&[(
                2,
                Tag {
                    builtin: true,
                    ..tag
                }
            )])
            .is_err());
        let missing = Tag {
            vendor: 0,
            model: 0,
            serial: 0,
            builtin: false,
        };
        let known = |_| Some(old.uuid.clone());
        assert_eq!(old.locate_by_uuid(&[(2, missing)], |_| None), None);
        assert_eq!(old.locate_by_uuid(&[(9, missing)], known), Some(9));
        assert_eq!(
            old.locate_by_uuid(&[(2, missing), (9, missing)], known),
            None
        );
        assert_eq!(
            old.locate_by_uuid(
                &[(
                    2,
                    Tag {
                        serial: 40,
                        ..missing
                    }
                )],
                known
            ),
            None
        );
        assert_eq!(
            old.locate_by_uuid(&[(2, missing)], |_| Some("other".into())),
            None
        );
    }

    fn monitor(id: u32) -> Monitor {
        Monitor {
            id,
            uuid: format!("device-{id}"),
            tag: Tag {
                vendor: 10,
                model: id,
                serial: id,
                builtin: id == 1,
            },
        }
    }

    #[test]
    fn handoff_requires_two_unique_independent_physical_displays_in_the_expected_roles() {
        let mut screens = vec![sample(2, true), sample(1, false), sample(3, false)];
        let none = HashSet::new();
        let probe = |id| Some(monitor(id).tag);
        let main = monitor(2);
        let other = monitor(1);
        let initial = |v: &[Display]| verify_pair(v, &main, &other, &none, probe).is_ok();
        let swapped = |v: &[Display]| verify_pair(v, &other, &main, &none, probe).is_ok();
        assert!(initial(&screens));
        assert!(!swapped(&screens));
        assert!(!initial(&screens[..1]));
        assert!(verify_pair(&screens, &main, &main, &none, probe).is_err());
        for i in 0..2 {
            let id = screens[i].id;
            assert!(verify_pair(&screens, &main, &other, &HashSet::from([id]), probe).is_err());
            assert!(verify_pair(&screens, &main, &other, &none, |n| if n == id {
                None
            } else {
                probe(n)
            })
            .is_err());
            assert!(
                verify_pair(&screens, &main, &other, &none, |n| probe(if n == id {
                    42
                } else {
                    n
                }))
                .is_err()
            );
            screens[2].mirror = Some(id);
            assert!(!initial(&screens));
            screens[2].mirror = None;
            screens[2].uuid = screens[i].uuid.clone();
            assert!(!initial(&screens));
            screens[2].uuid = monitor(3).uuid;
            screens[i].uuid = "another".into();
            assert!(!initial(&screens));
            screens[i].uuid = monitor(id).uuid;
        }
        screens[1].main = true;
        assert!(!initial(&screens));
        screens[0].main = false;
        assert!(!initial(&screens));
        assert!(swapped(&screens));
        screens[1].main = false;
        screens[2].main = true;
        assert!(!swapped(&screens));
    }

    #[test]
    fn only_explicit_handoffs_record_a_replacement_and_rows_stay_compatible() {
        let old = json!({"id":2,"uuid":"device-2","tag":monitor(2).tag,"name":"panel"});
        let mut saved: Saved = serde_json::from_value(old.clone()).unwrap();
        assert!(saved.replacement.is_none());
        assert_eq!(json!(saved), old);
        saved.replacement = Some(monitor(1));
        let recovered: Saved = serde_json::from_value(json!(saved)).unwrap();
        assert_eq!(recovered.replacement.as_ref().unwrap().uuid, "device-1");
        assert_eq!(
            recovered.row(),
            json!({"id":2,"uuid":"device-2","name":"panel","builtin":false})
        );
    }

    #[test]
    fn reconnect_needs_an_explicit_matching_recovery_record() {
        let mut p = Power::default();
        let none = HashSet::new();
        assert!(p.reconnect(1, "untracked", &none).is_err());
        p.saved.push(Saved {
            target: monitor(1),
            name: "panel".into(),
            replacement: None,
        });
        assert!(p.reconnect(1, "different", &none).is_err());
        assert!(p.reconnect(9, "device-1", &none).is_err());
        assert_eq!(p.saved.len(), 1);
    }

    #[test]
    fn reconfiguration_is_debounced_but_main_loss_recovers() {
        use Panel::*;
        let mut events = [
            (true, Ready),
            (false, Absent),
            (false, Absent),
            (true, Unknown),
        ]
        .into_iter();
        assert_eq!(
            check_disconnect(|| events.next().unwrap_or((true, Absent)), || {}),
            Disconnect::Confirmed
        );
        assert_eq!(
            check_disconnect(|| (false, Absent), || {}),
            Disconnect::LostMain
        );
    }

    #[test]
    fn a_short_dropout_or_an_unreadable_list_is_not_success() {
        use Panel::*;
        let mut events = [(true, Absent); 4].into_iter();
        assert_eq!(
            check_disconnect(|| events.next().unwrap_or((true, Ready)), || {}),
            Disconnect::Unconfirmed
        );
        for state in [Unknown, Starting, Ready] {
            assert_eq!(
                check_disconnect(|| (true, state), || {}),
                Disconnect::Unconfirmed
            );
        }
    }

    #[test]
    fn recovery_requires_a_stable_active_desktop() {
        use Panel::*;
        let mut events = [
            Starting, Ready, Ready, Absent, Unknown, Starting, Ready, Ready, Ready,
        ]
        .into_iter();
        assert!(!wait_for_panel(6, || events.next().unwrap(), || {}));
        assert!(wait_for_panel(3, || events.next().unwrap(), || {}));
        assert!(!wait_for_panel(30, || Starting, || {}));
    }

    #[test]
    #[ignore = "Stages enable/disable in cancelled Quartz transactions. Never commits a change."]
    fn live_stage_and_cancel() {
        let api = Api::get().unwrap();
        let screens = list().unwrap();
        let owned = HashSet::new();
        let mut tested = 0;
        for d in &screens {
            if allowed(&screens, d.id, &owned, |i| api.eligible(i)).is_err() {
                continue;
            }
            let target = Saved::capture(d);
            assert_eq!(target.target.resolve(api), Ok(d.id));
            assert_eq!(target.status(), Panel::Ready);
            for on in [false, true] {
                let mut config = null_mut();
                unsafe {
                    assert_eq!(CGBeginDisplayConfiguration(&mut config), 0);
                    assert!(!config.is_null());
                    let staged = (api.enable)(config, d.id, on);
                    let cancelled = CGCancelDisplayConfiguration(config);
                    eprintln!(
                        "secondary={}, enabled={on}, stage={staged}, cancel={cancelled}",
                        d.id
                    );
                    assert_eq!(cancelled, 0);
                    assert_eq!(staged, 0);
                }
                assert_eq!(target.status(), Panel::Ready);
            }
            tested += 1;
        }
        eprintln!("{tested} secondary displays checked without committing");
    }

    #[test]
    #[ignore = "Read-only probe of private display symbols and login identity on an Apple silicon Mac"]
    fn live_api_and_session_read_only() {
        let api = Api::get().unwrap();
        let slots = api.slots().unwrap();
        let screens = list().unwrap();
        let main = screens.iter().find(|x| x.main).unwrap();
        assert!(slots.contains(&main.id));
        assert_eq!(session().unwrap(), session().unwrap());
        let p = Power {
            session: session().unwrap(),
            saved: vec![],
        };
        assert!(p
            .reason(&screens, main.id, &HashSet::new())
            .unwrap()
            .contains("主屏"));
        assert_eq!(p.rows(), json!([]));
        for id in &slots {
            let t = Tag::read(*id);
            if t.vendor != 0 && t.model != 0 {
                eprintln!(
                    "physical={}, builtin={}, active={}",
                    api.physical(*id),
                    t.builtin,
                    api.eligible(*id)
                );
            }
        }
    }
}
