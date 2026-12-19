use crate::color::Colors;
use crate::controls::{self, Library, Tone};
use crate::display::{self, Display, Mode};
use crate::i18n::{tr, tr_format};
use serde::de::DeserializeOwned;
use serde_json::{json, Value};
use std::collections::{HashMap, HashSet};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

extern "C" {
    fn ld_create_virtual(w: u32, h: u32, retina: bool, serial: u32) -> u32;
    fn ld_remove_virtual(id: u32);
}

const PREVIEW: Duration = Duration::from_secs(15);
struct Preview {
    id: u32,
    uuid: String,
    old: u32,
    new: u32,
    deadline: Instant,
}
impl Preview {
    fn resolve(
        &self,
        keep: bool,
        list: impl Fn() -> Result<Vec<Display>, String>,
        mut set: impl FnMut(u32, u32) -> Result<(), String>,
    ) -> Result<(), String> {
        let same_target = || {
            let screens = list()?;
            Ok::<bool, String>(lookup(&screens, self.id, &self.uuid)?.current.id == self.new)
        };
        // Never overwrite changes from System Settings, a newly attached screen,
        // or a second display utility during the confirmation interval.
        if !same_target()? {
            return Err(tr(
                "当前模式已改变，已保留其他程序的设置",
                "The mode changed in another app. Its settings have been preserved.",
            )
            .into());
        }
        if !keep {
            return set(self.id, self.old);
        }
        if let Err(reason) = set(self.id, self.new) {
            if same_target()? {
                set(self.id, self.old).map_err(|restore| {
                    tr_format!(
                        "{reason}。还原失败，{restore}",
                        "{reason} — could not restore the previous mode ({restore})"
                    )
                })?;
            }
            return Err(reason);
        }
        Ok(())
    }
}

pub fn mode(m: &Mode) -> Value {
    json!({"id":m.id,"w":m.width,"h":m.height,"pw":m.pixel_width,"ph":m.pixel_height,
           "hz":(m.hz*1000.).round()/1000., "hidpi":m.pixel_width>m.width && m.pixel_height>m.height,
           "key":format!("{}x{}-{}x{}-{:.3}",m.width,m.height,m.pixel_width,m.pixel_height,m.hz)})
}
pub fn device(d: &Display, full: bool) -> Value {
    let mut out = json!({"id":d.id,"uuid":d.uuid,"name":d.name,"builtin":d.builtin,"main":d.main,
        "x":d.x,"y":d.y,"w":d.width,"h":d.height,"mirror":d.mirror,"current":mode(&d.current)});
    if full {
        out["modes"] = Value::Array(d.modes.iter().map(mode).collect())
    }
    out
}
fn lookup<'a>(screens: &'a [Display], id: u32, uuid: &str) -> Result<&'a Display, String> {
    screens.iter().find(|d| d.id == id && d.uuid == uuid).ok_or(
        tr(
            "显示器已变更，请刷新列表后重试",
            "The display has changed. Refresh the list and try again.",
        )
        .into(),
    )
}
fn param<T: DeserializeOwned>(v: &Value, key: &str) -> Result<T, String> {
    serde_json::from_value(
        v.get(key)
            .cloned()
            .ok_or_else(|| tr_format!("缺少参数 {key}", "Missing parameter {key}"))?,
    )
    .map_err(|_| tr_format!("参数 {key} 无效", "Invalid value for {key}"))
}

// A drag uses the coordinate space shown when the gesture began. Do not
// silently reinterpret it after a hotplug, rotation or change of primary.
fn verify_drag(v: &Value, screens: &[Display]) -> Result<(), String> {
    let stale = tr(
        "显示器连接或排列已变化，请刷新后重新拖动",
        "The display connections or layout have changed. Refresh and drag again.",
    );
    let rows = v.get("screens").and_then(Value::as_array).ok_or(stale)?;
    if rows.len() != screens.len() || rows.is_empty() {
        return Err(stale.into());
    }
    let mut seen = HashSet::new();
    for row in rows {
        let id = param(row, "id")?;
        let screen = lookup(screens, id, row["uuid"].as_str().ok_or(stale)?)?;
        if !seen.insert(id)
            || param::<i32>(row, "x")? != screen.x
            || param::<i32>(row, "y")? != screen.y
            || param::<u32>(row, "w")? != screen.width
            || param::<u32>(row, "h")? != screen.height
            || param::<bool>(row, "main")? != screen.main
            || param::<Option<u32>>(row, "mirror")? != screen.mirror
        {
            return Err(stale.into());
        }
    }
    Ok(())
}

