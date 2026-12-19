# LumaDesk user guide

[简体中文](guide.md) · [English home](README.en.md) · [Command line and builds](development.en.md)

## Menu bar

The menu bar panel and the main window use the same display controls. The panel’s design draws on [BetterDisplay’s menu guide](https://betterdisplay.pro/guide/interface-reference/app-menu/). The app uses Simplified Chinese, so this guide includes the labels you’ll see on screen.

- **Click the display icon** in the menu bar. The main display appears first with an **M** badge. Click a display name to expand or collapse its controls. The switch on the right disables or restores video output to that secondary display. To turn off the main display, first make another display the main one.
- **Drag a slider** to adjust brightness or resolution. When you release the resolution slider, the main window opens so you can try the new mode. If you don’t confirm within 15 seconds, LumaDesk tries to restore the previous mode. Click the down arrow below the resolution slider for **Set as Main Display** (设为主屏幕), **Resolution and Refresh Rate** (分辨率与刷新率), and volume and contrast controls on supported displays.
- **Open Tools** (工具). Choose **Move Displays** (移动显示器) to drag display tiles within the panel or undo your last move. Choose **Extend and Mirror** (扩展与镜像) to change how a secondary display shows the desktop. Click **…** at the bottom to enable keyboard shortcuts, sync brightness, or choose **Connect All Displays** (连接所有显示器). This last option tries to restore only the secondary displays that LumaDesk disabled and still has on record for this login session.
- **Right-click** the icon to open the shortcut menu.
- **Option-click** (⌥) the icon to go straight to Settings (设置).

## Main and secondary displays

The **Main ⇄ Secondary** (主屏 ⇄ 副屏) controls stay at the top of the window. With two displays in extended mode, choose a display from either menu or click **Swap** (互换) to switch their roles. If you have several secondary displays, the **Secondary** (副屏) menu simply selects which one to control.

Changes take effect immediately and preserve the displays’ positions relative to each other. The secondary display switch and menu bar update to reflect the new roles.

## Arrange, extend, and mirror displays

- **Arrange displays.** Choose **Display Arrangement** (屏幕排列) in the sidebar. Drag a tile to the left, right, top, or bottom of another display. Release to apply the change, or press Esc while dragging to cancel. Click **Undo Move** (撤销移动) to restore the previous position. A white bar marks the main display. Dragging it preserves its role.
- **Extend Desktop** (扩展屏幕) gives each display a different part of the desktop. The pointer crosses between displays where their edges meet on the map.
- **复制（镜像）** (Duplicate or Mirror) shows the same content on the secondary display as on the source. The main display is the default source when you choose this mode. You can switch modes in the upper-right corner of the main panel or on the Display Arrangement page. Mirrored displays appear as a stack. Choose **Extend Desktop** to separate them again.

## Keep displays awake and control secondary displays

Both controls are available in the upper-right corner of the main panel, on the Display Arrangement page, and in the menu bar.

- **Keep Awake** (保持常亮 or 保持屏幕常亮) prevents all displays from sleeping while the Mac is idle. Turn it off or quit the app to release the request. Your system sleep preferences stay the same.
- **Secondary display switch.** The **Secondary** (副屏) menu at the top of the window shows which display the switch controls. Click the green **On** (副屏已开) switch to disable output, or the gray **Off** (副屏已关) switch to restore it. The change takes effect without a confirmation prompt. Windows may move to the main display. If an external monitor is your main display and your MacBook’s built-in display is secondary, the switch controls the built-in display. To turn off the external monitor, click **Swap** (互换) first.
- **Multiple secondary displays.** Use the **Secondary** menu to choose which display to control. The others keep working. A disabled display stays selected, and you can also reconnect it from the sidebar. Click the menu bar icon to see each display’s status. The **Secondary** checkmark in the right-click menu follows the main window’s selection. If only one display is available or mirroring prevents switching, look beside the switch for an explanation and **Detect Again** (重新检测). See [recovery steps and limitations](display.en.md#secondary-display-switch).

## Brightness, color, and other tools

1. To adjust an external monitor’s backlight, start with **Hardware Brightness** (硬件亮度). The monitor, cable, and any adapters must support DDC/CI. If several display utilities use the same connection, requests may time out. Try **Software Brightness** (软件亮度) if hardware control is unavailable.
2. In **Resolution and Refresh Rate** (分辨率与刷新率), filter by **HiDPI**, choose a refresh rate in the desired row, and click **Try** (试用). LumaDesk remembers the previous mode and tries to restore it if you don’t confirm within 15 seconds. Click the star to save that combination of desktop resolution, rendering resolution, and refresh rate as a favorite.
3. In **Display Arrangement** (屏幕排列), select a secondary display to align it using the direction buttons or enter coordinates. You can also change the main display or start and stop mirroring. Rearranging displays or creating a virtual display may move windows.
4. Enable global shortcuts in **Settings and Shortcuts** (设置与快捷键). Press ⌃⌥↑ or ⌃⌥↓ to change the selected display’s hardware brightness. Press ⌃⌥→ or ⌃⌥← to change the volume on a supported external display. Each press adjusts the value by 5 percentage points. Keep Awake, brightness sync, and global shortcuts are off by default and apply only while the app is running.
5. **Picture in Picture** (画中画) opens the macOS picker so you can preview one display or window. Closing the preview stops capture. LumaDesk requests up to 60 frames per second and limits the longer side to 1920 pixels. The actual frame rate depends on macOS and how often the content changes. The preview stays on your Mac. LumaDesk captures no audio, saves no video, and sends no frames over the network. When previewing an entire display, move the floating window to another display to avoid showing the preview inside itself.
6. **New Virtual Display** (新建虚拟屏) creates a 60 Hz display at the desktop size you enter. With **HiDPI** enabled, LumaDesk doubles both the width and height for rendering. Removing the virtual display or quitting the app releases it. Virtual displays, the secondary display switch, built-in backlight control, and external DDC controls use some private macOS interfaces. System updates may affect their availability.

## How long settings last

| Control | What happens to the setting |
| --- | --- |
| Built-in backlight and external DDC controls | The hardware or macOS stores the setting. LumaDesk leaves it in place when you quit. Volume control requires compatible audio hardware. After an input change, you may need the monitor’s physical buttons to switch back. |
| Main display | The choice applies to the current login session. After you reconnect a display, LumaDesk shows the arrangement macOS reports. |
| Secondary display switch | Disables video output for the current login session. LumaDesk tries to restore it when you quit. Recovery records contain device identifiers and apply only to that session. |
| Software brightness, color temperature, and RGB | LumaDesk uses temporary gamma tables while running. It tries to restore the original tables on normal quit or when you click **Restore Original Colors** (恢复原色). It leaves tables changed by other tools alone. |
| ICC profiles | ColorSync stores the association for the current user. It persists after you quit. Restoring the system default removes the custom association. |
| Display modes and arrangement | Moving, extending, and mirroring displays takes effect immediately. Resolution and refresh rate also change as soon as you start a trial. Confirm within 15 seconds to keep the mode. If you cancel or the trial expires, LumaDesk tries to restore the previous mode. These settings apply to the current login session. Other software or reconnecting a display may change them. |
| Color presets and favorite modes | LumaDesk saves these in `~/Library/Application Support/LumaDesk/library.json`. You choose when to apply them. |
| EDID export | LumaDesk writes a file only when you choose to export it. The raw data may contain the monitor’s serial number. |

For more detail, see [hardware controls and EDID](ddc.en.md), [color temperature and backlight](color.en.md), [ICC profiles](profiles.en.md), and [display modes and arrangement](display.en.md).
