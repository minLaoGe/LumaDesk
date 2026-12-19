//! ColorSync's profile repository and per-user default display associations.
//! Never treat a name supplied by a caller as a file path or URL.
use crate::i18n::{tr, tr_format};
use std::collections::BTreeMap;
use std::ffi::{c_char, c_void, CStr};
use std::ptr::{addr_of, addr_of_mut, null, null_mut};

#[derive(Debug)]
pub struct Profiles {
    pub current: Option<String>,
    pub choices: Vec<String>,
}

type Ref = *const c_void;
#[link(name = "CoreGraphics", kind = "framework")]
extern "C" {
    fn CGDisplayIsOnline(id: u32) -> u32;
}
#[link(name = "CoreFoundation", kind = "framework")]
extern "C" {
    static kCFNull: Ref;
    static kCFBooleanTrue: Ref;
    // Only their addresses are used; these are constant structs, not pointers.
    static kCFTypeDictionaryKeyCallBacks: u8;
    static kCFTypeDictionaryValueCallBacks: u8;
    fn CFRelease(value: Ref);
    fn CFRetain(value: Ref) -> Ref;
    fn CFEqual(a: Ref, b: Ref) -> u8;
    fn CFGetTypeID(value: Ref) -> usize;
    fn CFStringGetTypeID() -> usize;
    fn CFStringGetCString(value: Ref, buf: *mut c_char, size: isize, encoding: u32) -> u8;
    fn CFURLGetTypeID() -> usize;
    fn CFURLCopyLastPathComponent(url: Ref) -> Ref;
    fn CFDictionaryCreate(
        allocator: Ref,
        keys: *const Ref,
        values: *const Ref,
        count: isize,
        key_callbacks: Ref,
        value_callbacks: Ref,
    ) -> Ref;
    fn CFDictionaryGetValue(dict: Ref, key: Ref) -> Ref;
}
#[link(name = "ColorSync", kind = "framework")]
extern "C" {
    static kColorSyncDisplayDeviceClass: Ref;
    static kColorSyncDeviceDefaultProfileID: Ref;
    static kColorSyncProfileClass: Ref;
    static kColorSyncProfileColorSpace: Ref;
    static kColorSyncProfileDescription: Ref;
    static kColorSyncProfileURL: Ref;
    static kColorSyncProfileIsValid: Ref;
    static kColorSyncSigDisplayClass: Ref;
    static kColorSyncSigRgbData: Ref;
    static kColorSyncWaitForCacheReply: Ref;
    fn CGDisplayCreateUUIDFromDisplayID(display: u32) -> Ref;
    fn ColorSyncDeviceCopyDeviceInfo(class: Ref, uuid: Ref) -> Ref;
    fn ColorSyncProfileCreateWithDisplayID(display: u32) -> Ref;
    fn ColorSyncProfileGetURL(profile: Ref, error: *mut Ref) -> Ref;
    fn ColorSyncProfileCopyDescriptionString(profile: Ref) -> Ref;
    fn ColorSyncIterateInstalledProfilesWithOptions(
        callback: unsafe extern "C" fn(Ref, *mut c_void) -> bool,
        seed: *mut u32,
        context: *mut c_void,
        options: Ref,
        error: *mut Ref,
    );
    fn ColorSyncDeviceSetCustomProfiles(class: Ref, uuid: Ref, info: Ref) -> bool;
}

struct Owned(Ref);
impl Owned {
    unsafe fn new(r: Ref) -> Option<Self> {
        (!r.is_null()).then(|| Self(r))
    }
    unsafe fn dictionary(key: Ref, value: Ref) -> Result<Self, String> {
        Self::new(CFDictionaryCreate(
            null(),
            &key,
            &value,
            1,
            addr_of!(kCFTypeDictionaryKeyCallBacks).cast(),
            addr_of!(kCFTypeDictionaryValueCallBacks).cast(),
        ))
        .ok_or_else(|| {
            tr(
                "无法创建 ColorSync 参数",
                "Could not create ColorSync options",
            )
            .into()
        })
    }
}
impl Drop for Owned {
    fn drop(&mut self) {
        unsafe { CFRelease(self.0) }
    }
}