fn mirror_source(
    v: &Value,
    screens: &[Display],
    virtual_target: bool,
) -> Result<Option<u32>, String> {
    match (
        param::<Option<u32>>(v, "source")?,
        param::<Option<String>>(v, "sourceUuid")?,
    ) {
        (None, None) => Ok(None),
        (Some(_), Some(_)) if virtual_target => {
            Err(tr("虚拟屏只能作为镜像源，请选择实体屏显示副本", "A virtual display can only be the source. Choose a physical display for the mirrored image.").into())
        }
        (Some(id), Some(uuid)) => Ok(Some(lookup(screens, id, &uuid)?.id)),
        _ => Err(tr("镜像源标识不完整，请重新选择", "The mirroring source ID is incomplete. Select the source again.").into()),
    }
}

fn virtual_size(w: u32, h: u32, dpi: bool) -> Result<(), String> {
    let scale = if dpi { 2 } else { 1 };
    if !(480..=6016).contains(&w)
        || !(320..=6016).contains(&h)
        || w * scale > 7680
        || h * scale > 7680
        || w * h * scale * scale > 33_177_600
    {
        return Err(tr("请使用 480 × 320 至 6016 × 6016 范围内的尺寸，渲染像素总数不得超过 8K，单边最多 7680 像素", "Choose a size from 480 × 320 to 6016 × 6016. The rendered image must fit within the 8K pixel count and 7680 pixels per side.").into());
    }
    Ok(())
}

#[derive(Default)]
struct Engine {
    power: display::power::Power,
    colors: Colors,
    tones: HashMap<String, Tone>,
    owned: HashSet<u32>,
    trial: Option<Preview>,
    notice: Option<String>,
    sequence: u32,
    selected: Option<(u32, String)>,
    sync: bool,
}

