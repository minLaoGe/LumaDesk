mod cli;
mod color;
mod controls;
mod ddc;
mod display;
mod engine;
mod profiles;

use serde_json::{json, Value};
use std::ffi::{c_char, CStr, CString};

extern "C" {
    fn ld_run(html: *const c_char, menu: *const c_char, preview: *const c_char);
}

// One serialized queue in AppKit calls this entry point. No user-provided code is evaluated.
#[no_mangle]
unsafe extern "C" fn ld_request(input: *const c_char) -> *mut c_char {
    let request = std::panic::catch_unwind(|| -> Result<Value, String> {
        let bytes = CStr::from_ptr(input).to_bytes();
        if bytes.len() > 16384 {
            return Err("命令过长".into());
        }
        let value = serde_json::from_slice(bytes).map_err(|e| e.to_string())?;
        engine::request(&value)
    })
    .unwrap_or_else(|_| Err("处理请求失败，请重新检测显示器".into()));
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
    let arrange = args.first().is_some_and(|arg| arg == "--arrange");
    let menu_start = args.first().is_some_and(|arg| arg == "--menu");
    let launch = &args[usize::from(arrange || menu_start)..];
    if launch.is_empty() || launch == ["--awake"] || (launch.len() == 2 && launch[0] == "--preview")
    {
        let html = include_str!("../ui/index.html")
            .replace("/*START*/", if arrange { "arrange" } else { "device" })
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
