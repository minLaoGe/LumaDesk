<p align="center">
  <img src="icon.png" width="104" height="104" alt="LumaDesk app icon">
</p>

<h1 align="center">LumaDesk</h1>

<p align="center"><a href="../README.md">简体中文</a>　·　<strong>English</strong></p>

<p align="center">Adjust brightness, arrange displays, and switch between extended and mirrored desktops from the Mac menu bar.</p>
<p align="center"><strong>Apple Silicon · macOS 14 or later · Simplified Chinese interface</strong></p>
<p align="center">
  <a href="https://github.com/minLaoGe/LumaDesk/releases/latest/download/LumaDesk-macOS-arm64.zip"><strong>Download for Mac</strong></a> ·
  <a href="https://github.com/minLaoGe/LumaDesk/releases/latest">Release notes</a> ·
  <a href="guide.en.md">User guide</a> ·
  <a href="development.en.md">CLI and build guide</a>
</p>

<p align="center">
  <img src="menu.png" width="27%" alt="Menu bar controls for individual displays, with brightness and resolution sliders">
  <img src="arrange.png" width="70%" alt="Display arrangement with the built-in screen to the left of the main external display">
</p>

## Install

1. Download **LumaDesk-macOS-arm64.zip** from [GitHub Releases](https://github.com/minLaoGe/LumaDesk/releases/latest). The app runs on Apple silicon Macs without Rust or Node.js installed.
2. Unzip the archive and drag `LumaDesk.app` into Applications. If you are upgrading, quit the previous version before replacing it.
3. Open LumaDesk and click the display icon in the menu bar. Closing the main window leaves the menu bar controls available. Press ⌘Q to quit the app.

> **First launch** · This build has an ad hoc signature and has not been notarized by Apple. If macOS cannot verify the developer, check the download source and review [Apple’s security guidance](https://support.apple.com/guide/mac-help/mh40616/mac). You can also [build the app from source](development.en.md#build-and-verify).

<details>
<summary>How do I verify the download?</summary>

Download [SHA256SUMS.txt](https://github.com/minLaoGe/LumaDesk/releases/latest/download/SHA256SUMS.txt) from the same release. Keep both files in Downloads with their original names. Open Terminal and run these commands.

```sh
cd ~/Downloads
shasum -a 256 -c SHA256SUMS.txt
```

The result `LumaDesk-macOS-arm64.zip: OK` confirms that the file matches the published checksum. This check does not authenticate the developer.

</details>

## Everyday controls

The app displays Chinese labels. This guide pairs each action with the label to look for.

| Task | What to do |
| --- | --- |
| Adjust one display | Click its name to reveal the brightness and resolution sliders. Click the arrow below them for volume and contrast on supported monitors. |
| Set the main display | Click **互换** (Swap) in the main window, or expand a secondary display’s controls and choose **设为主屏幕** (Make main). An `M` badge marks the main display. |
| Temporarily disable a display | Click the switch beside a secondary display. Click it again to restore output. To disable the main display, first choose another as the main display. |
| Match the physical layout | Open **工具 → 移动显示器** (Tools → Move displays). Drag the tiles into position. Edges snap together on release. Press Esc during a drag to cancel it. After dropping a tile, click **撤销移动** (Undo move) to restore the previous layout. |
| Present the same picture on two screens | Under **工具 → 扩展与镜像** (Tools → Extend and mirror), choose **复制（镜像）** (Mirror). Choose **扩展** (Extend) to return to separate desktop areas. |
| Try HiDPI or a different refresh rate | Choose a macOS mode under **分辨率与刷新率** (Resolution and refresh rate). The change takes effect immediately. Confirm within 15 seconds or LumaDesk will try to restore the previous mode. |
| Keep the displays awake | Turn on **保持屏幕常亮** (Keep displays awake). Turn it off or quit to release the request. System sleep preferences stay unchanged. |

Right-click the menu bar icon for shortcuts or Option-click for settings. With global shortcuts enabled, press ⌃⌥↑ or ⌃⌥↓ for brightness and ⌃⌥← or ⌃⌥→ for volume on supported external displays. Each press changes the value by five percentage points on the last display selected in the main window.

<details>
<summary>See the dark menu, display layout, and HiDPI controls</summary>

<p align="center">
  <img src="mock-menu-dark.png" width="31%" alt="Volume and contrast sliders in dark mode">
  <img src="mock-menu-map.png" width="31%" alt="Drag displays inside the menu bar panel">
</p>

![Brightness, contrast, and color presets](panel.png)

![HiDPI modes, refresh rates, and favorites](mock-modes.png)

[Color temperature and RGB](mock-light.png) · [Full layout editor](mock-arrange.png) · [Restore a secondary display](mock-restore.png)

Some screenshots use simulated displays. Available controls depend on your hardware.

</details>

## Compatibility and recovery

- **External brightness or volume is unavailable.** Check whether DDC/CI is enabled on the monitor. Cables, docks, and adapters can block these commands. Try a direct connection or use software dimming. Before switching inputs, make sure you can switch back with the monitor’s physical buttons. [Hardware controls](ddc.en.md)
- **A secondary display has not returned.** The switch controls macOS video output. The monitor determines its own standby behavior. Click **重新检测显示器** (Detect displays), then use the same switch or **恢复副屏** (Restore secondary display) in the sidebar. LumaDesk also tries to restore disabled displays on normal quit. Switch mirrored displays back to extended mode first. [Recovery steps and limitations](display.en.md#secondary-display-switch)
- **Hardware and OS support.** Built-in backlight control, DDC, virtual displays, and the secondary display switch use some private macOS interfaces. OS updates can affect compatibility. Physical displays use only modes macOS reports. There is no Intel build.
- **What has been tested.** Hardware reads, menu bar controls, and keeping displays awake have been checked on Apple silicon. Tests for main display changes, layout, mirroring, and disabling a secondary display stage and cancel system changes. Automated tests simulate disconnecting and restoring a display. Actual sleep, wake, and hardware writes still need verification on each setup.

## Local data and feedback

LumaDesk bundles its interface assets. Picture in Picture starts a local preview only after you select a screen or window. Closing the preview ends capture. The app saves no video and captures no audio. Color presets, favorite modes, and recovery records live in `~/Library/Application Support/LumaDesk/`. ICC profile associations and monitor hardware settings may persist after you quit.

When [reporting a problem](https://github.com/minLaoGe/LumaDesk/issues/new/choose), include your macOS version, Mac chip, display model, connection path, and steps to reproduce. Keep serial numbers, UUIDs, raw EDID data, and `suspended.json` private.

## Development and references

Rust handles display control. AppKit provides native windows and the menu bar, and WebKit renders the local interface. The design draws on [BetterDisplay’s public interface](https://betterdisplay.pro/guide/interface-reference/app-menu/). LumaDesk runs independently and has no affiliation with the BetterDisplay team.

[Build, CLI, and tests](development.en.md) · [Multiple displays and modes](display.en.md) · [DDC/CI and EDID](ddc.en.md) · [Color adjustments](color.en.md) · [ICC profiles](profiles.en.md)