unsafe fn string(s: Ref) -> Option<String> {
    if s.is_null() || CFGetTypeID(s) != CFStringGetTypeID() {
        return None;
    }
    let mut buf = [0 as c_char; 1024];
    if CFStringGetCString(s, buf.as_mut_ptr(), buf.len() as isize, 0x0800_0100) == 0 {
        return None;
    }
    let name = CStr::from_ptr(buf.as_ptr()).to_str().ok()?.trim();
    if name.is_empty() || name.chars().any(char::is_control) {
        None
    } else {
        Some(name.to_owned())
    }
}

fn device(id: u32) -> Result<Owned, String> {
    unsafe {
        if id == 0 || CGDisplayIsOnline(id) == 0 {
            return Err(tr("显示器不在线", "The display is offline").into());
        }
        let uuid = Owned::new(CGDisplayCreateUUIDFromDisplayID(id))
            .ok_or(tr("无法识别显示器", "Could not identify the display"))?;
        let _info = Owned::new(ColorSyncDeviceCopyDeviceInfo(
            kColorSyncDisplayDeviceClass,
            uuid.0,
        ))
        .ok_or(tr(
            "显示器尚未注册到 ColorSync",
            "The display is not registered with ColorSync",
        ))?;
        Ok(uuid)
    }
}

unsafe fn equal(a: Ref, b: Ref) -> bool {
    !a.is_null() && !b.is_null() && CFEqual(a, b) != 0
}

struct Entry {
    name: String,
    filename: String,
    url: Owned,
}

unsafe extern "C" fn collect(info: Ref, ctx: *mut c_void) -> bool {
    if info.is_null() || ctx.is_null() {
        return false;
    }
    let get = |key| CFDictionaryGetValue(info, key);
    let valid = get(kColorSyncProfileIsValid);
    let url = get(kColorSyncProfileURL);
    // Only validated profiles reach the callback. Older caches may omit IsValid.
    if !equal(get(kColorSyncProfileClass), kColorSyncSigDisplayClass)
        || !equal(get(kColorSyncProfileColorSpace), kColorSyncSigRgbData)
        || (!valid.is_null() && !equal(valid, kCFBooleanTrue))
        || url.is_null()
        || CFGetTypeID(url) != CFURLGetTypeID()
    {
        return true;
    }
    let Some(name) = string(get(kColorSyncProfileDescription)) else {
        return true;
    };
    let Some(filename) = Owned::new(CFURLCopyLastPathComponent(url)).and_then(|s| string(s.0))
    else {
        return true;
    };
    let entries = &mut *ctx.cast::<Vec<Entry>>();
    if !entries.iter().any(|e| equal(e.url.0, url)) {
        entries.push(Entry {
            name,
            filename,
            url: Owned(CFRetain(url)),
        });
    }
    true
}

// An ICC description alone is not unique. File names disambiguate multiple
// installations. If even those are identical, never silently choose one.
fn labels(names: &[(&str, &str)]) -> Vec<String> {
    let mut counts = BTreeMap::new();
    for &(name, _) in names {
        *counts.entry(name).or_insert(0usize) += 1;
    }
    names
        .iter()
        .map(|&(name, file)| {
            if counts[name] > 1 {
                tr_format!("{name}（{file}）", "{name} ({file})")
            } else {
                name.to_owned()
            }
        })
        .collect()
}

