# 命令行与构建

[中文首页](../README.md) · [English](development.en.md) · [使用手册](guide.md)

## 命令行

下列示例假定你已将应用安装至 `~/Applications`。如果放在系统应用程序目录中，请将路径改成 `/Applications/LumaDesk.app/Contents/MacOS/lumadesk`。显示器可通过数字 ID、UUID 或 main 选择。重连后 ID 可能变化。

```sh
bin="$HOME/Applications/LumaDesk.app/Contents/MacOS/lumadesk"
"$bin" list
"$bin" list --json
"$bin" get main
"$bin" modes main
"$bin" profiles main
"$bin" --help
```

退出已有实例后，使用 `"$bin" --menu` 启动并展开菜单栏面板，使用 `"$bin" --arrange` 打开屏幕排列页，使用 `"$bin" --settings` 打开设置，或使用 `"$bin" --sleep-timer` 打开睡眠定时页。打开此页不会新建定时。追加 `--awake` 可在启动时申请保持屏幕常亮。

从 v0.7.0 起，命令行会读取应用的[界面语言](guide.md#界面语言)。设置顶部的 **Language / 语言** 提供跟随系统（`system`，默认）、简体中文（`zh-Hans`）和英文（`en`）。更改选择后，下次运行命令时会使用新语言。

要临时指定英文或简体中文，把 `LUMADESK_LANGUAGE=en` 或 `LUMADESK_LANGUAGE=zh-Hans` 写在命令前。这样只影响本次命令行输出或预览，不改动已保存的偏好，也不影响正常启动的图形界面。

```sh
LUMADESK_LANGUAGE=en "$bin" --help
LUMADESK_LANGUAGE=zh-Hans "$bin" --help
LUMADESK_LANGUAGE=en "$bin" --settings --preview /tmp/ld-settings-en.png
LUMADESK_LANGUAGE=zh-Hans "$bin" --settings --preview /tmp/ld-settings-zh.png
LUMADESK_LANGUAGE=en "$bin" --sleep-timer --preview /tmp/ld-sleep-en.png
```

需要写入时，`set ID brightness 50` 调至 50%，`mode ID MODE` 在交互式终端试用指定模式。切换输入源必须在命令末尾加 `--confirm`。命令行与图形界面是独立进程，避免同时向同一台显示器发送 DDC 请求。`edid ID FILE` 只创建新文件。

## 构建与验证

使用 Apple 芯片 Mac、Rust 1.71 或更新版本、包含 macOS 15.2 或更新 SDK 的 Xcode Command Line Tools。依赖由 Cargo.lock 锁定。打包脚本通过 Swift 绘制应用图标，构建后运行不需要 Rust、Node 或额外运行时。在项目根目录运行下面的命令。仅构建本地安装包时，可直接执行最后一行。

```sh
cargo fmt --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --locked
cargo test --locked -- --include-ignored
./scripts/package.sh
```

带 `--include-ignored` 的测试需要可用的图形会话。部分测试在缺少所需屏幕组合时会提前返回。包括实机枚举、亮度与 ColorSync 读取，以及在有副屏时分别暂存开关、主屏、位置及镜像配置并取消，不应用显示更改。

Cargo 的构建目录为 `target/Build.noindex/`，打包脚本生成 `dist/Build.noindex/LumaDesk.app`、`dist/LumaDesk-macOS-arm64.zip` 和 `dist/SHA256SUMS.txt`。构建目录和应用包所在目录使用 `.noindex` 后缀，减少 Spotlight 搜索中出现的重复应用。安装时建议将压缩包解压到个人应用程序目录 `~/Applications/`。

应用使用本地临时签名，未做 Apple 开发者公证。脚本先在临时目录验签，并将压缩包解包后再次严格验签。若项目位于云同步目录，文件服务可能给应用包补上 FinderInfo 属性。

## 界面回归测试

运行 `node scripts/layout-test.cjs` 测试边缘吸附和多屏连通性。界面回归另用 Node 20 或更新版本、Playwright 与本机 Chrome。使 `require('playwright')` 可用后分别运行 `node scripts/ui-test.cjs` 和 `node scripts/menu-test.cjs`。菜单栏测试包含中英文切换、辅助功能标签和明暗布局检查。隔离环境使用模拟的双屏数据，所有操作都留在测试环境。

用 `"$bin" --preview /tmp/ld-panel.png` 可在不改变设置的情况下将应用自己的控制面板渲染到新文件。加上前置参数 `--arrange` 可直接打开或预览排列页。用 `"$bin" --menu --preview /tmp/ld-menu.png` 可单独预览菜单。该预览根据本机显示器生成，使用示意背景和独立进程的默认常亮状态。

按 `scripts/menu-smoke.m` 文件开头的命令，可测试状态栏按钮、原生弹出框尺寸和设置跳转。测试使用真实 AppKit 和 WebKit，并用模拟显示器代替硬件。

睡眠定时测试使用独立的偏好设置和模拟时钟，最后通过主运行循环验证到点回调。测试程序没有链接系统睡眠函数。按 `scripts/menu-smoke.m` 文件开头的命令编译后，用 `--timer-test` 测试菜单栏、主窗口、30 秒提醒、取消和跳过本次。此测试只记录请求次数。

```sh
mkdir -p target/Build.noindex
xcrun clang -fobjc-arc -fblocks -Wall -Werror -mmacosx-version-min=14.0 scripts/test-sleep.m \
  native/sleep_timer.m -framework Foundation -o target/Build.noindex/test-sleep
target/Build.noindex/test-sleep
```

## 实现与边界

- `native/sleep_timer.m` 管理本地定时、唤醒和时钟调整。到点时由 `src/sleep.rs` 通过 [IOPMSleepSystem](https://developer.apple.com/documentation/iokit/1557121-iopmsleepsystem) 请求整机睡眠。预览模式不启动定时器。
- Rust 实现设备匹配、DDC/CI、显示配置、色彩计算、ICC、试用还原、持久化及命令行。代码位于 `src/`。
- Objective-C 连接 AppKit、菜单栏、全局快捷键、系统选择器和虚拟屏。界面位于 `ui/`，使用本地 WebKit，资源全部嵌入可执行文件，无本地 HTTP 服务。
- 虚拟屏创建参考 [Chromium 公开的 macOS 接口用法](https://chromium.googlesource.com/chromium/src/+/HEAD/ui/display/mac/test/virtual_display_util_mac.mm)。预览使用 [Apple ScreenCaptureKit](https://developer.apple.com/documentation/screencapturekit/capturing-screen-content-in-macos)。
