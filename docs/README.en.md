# LumaDesk

Manage built-in and external displays from the macOS menu bar. LumaDesk runs on Apple silicon Macs with macOS 14 or later. The app interface is in Simplified Chinese.

[Download for Mac](https://github.com/minLaoGe/LumaDesk/releases/latest/download/LumaDesk-macOS-arm64.zip) · [Release notes](https://github.com/minLaoGe/LumaDesk/releases/latest) · [中文说明](../README.md)

<p align="center">
  <img src="menu.png" width="27%" alt="Per-display controls in the menu bar">
  <img src="arrange.png" width="70%" alt="Two displays arranged side by side">
</p>

## Install

Download `LumaDesk-macOS-arm64.zip` from the release page and move the extracted app into Applications. Quit any previous version first. To check the archive, download `SHA256SUMS.txt` from the same release and run `shasum -a 256 -c SHA256SUMS.txt` in the directory containing both files.

This build uses an ad hoc signature and has no Apple notarization. If macOS displays a warning, review [Apple’s security guidance](https://support.apple.com/guide/mac-help/mh40616/mac) before proceeding.

## Quick reference

| Control | How to use it |
| --- | --- |
| Menu bar | Click the display icon, then a display name to expand its controls. Right-click for shortcuts or Option-click for settings. |
| Brightness and volume | Drag the brightness slider. Expand the arrow below resolution to see volume and contrast on supported displays. External hardware controls require a working DDC/CI connection. |
| Main display | The main display has an M badge. Click **互换** in the main window to swap it with the selected secondary display. |
| Secondary display | The switch beside a secondary display disables or restores video output. The monitor controls its own standby behavior. Quit normally to request restoration. |
| Layout | Choose **工具 → 移动显示器** and drag the display tiles. Press Esc to cancel a drag. |
| Mirroring | Choose **工具 → 扩展与镜像** and select **复制（镜像）** to mirror or **扩展** to extend the desktop. |
| Resolution | Select a mode reported by macOS. Confirm changes within 15 seconds or the app will attempt to restore the previous mode. |
| Keep awake | Enable **保持屏幕常亮** to prevent idle display sleep while LumaDesk is running. |

Display switching, virtual displays and brightness control use some private macOS interfaces. Compatibility varies with the OS, monitor and adapter. Tests cover simulated disconnection and recovery and staged system changes that are cancelled before commit. Actual display sleep and restoration remain hardware-dependent.

## Build

Use a native arm64 terminal, Rust 1.71 or later, and Xcode Command Line Tools with the macOS 15.2 SDK or later. Run these commands from the project root.

```sh
cargo test --locked
./scripts/package.sh
```

Find the archive and checksum in `dist/`. The app uses Rust, AppKit and a local WebKit interface. Its design draws on [BetterDisplay’s public interface](https://betterdisplay.pro/guide/interface-reference/app-menu/). LumaDesk is an independent project.

When [reporting a problem](https://github.com/minLaoGe/LumaDesk/issues/new/choose), include the macOS version, chip, display model and connection type. Remove serial numbers and device identifiers. Keep raw EDID and `suspended.json` private.