impl Engine {
    fn finish(&mut self, keep: bool) -> Result<(), String> {
        if let Some(p) = self.trial.take() {
            p.resolve(keep, display::list, display::set_mode)?;
        }
        Ok(())
    }
    fn timeout(&mut self) {
        if self
            .trial
            .as_ref()
            .is_some_and(|p| p.deadline <= Instant::now())
        {
            self.notice = Some(match self.finish(false) {
                Ok(()) => tr(
                    "试用结束，已请求恢复原模式",
                    "Preview ended. LumaDesk asked macOS to restore the previous mode.",
                )
                .into(),
                Err(e) => tr_format!(
                    "无法自动还原，请检查系统显示设置。{e}",
                    "Automatic restore failed. Check System Settings → Displays. {e}"
                ),
            });
        }
    }
    fn status(&mut self) -> Value {
        let remaining = self.trial.as_ref().map(|p| {
            p.deadline
                .saturating_duration_since(Instant::now())
                .as_millis()
        });
        json!({"remaining":remaining,"notice":self.notice.take()})
    }
    fn describe(&mut self) -> Result<Value, String> {
        let screens = display::list()?;
        let mut rows = vec![];
        for d in &screens {
            let mut row = device(d, true);
            row["offReason"] = json!(self.power.reason(&screens, d.id, &self.owned));
            row["tone"] = json!(self.tones.get(&d.uuid).copied().unwrap_or_default());
            row["virtual"] = json!(self.owned.contains(&d.id));
            rows.push(row);
        }
        let (lib, warning) = match Library::load() {
            Ok(lib) => (lib, None),
            Err(e) => (Library::default(), Some(e)),
        };
        Ok(
            json!({"displays":rows,"suspended":self.power.rows(),"sync":self.sync,"library":lib,"warning":warning,"trial":self.status()}),
        )
    }
    fn operate(&mut self, v: &Value) -> Result<Value, String> {
        let op = v["op"]
            .as_str()
            .ok_or(tr("缺少操作", "Missing operation"))?;
        self.timeout();
        match op {
            "previewStartup" => {
                self.power.preview()?;
                return Ok(Value::Null);
            }
            "startup" | "topology" => {
                let result = if op == "startup" {
                    self.power.startup()
                } else {
                    self.power.topology(&self.owned)
                };
                if let Err(e) = result {
                    self.notice = Some(e);
                }
                return Ok(Value::Null);
            }
            "list" => return self.describe(),
            "status" => return Ok(self.status()),
            "confirm" | "revert" => {
                self.finish(op == "confirm")?;
                return Ok(self.status());
            }
            "sync" => {
                self.sync = param(v, "value")?;
                return Ok(json!(self.sync));
            }
            "quit" => {
                let revert = self.finish(false);
                self.colors.reset_all();
                let restore = self.power.restore_all(&self.owned);
                for id in self.owned.drain() {
                    unsafe { ld_remove_virtual(id) };
                }
                restore?;
                revert?;
                return Ok(Value::Null);
            }
            _ => {}
        }
        if self.trial.is_some() && !matches!(op, "inspect" | "select") {
            return Err(tr(
                "请先确认或还原正在试用的显示模式",
                "Keep or revert the display mode preview first",
            )
            .into());
        }
        if op == "reconnect" {
            self.power.reconnect(
                param(v, "id")?,
                v["uuid"]
                    .as_str()
                    .ok_or(tr("缺少副屏标识", "Missing secondary display ID"))?,
                &self.owned,
            )?;
            return Ok(Value::Null);
        }
        if op == "virtual" {
            let w = param(v, "w")?;
            let h = param(v, "h")?;
            let dpi = param(v, "retina")?;
            virtual_size(w, h, dpi)?;
            if self.owned.len() >= 8 {
                return Err(tr(
                    "最多同时创建 8 台虚拟屏",
                    "You can create up to eight virtual displays at a time",
                )
                .into());
            }
            self.sequence += 1;
            let serial = std::process::id()
                .wrapping_mul(1024)
                .wrapping_add(self.sequence);
            let id = unsafe { ld_create_virtual(w, h, dpi, serial) };
            if id == 0 {
                return Err(tr(
                    "系统未能创建虚拟显示器，请尝试更低分辨率",
                    "macOS could not create the virtual display. Try a lower resolution.",
                )
                .into());
            }
            self.owned.insert(id);
            return Ok(json!(id));
        }
        let screens = display::list()?;
        let d = if op == "step" {
            let (id, uuid) = self
                .selected
                .as_ref()
                .ok_or(tr("请先选择一台显示器", "Select a display first"))?;
            lookup(&screens, *id, uuid)?
        } else {
            lookup(
                &screens,
                param(v, "id")?,
                v["uuid"]
                    .as_str()
                    .ok_or(tr("缺少显示器标识", "Missing display ID"))?,
            )?
        };
        let id = d.id;
        let virt = self.owned.contains(&id);
        match op {
            "select" => self.selected = Some((id, d.uuid.clone())),
            "disconnect" => {
                if let Some(reason) = self.power.reason(&screens, id, &self.owned) {
                    return Err(reason);
                }
                self.colors.reset(id)?;
                self.tones.remove(&d.uuid);
                self.power.disconnect(d, &self.owned)?;
            }
            // Sent only after the user confirms this particular pair.
            "disconnectMain" => {
                let replacement = lookup(
                    &screens,
                    param(v, "replacementId")?,
                    v["replacementUuid"]
                        .as_str()
                        .ok_or(tr("缺少替代屏标识", "Missing replacement display ID"))?,
                )?;
                self.power
                    .disconnect_main(d, replacement, &self.owned, || {
                        self.colors.reset(id)?;
                        self.tones.remove(&d.uuid);
                        Ok(())
                    })?;
                return Ok(json!({"name":d.name, "builtin":d.builtin}));
            }
            "inspect" if virt => return Ok(json!({"errors":{}})),
            "inspect" => return Ok(controls::inspect(d)),
            "edid" if !d.builtin && !virt => return Ok(json!(crate::ddc::edid(id)?)),
            "hardware" | "step" => {
                if virt {
                    return Err(tr(
                        "虚拟显示器没有硬件控制",
                        "Virtual displays have no hardware controls",
                    )
                    .into());
                }
                let key = v["key"]
                    .as_str()
                    .ok_or(tr("未指定控制项", "No control selected"))?;
                let val = if op == "step" {
                    let delta: i16 = param(v, "delta")?;
                    if ![-5, 5].contains(&delta) {
                        return Err(tr("无效步长", "Invalid adjustment step").into());
                    }
                    controls::step(d, key, delta)?
                } else {
                    let val = param(v, "value")?;
                    controls::set(d, key, val)?;
                    val
                };
                let mut errors = vec![];
                if key == "brightness" && self.sync {
                    for other in screens
                        .iter()
                        .filter(|x| x.id != id && !self.owned.contains(&x.id))
                    {
                        if let Err(e) = controls::set(other, "brightness", val) {
                            errors.push(tr_format!("{}：{e}", "{} — {e}", other.name));
                        }
                    }
                }
                return Ok(json!({"value":val,"errors":errors,"id":id,"name":d.name}));
            }
            "profiles" => {
                let p = crate::profiles::list(id)?;
                return Ok(json!({"current":p.current,"choices":p.choices}));
            }
            "profile" => {
                let name: Option<String> = param(v, "name")?;
                if name
                    .as_ref()
                    .is_some_and(|label| label.is_empty() || label.len() > 4096)
                {
                    return Err(
                        tr("请选择有效的颜色描述文件", "Select a valid color profile").into(),
                    );
                }
                // Temporary curves belong to the old ICC calibration.
                self.colors.reset(id)?;
                self.tones.remove(&d.uuid);
                crate::profiles::apply(id, name.as_deref())?;
            }
            "tone" => {
                let tone: Tone = param(v, "tone")?;
                tone.apply(&mut self.colors, id)?;
                self.tones.insert(d.uuid.clone(), tone);
            }
            "mode" => {
                let new = param(v, "mode")?;
                let old = d.current.id;
                if new == old {
                    return Ok(self.status());
                }
                if !d.modes.iter().any(|m| m.id == new) {
                    return Err(
                        tr("显示模式已失效", "This display mode is no longer available").into(),
                    );
                }
                display::preview_mode(id, new)?;
                self.trial = Some(Preview {
                    id,
                    uuid: d.uuid.clone(),
                    old,
                    new,
                    deadline: Instant::now() + PREVIEW,
                });
                std::thread::spawn(|| {
                    std::thread::sleep(PREVIEW);
                    lock().timeout();
                });
                return Ok(self.status());
            }
            "main" => display::set_main(d)?,
            "move" => display::move_to(&screens, id, param(v, "x")?, param(v, "y")?)?,
            "arrange" => {
                verify_drag(v, &screens)?;
                display::arrange(&screens, id, param(v, "x")?, param(v, "y")?)?;
            }
            "mirror" => display::mirror(&screens, id, mirror_source(v, &screens, virt)?)?,
            "remove" if virt => {
                self.colors.reset(id)?;
                self.tones.remove(&d.uuid);
                unsafe { ld_remove_virtual(id) };
                self.owned.remove(&id);
            }
            "preset" | "delete" | "favorite" => {
                let mut lib = Library::load()?;
                if op == "favorite" {
                    let mid: u32 = param(v, "mode")?;
                    let m = d
                        .modes
                        .iter()
                        .find(|m| m.id == mid)
                        .ok_or(tr("无效模式", "Invalid display mode"))?;
                    let key = param::<String>(&mode(m), "key")?;
                    let f = lib.favorites.entry(d.uuid.clone()).or_default();
                    if f.contains(&key) {
                        f.retain(|k| k != &key)
                    } else {
                        f.push(key)
                    }
                } else {
                    let name = v["name"].as_str().unwrap_or("").trim();
                    if name.is_empty()
                        || name.chars().count() > 24
                        || name.chars().any(char::is_control)
                    {
                        return Err(tr(
                            "请输入 1–24 个字符的名称",
                            "Enter a name with 1 to 24 characters",
                        )
                        .into());
                    }
                    if op == "delete" {
                        lib.presets.remove(name);
                    } else {
                        let tone: Tone = param(v, "tone")?;
                        tone.validate()?;
                        lib.presets.insert(name.into(), tone);
                    }
                }
                lib.save()?;
                return Ok(json!(lib));
            }
            _ => return Err(tr("不支持的操作", "Unsupported operation").into()),
        }
        Ok(Value::Null)
    }
}

