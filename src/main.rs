mod cli;
mod color;
mod controls;
mod ddc;
mod display;
mod engine;
mod i18n;
mod profiles;
mod sleep;

use serde_json::{json, Value};
use std::ffi::{c_char, CStr, CString};

extern "C" {
    fn ld_init_language(allow_override: i32) -> i32;
    fn ld_run(html: *const c_char, menu: *const c_char, preview: *const c_char);
}

#[no_mangle]
extern "C" fn ld_set_english(english: i32) {
    i18n::set_english(english != 0);
}

// One serialized queue in AppKit calls this entry point. No user-provided code is evaluated.
#[no_mangle]
unsafe extern "C" fn ld_request(input: *const c_char) -> *mut c_char {
    let request = std::panic::catch_unwind(|| -> Result<Value, String> {
        let bytes = CStr::from_ptr(input).to_bytes();
        if bytes.len() > 16384 {
            return Err(i18n::tr("命令过长", "Command too long").into());
        }
        let value = serde_json::from_slice(bytes).map_err(|e| e.to_string())?;
        engine::request(&value)
    })
    .unwrap_or_else(|_| {
        Err(i18n::tr(
            "处理请求失败，请重新检测显示器",
            "Request failed. Detect displays again.",
        )
        .into())
    });
    let result = match request {
        Ok(data) => json!({"ok":true,"data":data}),
        Err(error) => json!({"ok":false,"error":error}),
    };
    CString::new(result.to_string()).unwrap().into_raw()
}
#[no_mangle]
unsafe extern "C" fn ld_free(ptr: *mut c_char) {
    drop(CString::from_raw(ptr));
}

fn main() {
    let args = std::env::args()
        .skip(1)
        .filter(|s| !s.starts_with("-psn_"))
        .collect::<Vec<_>>();
    let (page, launch) = match args.first().map(String::as_str) {
        Some("--arrange") => ("arrange", &args[1..]),
        Some("--settings") => ("settings", &args[1..]),
        Some("--sleep-timer") => ("sleep", &args[1..]),
        Some("--menu") => ("device", &args[1..]),
        _ => ("device", &args[..]),
    };
    let preview = launch.len() == 2 && launch[0] == "--preview";
    let gui = launch.is_empty() || launch == ["--awake"] || preview;
    // The CLI and read-only previews may override the saved preference for one invocation.
    ld_set_english(unsafe { ld_init_language(i32::from(!gui || preview)) });
    if gui {
        let html = include_str!("../ui/index.html")
            .replace("/*START*/", page)
            .replace("/*STYLE*/", include_str!("../ui/app.css"))
            .replace(
                "/*SCRIPT*/",
                concat!(
                    include_str!("../ui/layout.js"),
                    "\n",
                    include_str!("../ui/app.js")
                ),
            );
        let html = CString::new(html).unwrap();
        let menu = CString::new(
            include_str!("../ui/menu.html").replace("/*LAYOUT*/", include_str!("../ui/layout.js")),
        )
        .unwrap();
        let preview = CString::new(launch.get(1).map(String::as_str).unwrap_or("")).unwrap();
        unsafe { ld_run(html.as_ptr(), menu.as_ptr(), preview.as_ptr()) }
    } else if let Err(e) = cli::run(&args) {
        eprintln!("LumaDesk · {e}");
        std::process::exit(1)
    }
}
