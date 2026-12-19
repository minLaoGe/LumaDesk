//! Localize app-owned messages at their source. Device names, profile names,
//! saved presets and protocol keys pass through unchanged.
use std::sync::atomic::{AtomicBool, Ordering};

static ENGLISH: AtomicBool = AtomicBool::new(false);

pub fn set_english(english: bool) {
    ENGLISH.store(english, Ordering::Relaxed);
}

pub fn english() -> bool {
    ENGLISH.load(Ordering::Relaxed)
}

pub fn tr(zh: &'static str, en: &'static str) -> &'static str {
    if english() {
        en
    } else {
        zh
    }
}

// Keep both format strings checked by Rust and evaluate arguments only once.
macro_rules! tr_format {
    ($zh:literal, $en:literal $(, $arg:expr)* $(,)?) => {
        if $crate::i18n::english() {
            format!($en $(, $arg)*)
        } else {
            format!($zh $(, $arg)*)
        }
    };
}
pub(crate) use tr_format;

#[test]
fn switching_languages_keeps_user_text() {
    // Change the process-wide preference in an isolated copy of this test.
    // Parallel tests can still assert the original Chinese messages.
    if std::env::var_os("LUMADESK_LOCALE_TEST_CHILD").is_none() {
        let run = std::process::Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "i18n::switching_languages_keeps_user_text"])
            .env("LUMADESK_LOCALE_TEST_CHILD", "1")
            .output()
            .unwrap();
        assert!(run.status.success(), "{run:?}");
        return;
    }
    assert!(!english());
    let error = || crate::controls::code("invalid").unwrap_err();
    assert_eq!(error(), "未知硬件控制项");
    set_english(true);
    assert_eq!(error(), "Unknown hardware control");
    let name = "内建显示器 · 自选 {RGB}";
    assert_eq!(
        tr_format!("显示器 {name}", "Display {name}"),
        format!("Display {name}")
    );
    // The unsupported VCP code is rejected before any display I/O.
    assert_eq!(
        crate::ddc::read(0, 0xff).unwrap_err(),
        "Unsupported DDC control 0xFF"
    );
    set_english(false);
    assert_eq!(error(), "未知硬件控制项");
}
