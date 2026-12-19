//! A per-display, reversible software filter and independent built-in backlight.
//! Keep one Colors instance for the GUI lifetime. Never restore all ColorSync
//! profiles globally, since other displays may belong to other tools.

use crate::i18n::{tr, tr_format};
use std::{
    collections::HashMap,
    ffi::{c_char, c_void},
    sync::OnceLock,
};

#[link(name = "CoreGraphics", kind = "framework")]
extern "C" {
    fn CGDisplayIsBuiltin(id: u32) -> u32;
    fn CGDisplayIsActive(id: u32) -> u32;
    fn CGDisplayIsOnline(id: u32) -> u32;
    fn CGDisplayVendorNumber(id: u32) -> u32;
    fn CGDisplayModelNumber(id: u32) -> u32;
    fn CGDisplaySerialNumber(id: u32) -> u32;
    fn CGDisplayUnitNumber(id: u32) -> u32;
    fn CGDisplayGammaTableCapacity(id: u32) -> u32;
    fn CGGetDisplayTransferByTable(
        id: u32,
        count: u32,
        r: *mut f32,
        g: *mut f32,
        b: *mut f32,
        actual: *mut u32,
    ) -> i32;
    fn CGSetDisplayTransferByTable(
        id: u32,
        count: u32,
        r: *const f32,
        g: *const f32,
        b: *const f32,
    ) -> i32;
}

extern "C" {
    fn dlopen(path: *const c_char, mode: i32) -> *mut c_void;
    fn dlsym(handle: *mut c_void, name: *const c_char) -> *mut c_void;
}

type GetBrightness = unsafe extern "C" fn(u32, *mut f32) -> i32;
type SetBrightness = unsafe extern "C" fn(u32, f32) -> i32;

struct Backlight {
    get: GetBrightness,
    set: SetBrightness,
}

fn backlight(id: u32) -> Result<&'static Backlight, String> {
    if id == 0 || unsafe { CGDisplayIsOnline(id) == 0 || CGDisplayIsBuiltin(id) == 0 } {
        return Err(tr("请先连接内建显示器", "Connect the built-in display first").into());
    }
    // DisplayServices is private. Resolve it once, keep it loaded while the
    // function pointers are in use and fail explicitly on unsupported systems.
    static API: OnceLock<Option<Backlight>> = OnceLock::new();
    API.get_or_init(|| unsafe {
        const PATH: &[u8] =
            b"/System/Library/PrivateFrameworks/DisplayServices.framework/DisplayServices\0";
        let handle = dlopen(PATH.as_ptr().cast(), 2 | 4); // RTLD_NOW | RTLD_LOCAL
        if handle.is_null() {
            return None;
        }
        let get = dlsym(handle, b"DisplayServicesGetBrightness\0".as_ptr().cast());
        let set = dlsym(handle, b"DisplayServicesSetBrightness\0".as_ptr().cast());
        if get.is_null() || set.is_null() {
            return None;
        }
        Some(Backlight {
            get: std::mem::transmute::<*mut c_void, GetBrightness>(get),
            set: std::mem::transmute::<*mut c_void, SetBrightness>(set),
        })
    })
    .as_ref()
    .ok_or_else(|| {
        tr(
            "此系统的内置屏亮度接口不可用",
            "Built-in display brightness controls are unavailable on this system",
        )
        .into()
    })
}

pub fn builtin_brightness(id: u32) -> Result<f32, String> {
    let mut level = f32::NAN;
    let status = unsafe { (backlight(id)?.get)(id, &mut level) };
    if status != 0 || !(0.0..=1.0).contains(&level) {
        return Err(tr_format!(
            "无法读取内置屏亮度（状态码 {status}）",
            "Could not read built-in display brightness (status {status})"
        ));
    }
    Ok(level)
}

