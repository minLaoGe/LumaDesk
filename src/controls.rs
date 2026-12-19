use crate::i18n::{tr, tr_format};
use crate::{color, ddc, display::Display};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::BTreeMap;

pub const INPUTS: [u16; 7] = [1, 3, 15, 16, 17, 18, 27];

#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Tone {
    pub dim: u16,
    pub kelvin: u32,
    pub rgb: [u16; 3],
}

impl Default for Tone {
    fn default() -> Self {
        Self {
            dim: 100,
            kelvin: 6500,
            rgb: [100; 3],
        }
    }
}

impl Tone {
    pub fn validate(&self) -> Result<(), String> {
        if !(10..=100).contains(&self.dim)
            || !(2000..=10000).contains(&self.kelvin)
            || self.rgb.iter().any(|n| !(20..=100).contains(n))
        {
            return Err(tr(
                "调光、色温或 RGB 增益超出范围",
                "Software brightness, color temperature or RGB gain is out of range",
            )
            .into());
        }
        Ok(())
    }
    pub fn apply(&self, colors: &mut color::Colors, id: u32) -> Result<(), String> {
        self.validate()?;
        colors.apply(
            id,
            self.dim as f32 / 100.,
            self.kelvin,
            self.rgb.map(|n| n as f32 / 100.),
        )
    }
}

#[derive(Clone, Debug, Deserialize, Serialize, Default)]
pub struct Library {
    pub presets: BTreeMap<String, Tone>,
    pub favorites: BTreeMap<String, Vec<String>>,
}

impl Library {
    fn path() -> Result<std::path::PathBuf, String> {
        let home = std::env::var_os("HOME")
            .ok_or(tr("没有用户目录", "Could not locate the home directory"))?;
        Ok(
            std::path::PathBuf::from(home)
                .join("Library/Application Support/LumaDesk/library.json"),
        )
    }
    pub fn load() -> Result<Self, String> {
        let data = match std::fs::read(Self::path()?) {
            Ok(d) => d,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Self::default()),
            Err(e) => return Err(e.to_string()),
        };
        let lib: Self = serde_json::from_slice(&data).map_err(|e| {
            tr_format!(
                "预设文件读取失败：{e}",
                "Could not read the presets file ({e})"
            )
        })?;
        for t in lib.presets.values() {
            t.validate()?;
        }
        Ok(lib)
    }
    pub fn save(&self) -> Result<(), String> {
        let path = Self::path()?;
        let tmp = path.with_extension(format!("{}.tmp", std::process::id()));
        let data = serde_json::to_vec_pretty(self).map_err(|e| e.to_string())?;
        std::fs::create_dir_all(path.parent().unwrap())
            .and_then(|_| std::fs::write(&tmp, data))
            .and_then(|_| std::fs::rename(tmp, path))
            .map_err(|e| tr_format!("无法保存设置：{e}", "Could not save settings ({e})"))
    }
}

pub fn code(key: &str) -> Result<u8, String> {
    match key {
        "brightness" => Ok(0x10),
        "contrast" => Ok(0x12),
        "volume" => Ok(0x62),
        "mute" => Ok(0x8d),
        "input" => Ok(0x60),
        _ => Err(tr("未知硬件控制项", "Unknown hardware control").into()),
    }
}
fn percent(current: u16, max: u16) -> Result<u16, String> {
    if max == 0 || current > max {
        return Err(tr(
            "硬件返回了无效范围",
            "The display reported an invalid range",
        )
        .into());
    }
    Ok(((current as u32 * 100 + max as u32 / 2) / max as u32) as u16)
}
fn get(d: &Display, key: &str) -> Result<u16, String> {
    if d.builtin {
        if key != "brightness" {
            return Err(tr(
                "内建显示器仅支持硬件亮度",
                "Brightness is the only hardware control available for the built-in display",
            )
            .into());
        }
        return color::builtin_brightness(d.id).map(|v| (v * 100.).round() as u16);
    }
    let (value, max) = ddc::read(d.id, code(key)?)?;
    match key {
        "mute" if value == 1 || value == 2 => Ok(value),
        "mute" => Err(tr(
            "无法判断静音状态",
            "Could not determine whether the display is muted",
        )
        .into()),
        "input" => Ok(value),
        _ => percent(value, max),
    }
}
pub fn inspect(d: &Display) -> Value {
    let mut out = json!({});
    let mut errors = json!({});
    for key in ["brightness", "contrast", "volume", "mute", "input"] {
        if d.builtin && key != "brightness" {
            continue;
        }
        match get(d, key) {
            Ok(v) => out[key] = json!(v),
            Err(e) => errors[key] = json!(e),
        }
    }
    out["errors"] = errors;
    out
}
pub fn set(d: &Display, key: &str, value: u16) -> Result<(), String> {
    let op = code(key)?;
    if d.builtin {
        if key != "brightness" || value > 100 {
            return Err(tr(
                "内建显示器亮度范围为 0–100",
                "Built-in display brightness must be between 0 and 100",
            )
            .into());
        }
        return color::set_builtin_brightness(d.id, value as f32 / 100.);
    }
    let v = match key {
        "mute" if [1, 2].contains(&value) => value,
        "input" if INPUTS.contains(&value) => value,
        "mute" | "input" => return Err(tr("不支持的控制值", "Unsupported control value").into()),
        _ => return ddc::write_percent(d.id, op, value),
    };
    ddc::write(d.id, op, v)
}
pub fn step(d: &Display, key: &str, delta: i16) -> Result<u16, String> {
    if !matches!(key, "brightness" | "volume") {
        return Err(tr(
            "快捷键仅支持亮度与音量",
            "Shortcuts support brightness and volume only",
        )
        .into());
    }
    let value = (get(d, key)? as i16 + delta).clamp(0, 100) as u16;
    set(d, key, value)?;
    Ok(value)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ddc_ranges() {
        use crate::ddc::raw;
        for m in [100, 255, 65535] {
            for p in 0..=100 {
                assert_eq!(percent(raw(p, m).unwrap(), m).unwrap(), p)
            }
        }
        assert!(raw(101, 100).is_err());
        assert!(raw(90, 0).is_err());
        assert!(percent(400, 255).is_err());
        assert!(percent(9, 0).is_err());
    }
    #[test]
    fn protect_visibility() {
        for tone in [
            Tone {
                dim: 0,
                ..Tone::default()
            },
            Tone {
                kelvin: 500,
                ..Tone::default()
            },
            Tone {
                rgb: [0; 3],
                ..Tone::default()
            },
        ] {
            assert!(tone.validate().is_err());
        }
        assert!(Tone::default().validate().is_ok());
    }
    #[test]
    fn library_round_trip() {
        let mut lib = Library::default();
        lib.presets.insert("校色".to_string(), Tone::default());
        lib.favorites
            .insert("panel".to_string(), vec!["1920x1080".to_string()]);
        let copy: Library = serde_json::from_slice(&serde_json::to_vec(&lib).unwrap()).unwrap();
        assert_eq!(lib.presets, copy.presets);
        assert_eq!(lib.favorites, copy.favorites);
    }
}
