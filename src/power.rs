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
struct Saved {
    id: u32,
    uuid: String,
    name: String,
    tag: Tag,
}

impl Saved {
    fn row(&self) -> Value {
        json!({"id":self.id,"uuid":self.uuid,"name":self.name,"builtin":self.tag.builtin})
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
    fn resolve(&self, api: &Api) -> Result<u32, String> {
        let slots = api
            .slots()?
            .into_iter()
            .map(|id| (id, Tag::read(id)))
            .collect::<Vec<_>>();
        let id = self.locate(&slots)?;
        if unsafe { CGDisplayIsOnline(id) == 1 } && identity(id, self.tag.builtin).0 != self.uuid {
            return Err(tr(
                "原副屏的设备标识已改变，请重新检测",
                "The secondary display's hardware ID has changed. Scan for displays again.",
            )
            .into());
        }
        Ok(id)
    }
    fn status(&self) -> Panel {
        let Ok(ids) = online_ids() else { return Panel::Unknown };
        for id in ids {
            let builtin = unsafe { CGDisplayIsBuiltin(id) == 1 };
            if builtin == self.tag.builtin && identity(id, builtin).0 == self.uuid {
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
            let result = self.resolve(api).and_then(|id| {
                // Online during a mode negotiation is not yet a usable desktop.
                if unsafe { CGDisplayIsOnline(id) == 1 } {
                    return Ok(());
                }
                api.change(id, true, || {
                    if self.resolve(api)? != id {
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
    if !usable(d.id) || d.uuid.starts_with("cg-") {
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
        let api = Api::get()?;
        self.prune()?;
        let screens = list()?;
        let main = allowed(&screens, d.id, owned, |i| api.eligible(i))?;
        let parent = Tag::read(main);
        let saved = Saved {
            id: d.id,
            uuid: d.uuid.clone(),
            name: d.name.clone(),
            tag: Tag::read(d.id),
        };
        if saved.resolve(api)? != d.id || saved.status() != Panel::Ready {
            return Err(tr(
                "副屏标识已变化，请重新检测",
                "The secondary display ID has changed. Scan for displays again.",
            )
            .into());
        }
        self.saved.push(saved.clone());
        if let Err(e) = self.persist() {
            self.saved.pop();
            return Err(e);
        }
        let mut checked = false;
        let result = api.change(d.id, false, || {
            if !api.eligible(main)
                || unsafe { CGDisplayIsMain(main) != 1 || CGDisplayIsMain(d.id) != 0 }
                || Tag::read(main) != parent
                || !api.eligible(d.id)
                || saved.resolve(api)? != d.id
                || Tag::read(d.id) != saved.tag
                || saved.status() != Panel::Ready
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
        match check_disconnect(
            || {
                (
                    api.eligible(main) && Tag::read(main) == parent,
                    saved.status(),
                )
            },
            || std::thread::sleep(POLL),
        ) {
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
    pub fn reconnect(&mut self, id: u32, uuid: &str) -> Result<(), String> {
        let saved = self
            .saved
            .iter()
            .find(|s| s.id == id && s.uuid == uuid)
            .ok_or(tr(
                "没有对应的副屏恢复记录",
                "No matching secondary display recovery record",
            ))?;
        saved.restore(Api::get()?)?;
        self.prune()
    }
    pub fn restore_all(&mut self) -> Result<(), String> {
        if self.saved.is_empty() {
            return Ok(());
        }
        let api = Api::get()?;
        let errors = self
            .saved
            .iter()
            .filter_map(|s| s.restore(api).err())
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
            self.restore_all()?;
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
        let old = Saved {
            id: 2,
            uuid: "uuid2".into(),
            name: "Panel".into(),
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
        assert!(old.row().get("tag").is_none());
    }

    #[test]
    fn reconnect_needs_an_explicit_matching_recovery_record() {
        let mut p = Power::default();
        assert!(p.reconnect(1, "untracked").is_err());
        p.saved.push(Saved {
            id: 1,
            uuid: "stored".into(),
            name: "panel".into(),
            tag: Tag {
                vendor: 1,
                model: 2,
                serial: 3,
                builtin: false,
            },
        });
        assert!(p.reconnect(1, "different").is_err());
        assert!(p.reconnect(9, "stored").is_err());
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
            let target = Saved {
                id: d.id,
                uuid: d.uuid.clone(),
                name: d.name.clone(),
                tag: Tag::read(d.id),
            };
            assert_eq!(target.resolve(api), Ok(d.id));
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