pub fn set_builtin_brightness(id: u32, value: f32) -> Result<(), String> {
    if !(0.0..=1.0).contains(&value) {
        return Err(tr(
            "内置屏亮度范围为 0% 到 100%",
            "Built-in display brightness must be between 0% and 100%",
        )
        .into());
    }
    if id == 0 || unsafe { CGDisplayIsActive(id) == 0 } {
        return Err(tr("请先唤醒内建显示器", "Wake the built-in display first").into());
    }
    let status = unsafe { (backlight(id)?.set)(id, value) };
    if status != 0 {
        return Err(tr_format!(
            "无法设置内置屏亮度（状态码 {status}）",
            "Could not set built-in display brightness (status {status})"
        ));
    }
    Ok(())
}

// Krystek's approximation to the Planckian locus in CIE 1960 UCS.
// https://google.github.io/filament/Filament.html (Color temperature)
fn white_point(t: f64) -> [f64; 3] {
    let u = (0.860117757 + t * (1.54118254e-4 + t * 1.28641212e-7))
        / (1.0 + t * (8.42420235e-4 + t * 7.08145163e-7));
    let v = (0.317398726 + t * (4.22806245e-5 + t * 4.20481691e-8))
        / (1.0 + t * (-2.89741816e-5 + t * 1.61456053e-7));

    // Convert u,v to XYZ with Y=1, then to linear sRGB.
    let x = 3.0 * u / (2.0 * v);
    let z = (4.0 - u - 10.0 * v) / (2.0 * v);
    [
        3.2404542 * x - 1.5371385 - 0.4985314 * z,
        -0.969266 * x + 1.8760108 + 0.041556 * z,
        0.0556434 * x - 0.2040259 + 1.0572252 * z,
    ]
}

fn gains(brightness: f32, kelvin: u32, rgb: [f32; 3]) -> Result<[f32; 3], String> {
    if !(0.1..=1.0).contains(&brightness) {
        return Err(tr(
            "软件亮度范围为 10% 到 100%",
            "Software brightness must be between 10% and 100%",
        )
        .into());
    }
    if !(1000..=15000).contains(&kelvin) {
        return Err(tr(
            "色温范围为 1000 到 15000 K",
            "Color temperature must be between 1,000 and 15,000 K",
        )
        .into());
    }
    if rgb.iter().any(|v| !(0.0..=1.0).contains(v)) {
        return Err(tr(
            "各颜色通道范围为 0% 到 100%",
            "Each color channel must be between 0% and 100%",
        )
        .into());
    }
    // Scale relative to the user's existing white point. Keep the brightest
    // channel at unity before applying manual gains and software dimming.
    let neutral = white_point(6500.0);
    let mut linear = white_point(kelvin as f64);
    for i in 0..3 {
        linear[i] = (linear[i] / neutral[i]).max(0.0);
    }
    let peak = linear.iter().copied().fold(0.0, f64::max);
    let result =
        std::array::from_fn(|i| brightness * rgb[i] * (linear[i] / peak).powf(1.0 / 2.2) as f32);
    if result.iter().all(|v| *v < 0.01) {
        return Err(tr(
            "此组合会让画面过暗，请调高亮度或颜色通道",
            "This combination would make the screen too dark. Increase brightness or RGB gain.",
        )
        .into());
    }
    Ok(result)
}

type Identity = [u32; 4];

fn identity(id: u32) -> Result<Identity, String> {
    if id == 0 || unsafe { CGDisplayIsActive(id) == 0 } {
        return Err(tr(
            "显示器已休眠或断开连接",
            "The display is asleep or disconnected",
        )
        .into());
    }
    Ok(unsafe {
        [
            CGDisplayVendorNumber(id),
            CGDisplayModelNumber(id),
            CGDisplaySerialNumber(id),
            CGDisplayUnitNumber(id),
        ]
    })
}

#[derive(Clone)]
struct Table([Vec<f32>; 3]);

