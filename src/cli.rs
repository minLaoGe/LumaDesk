use crate::{controls, ddc, display, engine};
use serde_json::{json, Value};
use std::io::{IsTerminal, Write};
use std::time::Duration;

const USAGE: &str = "LumaDesk · macOS 显示器控制
  lumadesk                       打开图形界面
  lumadesk --menu                展开菜单栏的显示器面板
  lumadesk --arrange             打开屏幕排列和扩展、镜像设置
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
ID 可以是数字、UUID 或 main。输入源切换可能需要显示器实体键才能切回。";
fn dimensions(m: &display::Mode) -> String {
    let hz = if m.hz > 0. {
        format!("{} Hz", (m.hz * 1000.).round() / 1000.)
    } else {
        "自动刷新率".into()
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
    let a = args.iter().map(String::as_str).collect::<Vec<_>>();
    if matches!(&a[..], ["help" | "--help" | "-h"]) {
        println!("{USAGE}");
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
                if d.main { " [主屏]" } else { "" },
                dimensions(&d.current),
                d.x,
                d.y
            );
        }
        return Ok(());
    }
    let key = a.get(1).ok_or(USAGE)?;
    let d = screens
        .iter()
        .find(|d| (*key == "main" && d.main) || **key == d.id.to_string() || **key == d.uuid)
        .ok_or("未找到对应的在线显示器，请用 list 检查 ID")?;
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
            println!("已导出 {} 字节", bytes.len());
        }
        ["set", _, key, value] | ["set", _, key, value, "--confirm"] => {
            if *key == "input" && a.len() != 5 {
                return Err("输入源切换可能导致画面中断，请在末尾追加 --confirm".into());
            }
            controls::set(d, key, value.parse().map_err(|_| "请输入非负整数")?)?;
            println!("已发送 {} = {}", key, value);
        }
        ["mode", _, mode] => {
            if !std::io::stdin().is_terminal() {
                return Err("仅交互终端可试用分辨率".into());
            }
            let m = mode.parse::<u32>().map_err(|_| "请输入模式 ID")?;
            if m == d.current.id {
                return Ok(());
            }
            engine::request(&json!({"op":"mode","id":d.id,"uuid":d.uuid,"mode":m}))?;
            println!("15 秒内按回车保留，其余输入或超时还原。");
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
        _ => return Err(USAGE.into()),
    }
    Ok(())
}
