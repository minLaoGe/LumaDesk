<p align="center">
  <img src="docs/icon.png" width="104" height="104" alt="LumaDesk 应用图标">
</p>

<h1 align="center">LumaDesk</h1>

<p align="center"><strong>简体中文</strong>　·　<a href="docs/README.en.md">English</a></p>

<p align="center">
  在 Mac 菜单栏调节亮度、拖动排列屏幕、切换扩展与镜像。<br>
  Adjust brightness, arrange displays, and switch between extended and mirrored desktops from the Mac menu bar.
</p>
<p align="center">
  <strong>Apple Silicon · macOS 14+ · 简体中文 / English</strong>
</p>
<p align="center">
  <a href="https://github.com/minLaoGe/LumaDesk/releases/latest/download/LumaDesk-macOS-arm64.zip"><strong>下载 Mac 版 / Download for Mac</strong></a>　·　
  <a href="https://github.com/minLaoGe/LumaDesk/releases/latest">版本说明 / Release notes</a>
</p>
<p align="center">
  <a href="docs/guide.md">使用手册</a>　·　
  <a href="docs/guide.en.md">User guide</a>　·　
  <a href="docs/development.md">命令行与构建</a>　·　
  <a href="docs/development.en.md">CLI and build guide</a>
</p>

<p align="center">
  <img src="docs/menu.png" width="27%" alt="菜单栏按显示器分组，提供亮度与分辨率滑块、开关和工具">
  <img src="docs/arrange.png" width="70%" alt="屏幕排列窗口，内建显示器位于外接主屏左侧">
</p>

## 安装