impl Table {
    fn read(id: u32) -> Result<Self, String> {
        let capacity = unsafe { CGDisplayGammaTableCapacity(id) };
        if !(2..=65536).contains(&capacity) {
            return Err(tr(
                "此显示器不支持软件色彩调节",
                "This display does not support software color adjustments",
            )
            .into());
        }
        let mut table = Self(std::array::from_fn(|_| vec![0.0; capacity as usize]));
        let [r, g, b] = &mut table.0;
        let mut count = 0;
        // Three distinct writable buffers with exactly capacity entries.
        let status = unsafe {
            CGGetDisplayTransferByTable(
                id,
                capacity,
                r.as_mut_ptr(),
                g.as_mut_ptr(),
                b.as_mut_ptr(),
                &mut count,
            )
        };
        if status != 0 || !(2..=capacity).contains(&count) {
            return Err(tr_format!(
                "无法读取显示器色彩表（状态码 {status}）",
                "Could not read the display's gamma table (status {status})"
            ));
        }
        for ch in &mut table.0 {
            ch.truncate(count as usize);
            if ch.iter().any(|v| !(0.0..=1.0).contains(v)) {
                return Err(tr(
                    "原色彩表超出可恢复范围，已取消修改",
                    "The original gamma table cannot be restored safely. No changes were made.",
                )
                .into());
            }
        }
        Ok(table)
    }

    fn write(&self, id: u32, target: Identity) -> Result<(), String> {
        if identity(id)? != target {
            return Err(tr(
                "显示器已更换，请刷新后重试",
                "The display has changed. Refresh the list and try again.",
            )
            .into());
        }
        let [r, g, b] = &self.0;
        let status = unsafe {
            CGSetDisplayTransferByTable(id, r.len() as u32, r.as_ptr(), g.as_ptr(), b.as_ptr())
        };
        if status != 0 {
            return Err(tr_format!(
                "无法设置显示器色彩表（状态码 {status}）",
                "Could not set the display's gamma table (status {status})"
            ));
        }
        Ok(())
    }

    fn scaled(&self, factors: [f32; 3]) -> Self {
        let mut output = self.clone();
        for (ch, gain) in output.0.iter_mut().zip(factors) {
            for v in ch {
                *v *= gain;
            }
        }
        output
    }

    // Allow one level of 8-bit quantization on a hardware LUT round trip.
    fn matches(&self, other: &Self) -> bool {
        self.0.iter().zip(&other.0).all(|(a, b)| {
            a.len() == b.len() && a.iter().zip(b).all(|(x, y)| (x - y).abs() <= 1.0 / 255.0)
        })
    }
}

struct Saved {
    target: Identity,
    original: Table,
    applied: Table,
}

impl Saved {
    fn owns(&self, target: Identity, current: &Table) -> bool {
        self.target == target && self.applied.matches(current)
    }
}

#[derive(Default)]
pub struct Colors {
    saved: HashMap<u32, Saved>,
}

impl Colors {
    pub fn apply(
        &mut self,
        id: u32,
        brightness: f32,
        kelvin: u32,
        rgb: [f32; 3],
    ) -> Result<(), String> {
        let factors = gains(brightness, kelvin, rgb)?;
        if factors == [1.0; 3] {
            return self.reset(id);
        }
        let target = identity(id)?;
        let current = Table::read(id)?;
        // Recompute every slider update from the original calibration. A new
        // screen or an external profile change starts a fresh session.
        let original = match self.saved.get(&id) {
            Some(saved) if saved.owns(target, &current) => saved.original.clone(),
            _ => current,
        };
        let applied = original.scaled(factors);
        applied.write(id, target)?;
        self.saved.insert(
            id,
            Saved {
                target,
                original,
                applied,
            },
        );
        Ok(())
    }

    pub fn reset(&mut self, id: u32) -> Result<(), String> {
        let Some(saved) = self.saved.get(&id) else { return Ok(()) };
        let target = identity(id)?;
        if target == saved.target && saved.owns(target, &Table::read(id)?) {
            saved.original.write(id, target)?;
        }
        // If an unrelated display or another utility took over, leave it alone.
        self.saved.remove(&id);
        Ok(())
    }