#[derive(Default)]
struct Catalog {
    by_label: BTreeMap<String, Option<Owned>>,
    repeated: Vec<String>,
}
impl Catalog {
    fn load() -> Result<Self, String> {
        let mut entries = Vec::<Entry>::new();
        unsafe {
            let options = Owned::dictionary(kColorSyncWaitForCacheReply, kCFBooleanTrue)?;
            let mut error = null();
            ColorSyncIterateInstalledProfilesWithOptions(
                collect,
                null_mut(),
                addr_of_mut!(entries).cast(),
                options.0,
                &mut error,
            );
            if let Some(_err) = Owned::new(error) {
                return Err(tr(
                    "ColorSync 无法读取已安装的描述文件",
                    "ColorSync could not read the installed profiles",
                )
                .into());
            }
        }
        let names = entries
            .iter()
            .map(|e| (e.name.as_str(), e.filename.as_str()))
            .collect::<Vec<_>>();
        let labels = labels(&names);
        let mut catalog = Self::default();
        for (entry, label) in entries.into_iter().zip(labels) {
            if label != entry.name {
                catalog.repeated.push(entry.name);
            }
            catalog
                .by_label
                .entry(label)
                .and_modify(|v| *v = None)
                .or_insert(Some(entry.url));
        }
        Ok(catalog)
    }
    fn get(&self, label: &str) -> Result<Ref, String> {
        if self.repeated.iter().any(|s| s == label) {
            return Err(tr("存在重名描述文件，请选择带文件名的唯一项", "Several profiles share this name. Select a unique entry that includes the filename.").into());
        }
        match self.by_label.get(label) {
            Some(Some(url)) => Ok(url.0),
            None => Err(tr(
                "未找到该 RGB 显示描述文件，请刷新列表",
                "Could not find the RGB display profile. Refresh the list.",
            )
            .into()),
            Some(None) => Err(tr(
                "多个颜色描述文件的名称和文件名均相同，无法唯一选择",
                "Multiple profiles share the same name and filename. Choose another profile.",
            )
            .into()),
        }
    }
    unsafe fn current(&self, id: u32) -> Option<String> {
        let profile = Owned::new(ColorSyncProfileCreateWithDisplayID(id))?;
        let url = ColorSyncProfileGetURL(profile.0, null_mut());
        for (label, item) in &self.by_label {
            if let Some(candidate) = item {
                if equal(candidate.0, url) {
                    return Some(label.clone());
                }
            }
        }
        let name = Owned::new(ColorSyncProfileCopyDescriptionString(profile.0))?;
        string(name.0)
    }
}

pub fn list(display: u32) -> Result<Profiles, String> {
    let _uuid = device(display)?;
    let catalog = Catalog::load()?;
    let current = unsafe { catalog.current(display) };
    let choices = catalog
        .by_label
        .keys()
        .filter(|name| catalog.get(name).is_ok())
        .cloned()
        .collect();
    Ok(Profiles { current, choices })
}

pub fn apply(display: u32, name: Option<&str>) -> Result<(), String> {
    let uuid = device(display)?;
    unsafe {
        let info = match name {
            Some(label) => {
                let catalog = Catalog::load()?;
                // The dictionary retains both the key and the selected URL.
                Owned::dictionary(kColorSyncDeviceDefaultProfileID, catalog.get(label)?)?
            }
            None => Owned::dictionary(kColorSyncDeviceDefaultProfileID, kCFNull)?,
        };
        if !equal(device(display)?.0, uuid.0) {
            return Err(tr(
                "显示器已更换，请重新选择",
                "The display has changed. Select it again.",
            )
            .into());
        }
        if !ColorSyncDeviceSetCustomProfiles(kColorSyncDisplayDeviceClass, uuid.0, info.0) {
            return Err(tr(
                "ColorSync 拒绝更改此显示器的颜色描述文件",
                "ColorSync declined the profile change for this display",
            )
            .into());
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn collisions_are_disambiguated_without_relying_on_iteration_order() {
        assert_eq!(
            labels(&[("P3", "p.icc"), ("RGB", "s.icc"), ("RGB", "r.icc")]),
            ["P3", "RGB（s.icc）", "RGB（r.icc）"]
        );
        let mut c = Catalog::default();
        c.repeated.push("RGB".to_owned());
        c.by_label.insert("RGB（s.icc）".into(), None);
        assert!(c.get("RGB").is_err());
        assert!(c.get("RGB（s.icc）").is_err());
        assert!(c.get("/tmp/profile.icc").is_err());
    }
    #[test]
    #[ignore = "requires a graphical session"]
    fn list_only() {
        #[link(name = "CoreGraphics", kind = "framework")]
        extern "C" {
            fn CGMainDisplayID() -> u32;
        }
        let p = list(unsafe { CGMainDisplayID() }).unwrap();
        println!("current={:?} choices={}", p.current, p.choices.len());
        assert!(p.choices.windows(2).all(|w| w[0] < w[1]));
        assert!(!p.choices.is_empty());
    }
}