static APP: OnceLock<Mutex<Engine>> = OnceLock::new();
fn lock() -> std::sync::MutexGuard<'static, Engine> {
    APP.get_or_init(|| Mutex::new(Engine::default()))
        .lock()
        .unwrap_or_else(|e| e.into_inner())
}
pub fn request(v: &Value) -> Result<Value, String> {
    lock().operate(v)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn virtual_limits() {
        assert!(virtual_size(3840, 2160, true).is_ok());
        assert!(virtual_size(3841, 2160, true).is_err());
        assert!(virtual_size(u32::MAX, 1, true).is_err());
    }
    #[test]
    fn command_validation() {
        assert!(param::<u16>(&json!({"value":-1}), "value").is_err());
        assert!(param::<u16>(&json!({"value":1.1}), "value").is_err());
        assert!(param::<u16>(&json!({}), "value").is_err());
        assert!(Engine::default().operate(&json!({})).is_err());
        assert!(lookup(&[], 1, "abc").is_err());
    }
    fn trial_device() -> (Preview, Display) {
        let trial = Preview {
            id: 4,
            uuid: "device".into(),
            old: 0,
            new: 21,
            deadline: Instant::now(),
        };
        let current = Mode {
            id: 21,
            width: 1920,
            height: 1080,
            pixel_width: 3840,
            pixel_height: 2160,
            hz: 60.0,
        };
        let d = Display {
            id: 4,
            uuid: trial.uuid.clone(),
            name: "test".into(),
            current,
            modes: vec![],
            builtin: false,
            main: true,
            mirror: None,
            x: 0,
            y: 0,
            width: 1920,
            height: 1080,
        };
        (trial, d)
    }
    #[test]
    fn drag_rejects_missing_repeated_or_stale_screen_snapshots() {
        let (_, primary) = trial_device();
        let second = Display {
            id: 8,
            uuid: "second".into(),
            x: -1920,
            main: false,
            ..primary.clone()
        };
        let follower = Display {
            id: 9,
            uuid: "follower".into(),
            main: false,
            mirror: Some(4),
            ..primary.clone()
        };
        let views = [primary, second, follower];
        let rows = views
            .iter()
            .rev()
            .map(|d| device(d, false))
            .collect::<Vec<_>>();
        let request = json!({"screens":rows});
        assert!(verify_drag(&request, &views).is_ok());
        assert!(verify_drag(&json!({}), &views).is_err());
        assert!(verify_drag(&json!({"screens":&rows[..2]}), &views).is_err());
        assert!(verify_drag(&json!({"screens":[rows[1],rows[1],rows[2]]}), &views).is_err());
        for (key, value) in [
            ("uuid", json!("stale")),
            ("id", json!(99)),
            ("main", json!(true)),
            ("x", json!(-1)),
            ("y", json!(1)),
            ("w", json!(400)),
            ("h", json!(400)),
            ("mirror", Value::Null),
        ] {
            let mut stale = request.clone();
            stale["screens"][0][key] = value;
            assert!(verify_drag(&stale, &views).is_err());
        }
    }

    #[test]
    fn mirror_source_requires_matching_id_and_uuid_and_allows_explicit_detach() {
        let views = [trial_device().1];
        let request = json!({"source":4, "sourceUuid":"device"});
        assert_eq!(mirror_source(&request, &views, false).unwrap(), Some(4));
        assert!(mirror_source(&request, &views, true).is_err());
        let detach = json!({"source":null,"sourceUuid":null});
        assert_eq!(mirror_source(&detach, &views, false).unwrap(), None);
        for invalid in [
            json!({"source":4}),
            json!({"source":4, "sourceUuid":null}),
            json!({"source":null, "sourceUuid":"device"}),
            json!({"source":4, "sourceUuid":"unplugged"}),
            json!({"source":2, "sourceUuid":"device"}),
        ] {
            assert!(mirror_source(&invalid, &views, false).is_err());
        }
    }
    #[test]
    fn confirmation_commits_and_timeout_rolls_back() {
        let (trial, d) = trial_device();
        for keep in [true, false] {
            let mut called = Vec::new();
            trial
                .resolve(
                    keep,
                    || Ok(vec![d.clone()]),
                    |id, mode| {
                        called.push((id, mode));
                        Ok(())
                    },
                )
                .unwrap();
            assert_eq!(called, [(4, if keep { 21 } else { 0 })]);
        }
    }
    #[test]
    fn failure_to_commit_falls_back_to_old_mode() {
        let (trial, d) = trial_device();
        let mut called = vec![];
        let result = trial.resolve(
            true,
            || Ok(vec![d.clone()]),
            |_, mode| {
                called.push(mode);
                if mode == 21 {
                    Err("failed".into())
                } else {
                    Ok(())
                }
            },
        );
        assert!(result.is_err());
        assert_eq!(called, [21, 0]);
    }
    #[test]
    fn unrelated_screens_and_changed_modes_are_never_overwritten() {
        let (trial, d) = trial_device();
        let mut different = d.clone();
        different.uuid = "replacement".into();
        let mut changed = d;
        changed.current.id = 33;
        for list in [vec![], vec![different], vec![changed]] {
            for keep in [true, false] {
                assert!(trial
                    .resolve(keep, || Ok(list.clone()), |_, _| panic!("must not write"))
                    .is_err());
            }
        }
    }
    #[test]
    fn favorites_distinguish_backing_size_and_rate() {
        let (_, d) = trial_device();
        let mut scaled = d.current.clone();
        scaled.pixel_width = 1920;
        scaled.pixel_height = 1080;
        let mut rate = d.current.clone();
        rate.hz = 59.94;
        assert_ne!(mode(&d.current)["key"], mode(&scaled)["key"]);
        assert_ne!(mode(&d.current)["key"], mode(&rate)["key"]);
        assert_eq!(mode(&scaled)["hidpi"], false);
    }
}