    pub fn reset_all(&mut self) {
        for id in self.saved.keys().copied().collect::<Vec<_>>() {
            let _ = self.reset(id);
        }
    }
}

impl Drop for Colors {
    fn drop(&mut self) {
        self.reset_all();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn neutral_is_exact_and_filters_use_absolute_values() {
        assert_eq!(gains(1.0, 6500, [1.0; 3]).unwrap(), [1.0; 3]);
        assert_eq!(gains(0.5, 6500, [1.0, 0.5, 0.0]).unwrap(), [0.5, 0.25, 0.0]);
        let table = Table([
            vec![0.0, 0.4, 1.0],
            vec![0.0, 0.5, 1.0],
            vec![0.05, 0.6, 0.98],
        ]);
        let first = table.scaled([0.8; 3]);
        let next = table.scaled([0.6; 3]);
        assert_eq!(table.0[2][2], 0.98);
        assert_eq!(next.0[0][1], 0.4 * 0.6);
        assert!(!next.matches(&first.scaled([0.6; 3])));
    }

    #[test]
    fn warm_and_cool_follow_kelvin_and_preserve_peak() {
        let warm = gains(1.0, 3000, [1.0; 3]).unwrap();
        let cool = gains(1.0, 9000, [1.0; 3]).unwrap();
        assert!(warm[0] > warm[1] && warm[1] > warm[2]);
        assert!(cool[0] < cool[1] && cool[1] < cool[2]);
        for k in (1000..=15000).step_by(25) {
            let gain = gains(0.7, k, [1.0; 3]).unwrap();
            assert!(gain.iter().all(|v| (0.0..=0.7).contains(v)));
            assert!(gain.contains(&0.7));
        }
    }

    #[test]
    fn invalid_values_are_rejected_before_io() {
        for invalid in [f32::NAN, f32::INFINITY, -1.0, 1.01] {
            assert!(gains(invalid, 6500, [1.0; 3]).is_err());
            assert!(gains(1.0, 6500, [1.0, invalid, 1.0]).is_err());
        }
        assert!(gains(0.09, 6500, [1.0; 3]).is_err());
        assert!(gains(1.0, 0, [1.0; 3]).is_err());
        assert!(gains(1.0, 6500, [0.0; 3]).is_err());
    }

    #[test]
    fn external_profile_and_replaced_monitor_are_left_alone() {
        let original = Table(std::array::from_fn(|_| vec![0.0, 0.5, 1.0]));
        let saved = Saved {
            target: [1, 2, 3, 4],
            applied: original.scaled([0.8; 3]),
            original,
        };
        assert!(saved.owns(saved.target, &saved.original.scaled([0.801; 3])));
        assert!(!saved.owns(saved.target, &saved.original));
        assert!(!saved.owns([1, 2, 9, 4], &saved.applied));
        let mut colors = Colors::default();
        colors.reset(0).unwrap();
        colors.apply(0, 1.0, 6500, [1.0; 3]).unwrap();
        fn is_send<T: Send>() {}
        is_send::<Colors>();
    }

    #[test]
    #[ignore = "requires an active macOS WindowServer; only reads connected displays"]
    fn inspect_online_displays_read_only() {
        extern "C" {
            fn CGGetOnlineDisplayList(capacity: u32, ids: *mut u32, count: *mut u32) -> i32;
        }
        let mut ids = [0; 16];
        let mut count = 0;
        assert_eq!(
            unsafe { CGGetOnlineDisplayList(ids.len() as u32, ids.as_mut_ptr(), &mut count) },
            0
        );
        for &id in &ids[..count as usize] {
            if unsafe { CGDisplayIsActive(id) == 0 } {
                continue;
            }
            let table = Table::read(id).unwrap();
            eprintln!("id {id} gamma sample count {}", table.0[0].len());
            if unsafe { CGDisplayIsBuiltin(id) != 0 } {
                eprintln!(
                    "id {id} backlight {:.1}%",
                    builtin_brightness(id).unwrap() * 100.0
                );
            }
        }
    }
}