1. 从 [GitHub Releases](https://github.com/minLaoGe/LumaDesk/releases/latest) 下载 **LumaDesk-macOS-arm64.zip**。安装包适用于 Apple 芯片 Mac，无需安装 Rust 或 Node.js。
2. 解压，把 `LumaDesk.app` 拖到“应用程序”文件夹。升级时先退出旧版，再替换原应用。
3. 双击打开，点菜单栏的显示器图标。关闭主窗口后仍可使用菜单栏，按 ⌘Q 完全退出。

**切换语言**　从 v0.7.0 起，LumaDesk 支持简体中文和英文，默认跟随系统。按 **⌘,** 打开设置，在顶部的 **Language / 语言** 选择 **跟随系统**、**简体中文** 或 **English**。选择立即生效，下次启动时保留。系统对话框和硬件设备名称保留原语言。[查看设置界面](docs/guide.md#界面语言)

> **首次打开**　当前版本使用本地临时签名，未经 Apple 公证。macOS 可能提示无法验证开发者。请先确认下载来源，阅读 [Apple 安全提示](https://support.apple.com/zh-cn/guide/mac-help/mh40616/mac)，也可以选择[从源码构建](docs/development.md#构建与验证)。

<details>
<summary>如何核对下载文件的 SHA-256？</summary>

从同一个版本下载 [SHA256SUMS.txt](https://github.com/minLaoGe/LumaDesk/releases/latest/download/SHA256SUMS.txt)，和未改名的安装包放在“下载”文件夹。在终端运行以下命令。

```sh
cd ~/Downloads
shasum -a 256 -c SHA256SUMS.txt
```

显示 `LumaDesk-macOS-arm64.zip: OK` 表示压缩包与该版本的校验值一致。校验值不提供开发者身份认证。

</details>

## 日常使用

| 想做什么 | 操作 |
| --- | --- |
| 调节一块屏幕 | 点击屏幕名称展开亮度和分辨率。点击滑块下方的箭头，可调节兼容外屏的音量和对比度。 |
| 换主屏 | 主窗口顶部点 **互换**，或在副屏的更多选项中点 **设为主屏幕**。菜单中的 `M` 标记当前主屏。 |
| 暂时关闭显示器 | 点菜单栏中屏幕名称右侧的开关，再点一次恢复。带 `M` 的是主屏，请核对接替它的屏幕并点 **切换并关闭**。 |
| 调整鼠标跨屏方向 | 打开 **工具 → 移动显示器**，把图块拖到实际摆放的位置，松手贴边。按 Esc 取消，移动后可以撤销。 |
| 演示同一画面 | 在 **工具 → 扩展与镜像** 选择 **复制（镜像）**。选 **扩展** 恢复独立桌面。 |
| 试用 HiDPI 或刷新率 | 在 **分辨率与刷新率** 选择系统提供的模式。试用立即生效，15 秒内未确认会尝试还原。 |
| 临时保持屏幕常亮 | 在工具区打开 **保持屏幕常亮**。关闭开关或退出应用后释放，不改变系统休眠偏好。 |
| 让 Mac 定时睡眠 | 在菜单栏 **工具 → 睡眠定时** 点预设，立即开始倒计时。在主窗口按 **⌘2** 可自定义时长、指定日期和时间或设为每天重复。关闭窗口后请保持 LumaDesk 运行。[睡眠定时指南](docs/guide.md#睡眠定时) |

右键点击菜单栏图标打开快捷菜单，按住 ⌥ 点击进入设置。启用全局快捷键后，⌃⌥↑ 和 ⌃⌥↓ 调节亮度，⌃⌥← 和 ⌃⌥→ 调节兼容外屏的音量，每次调整 5 个百分点。快捷键作用于主窗口最近选中的显示器。

<details>
<summary>查看更多界面，包括深色菜单、多屏排列和 HiDPI 模式</summary>

<p align="center">
  <img src="docs/mock-menu-dark.png" width="31%" alt="深色菜单的音量和对比度滑块">
  <img src="docs/mock-menu-map.png" width="31%" alt="菜单栏内拖动显示器">
</p>

![亮度、对比度与色彩预设](docs/panel.png)

![HiDPI 模式、刷新率与收藏](docs/mock-modes.png)

[色温和 RGB](docs/mock-light.png) · [完整排列页](docs/mock-arrange.png) · [恢复副屏](docs/mock-restore.png)

部分截图使用模拟设备。各显示器支持的选项以实际检测结果为准。

</details>

## 兼容性与恢复

- **外屏亮度或音量不可用**　检查显示器菜单中的 DDC/CI 开关。线缆、扩展坞和转接器都可能影响通信。可以尝试直连，或使用软件亮度。切换输入源前，先确认能用显示器实体按键切回。[硬件控制说明](docs/ddc.md)
- **副屏没有恢复**　开关控制 macOS 的视频输出，显示器是否进入待机由设备决定。先点“重新检测显示器”，再用原开关或侧栏的“恢复副屏”。正常退出时也会尝试恢复。镜像屏需要先切回扩展模式。[恢复步骤与限制](docs/display.md#副屏开关)
- **系统和设备差异**　内建背光、DDC、虚拟屏和副屏开关依赖部分非公开系统接口。系统升级可能影响可用性。实体屏只能使用 macOS 已列出的模式。当前没有 Intel 版本。
- **验证范围**　已在 Apple 芯片 Mac 上验证硬件参数读取、菜单栏和常亮功能。在外接主屏保持工作时，已通过安装版的菜单栏实际关闭并重新打开 MacBook 内建副屏，核对了主屏和桌面坐标。同一台 Mac 上也已通过菜单栏关闭外接主屏，再用独立窗口的“重新打开”恢复原主屏，核对两屏位置与分辨率。排列和镜像测试在提交前取消。不同显示器的待机、唤醒和硬件写入效果可能不同。

## 本地数据与反馈

界面资源随应用打包。画中画只在主动选择屏幕或窗口后开始本地预览，关闭预览窗即停止，不保存视频或采集音频。色彩预设、模式收藏和副屏恢复记录保存在 `~/Library/Application Support/LumaDesk/`。ICC 关联和显示器硬件设置可能在应用退出后保留。

[提交问题](https://github.com/minLaoGe/LumaDesk/issues/new/choose)时，请附上 macOS 版本、Mac 芯片、显示器型号、连接方式和复现步骤。请勿公开序列号、UUID、原始 EDID 或 `suspended.json`。

## 开发与参考

LumaDesk 的控制逻辑用 Rust 编写，原生窗口和菜单栏由 AppKit 提供，界面使用本地 WebKit。项目参考了 [BetterDisplay 的公开界面](https://betterdisplay.pro/guide/interface-reference/app-menu/)，独立实现，无需安装 BetterDisplay，与其团队没有隶属关系。

[编译、命令行与测试](docs/development.md) · [多屏与显示模式](docs/display.md) · [DDC/CI 与 EDID](docs/ddc.md) · [软件调色](docs/color.md) · [ICC 描述文件](docs/profiles.md)
