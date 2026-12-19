use crate::i18n::{tr, tr_format};
use crate::{controls, ddc, display, engine};
use serde_json::{json, Value};
use std::io::{IsTerminal, Write};
use std::time::Duration;

const USAGE_ZH: &str = "LumaDesk · macOS 显示器控制
  lumadesk                       打开图形界面
  lumadesk --menu                展开菜单栏的显示器面板
  lumadesk --arrange             打开屏幕排列和扩展、镜像设置
  lumadesk --settings            打开设置页
  lumadesk --sleep-timer         打开 Mac 睡眠定时页
  lumadesk --awake               启动面板并保持屏幕常亮
  lumadesk list [--json]         查看已连接的显示器
  lumadesk modes ID              查看全部模式，含 HiDPI 与刷新率
  lumadesk get ID                读取亮度、音量等硬件状态
  lumadesk profiles ID           列出可用颜色描述文件与当前关联
  lumadesk set ID KEY VALUE      brightness / contrast / volume (0–100)
                                 mute (1 静音，2 解除)
                                 input (15/16 DP，17/18 HDMI，27 USB-C)，需追加 --confirm
  lumadesk mode ID MODE          临时试用显示模式，15 秒内按回车保留
  lumadesk edid ID FILE          导出外接屏 EDID 到新文件
ID 可以是数字、UUID 或 main。输入源切换可能需要显示器实体键才能切回。
仅针对命令行和预览，可设置 LUMADESK_LANGUAGE=en 或 LUMADESK_LANGUAGE=zh-Hans 临时指定语言。";
const USAGE_EN: &str = "LumaDesk · Display controls for macOS
  lumadesk                       Open the main window
  lumadesk --menu                Open the menu bar panel
  lumadesk --arrange             Open display arrangement and mirroring settings
  lumadesk --settings            Open settings
  lumadesk --sleep-timer         Open the Mac sleep timer
  lumadesk --awake               Open the panel and keep displays awake
  lumadesk list [--json]         List connected displays
  lumadesk modes ID              List all modes, including HiDPI and refresh rates
  lumadesk get ID                Read hardware settings including brightness and volume
  lumadesk profiles ID           List available color profiles and the current assignment
  lumadesk set ID KEY VALUE      brightness / contrast / volume (0–100)
                                 mute (1 to mute, 2 to unmute)
                                 input (15/16 DP, 17/18 HDMI, 27 USB-C) requires --confirm
  lumadesk mode ID MODE          Preview a mode. Press Return within 15 seconds to keep it.
  lumadesk edid ID FILE          Export an external display's EDID to a new file
ID accepts a number, a UUID or main. You may need the monitor's buttons to switch inputs back.
Set LUMADESK_LANGUAGE=en or LUMADESK_LANGUAGE=zh-Hans to override the language for CLI commands and previews only.";

fn dimensions(m: &display::Mode) -> String {
    let hz = if m.hz > 0. {
        format!("{} Hz", (m.hz * 1000.).round() / 1000.)
    } else {
        tr("自动刷新率", "Automatic refresh rate").into()
    };
    let dpi = if m.pixel_width > m.width {
        " HiDPI"
    } else {
        ""
    };
    format!(
        "{} × {}{}  ({} × {})  {}",
        m.width, m.height, dpi, m.pixel_width, m.pixel_height, hz
    )
}
pub fn run(args: &[String]) -> Result<(), String> {
    let usage = tr(USAGE_ZH, USAGE_EN);
    let a = args.iter().map(String::as_str).collect::<Vec<_>>();
    if matches!(&a[..], ["help" | "--help" | "-h"]) {
        println!("{usage}");
        return Ok(());
    }
    if matches!(&a[..], ["--version" | "-V"]) {
        println!("LumaDesk {}", env!("CARGO_PKG_VERSION"));
        return Ok(());
    }
    let screens = display::list()?;
    if a == ["list", "--json"] {
        let items: Vec<Value> = screens.iter().map(|d| engine::device(d, false)).collect();
        println!("{}", json!(items));
        return Ok(());
    }
    if a == ["list"] {
        for d in screens {
            println!(
                "{}  {}{}  {}  ({}, {})",
                d.id,
                d.name,
                if d.main {
                    tr(" [主屏]", " [main]")
                } else {
                    ""
                },
                dimensions(&d.current),
                d.x,
                d.y
            );
        }
        return Ok(());
    }
    let key = a.get(1).ok_or(usage)?;
    let d = screens
        .iter()
        .find(|d| (*key == "main" && d.main) || **key == d.id.to_string() || **key == d.uuid)
        .ok_or(tr(
            "未找到对应的在线显示器，请用 list 检查 ID",
            "No connected display matches that ID. Run lumadesk list to check.",
        ))?;
    match &a[..] {
        ["modes", _] => {
            for m in &d.modes {
                println!(
                    "{}{:>6}   {}",
                    if m.id == d.current.id { "*" } else { " " },
                    m.id,
                    dimensions(m)
                );
            }
        }
        ["get", _] => println!("{}", controls::inspect(d)),
        ["profiles", _] => {
            let p = crate::profiles::list(d.id)?;
            println!("{}", json!({"current":p.current,"choices":p.choices}));
        }
        ["edid", _, path] => {
            let bytes = ddc::edid(d.id)?;
            let mut file = std::fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(path)
                .map_err(|e| e.to_string())?;
            file.write_all(&bytes).map_err(|e| e.to_string())?;
            println!(
                "{}",
                tr_format!("已导出 {} 字节", "Exported {} bytes", bytes.len())
            );
        }
        ["set", _, key, value] | ["set", _, key, value, "--confirm"] => {
            if *key == "input" && a.len() != 5 {
                return Err(tr(
                    "输入源切换可能导致画面中断，请在末尾追加 --confirm",
                    "Switching inputs may blank the display. Append --confirm to continue.",
                )
                .into());
            }
            controls::set(
                d,
                key,
                value
                    .parse()
                    .map_err(|_| tr("请输入非负整数", "Enter a nonnegative integer"))?,
            )?;
            println!("{} {key} = {value}", tr("已发送", "Sent"));
        }
        ["mode", _, mode] => {
            if !std::io::stdin().is_terminal() {
                return Err(tr(
                    "仅交互终端可试用分辨率",
                    "A display mode preview requires an interactive terminal",
                )
                .into());
            }
            let m = mode
                .parse::<u32>()
                .map_err(|_| tr("请输入模式 ID", "Enter a numeric mode ID"))?;
            if m == d.current.id {
                return Ok(());
            }
            engine::request(&json!({"op":"mode","id":d.id,"uuid":d.uuid,"mode":m}))?;
            println!("{}", tr("15 秒内按回车保留，其余输入或超时还原。", "Press Return within 15 seconds to keep this mode. Any other input or a timeout restores the previous mode."));
            let (tx, rx) = std::sync::mpsc::channel();
            std::thread::spawn(move || {
                let mut line = String::new();
                let ok = std::io::stdin().read_line(&mut line).is_ok() && line == "\n";
                let _ = tx.send(ok);
            });
            let keep = rx.recv_timeout(Duration::from_secs(15)).unwrap_or(false);
            let result = engine::request(&json!({"op":if keep {"confirm"} else {"revert"}}))?;
            if let Some(msg) = result["notice"].as_str() {
                println!("{msg}");
            }
        }
        _ => return Err(usage.into()),
    }
    Ok(())
}
