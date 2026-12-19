use std::{env, path::PathBuf, process::Command};

fn main() {
    assert_eq!(
        env::var("TARGET").unwrap(),
        "aarch64-apple-darwin",
        "需要 Apple 芯片 Mac"
    );
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    let mut archive = Command::new("ar");
    archive.arg("rcs").arg(out.join("libshell.a"));
    println!("cargo:rerun-if-changed=native/sleep_timer.h");
    for file in ["shell", "virtual", "pip", "sleep_timer"] {
        let src = format!("native/{file}.m");
        println!("cargo:rerun-if-changed={src}");
        let obj = out.join(format!("{file}.o"));
        assert!(Command::new("xcrun")
            .args([
                "clang",
                "-fobjc-arc",
                "-fblocks",
                "-O2",
                "-Wall",
                "-mmacosx-version-min=14.0",
                "-c",
                &src,
                "-o"
            ])
            .arg(&obj)
            .status()
            .unwrap()
            .success());
        archive.arg(obj);
    }
    assert!(archive.status().unwrap().success());
    println!("cargo:rustc-link-search=native={}", out.display());
    println!("cargo:rustc-link-lib=static=shell");
    // Clang's @available checks require its platform runtime when linking with Rust.
    let rt = Command::new("xcrun")
        .args(["clang", "--print-resource-dir"])
        .output()
        .unwrap();
    assert!(rt.status.success());
    println!(
        "cargo:rustc-link-search=native={}/lib/darwin",
        String::from_utf8(rt.stdout).unwrap().trim()
    );
    println!("cargo:rustc-link-lib=static=clang_rt.osx");
    for fw in [
        "AppKit",
        "WebKit",
        "CoreGraphics",
        "Carbon",
        "ScreenCaptureKit",
        "AVFoundation",
        "CoreMedia",
        "QuartzCore",
        "IOKit",
    ] {
        println!("cargo:rustc-link-lib=framework={fw}");
    }
}
