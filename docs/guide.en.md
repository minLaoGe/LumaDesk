# LumaDesk user guide

[简体中文](guide.md) · [English home](README.en.md) · [Command line and builds](development.en.md)

## Interface language

LumaDesk supports English and Simplified Chinese starting with v0.7.0. The language picker is labeled in both languages so you can find it even if the app opens in Chinese.

1. With LumaDesk active, press **⌘,** (Command–Comma) or Option-click the display icon in the menu bar to open Settings.
2. At the top of **Settings & Shortcuts**, open **Language / 语言** and choose **English** or **简体中文**. Choose **Follow System** (跟随系统) to restore the default.

The main window and menu bar update immediately. LumaDesk remembers your choice the next time you launch it. Dialogs provided by macOS and hardware device names retain their original language.

**Follow System** uses the first Chinese or English entry in your macOS preferred languages. Chinese selects the Simplified Chinese interface. If neither language is listed, LumaDesk uses English.

![Language picker at the top of Settings & Shortcuts](settings-en.png)

## Menu bar

The menu bar panel and the main window use the same display controls. The panel’s design draws on [BetterDisplay’s menu guide](https://betterdisplay.pro/guide/interface-reference/app-menu/).

- **Click the display icon** in the menu bar. The main display appears first with an **M** badge. Click a display name to expand or collapse its controls. The switch on the right turns video output to that display off or on.
- **Turn off the main display.** Click the switch next to the display marked **M**. Check which display will take over, or choose one if several are available. Click **Switch & Turn Off** to proceed, or press Esc to cancel. LumaDesk waits for the new main display to become active before disabling the original one. On the new main display, click **Turn Back On** in the small recovery window to reconnect the original display. Click **Keep Off** to dismiss the window. You can reconnect later from the menu bar or the sidebar.
- **Drag a slider** to adjust brightness or resolution. When you release the resolution slider, the main window opens so you can try the new mode. If you don’t confirm within 15 seconds, LumaDesk tries to restore the previous mode. Click the down arrow below the resolution slider for **Set as Main Display**, **Resolution & Refresh Rate**, and volume and contrast controls on supported displays.
- **Open Tools**. Choose **Move Displays** to drag display tiles within the panel or undo your last move. Choose **Extend or Mirror** to change how a secondary display shows the desktop. Click **…** at the bottom to enable **Global Shortcuts**, turn on **Sync Brightness**, or choose **Reconnect All Displays**. This last option tries to restore only the secondary displays that LumaDesk disabled and still has on record for this login session.
- **Right-click** the icon to open the shortcut menu.
- **Option-click** (⌥) the icon to go straight to Settings.

<img src="menu-handoff.en.png" width="282" alt="Menu bar confirmation to switch to the built-in display before turning off the external monitor">

## Main and secondary displays

The **Main** and **Secondary** controls stay at the top of the window. With two displays in extended mode, choose a display from either menu or click **Swap** to switch their roles. If you have several secondary displays, the **Secondary** menu simply selects which one to control.

Changes take effect immediately and preserve the displays’ positions relative to each other. The secondary display switch and menu bar update to reflect the new roles.

## Arrange, extend, and mirror displays

- **Arrange displays.** Choose **Arrangement** in the sidebar. Drag a tile to the left, right, top, or bottom of another display. Release to apply the change, or press Esc while dragging to cancel. Click **Undo Move** to restore the previous position. A white bar marks the main display. Dragging it preserves its role.
- **Extend** gives each display a different part of the desktop. The pointer crosses between displays where their edges meet on the map.
- **Mirror** shows the same content on the secondary display as on the source. The main display is the default source when you choose this mode. You can switch modes in the upper-right corner of the main panel or on the **Arrangement** page. Mirrored displays appear as a stack. Choose **Extend** to separate them again.

## Keep displays awake and control secondary displays

Both controls are available in the upper-right corner of the main panel, on the **Arrangement** page, and in the menu bar.

- **Keep Awake** prevents all displays from sleeping while the Mac is idle. In the menu bar panel, look for **Keep Displays Awake**. Turn it off or quit the app to release the request. Your system sleep preferences stay the same.
- **Secondary display switch.** The **Secondary** menu at the top of the window shows which display the switch controls. Click the green **Secondary on** switch to disable output, or the gray **Secondary off** switch to restore it. The change takes effect without a confirmation prompt. Windows may move to the main display. If an external monitor is your main display and your MacBook’s built-in display is secondary, the switch controls the built-in display. You can also turn off the external monitor directly from its own switch in the menu bar panel.
- **Multiple secondary displays.** Use the **Secondary** menu to choose which display to control. The others keep working. A disabled display stays selected, and you can also click **Reconnect** in the sidebar. Click the menu bar icon to see each display’s status. The checkmark in the right-click menu follows the main window’s selection. If only one display is available or mirroring prevents switching, look beside the switch for an explanation and **Rescan**. See [recovery steps and limitations](display.en.md#secondary-display-switch).

## Sleep timer

When the timer ends, LumaDesk asks macOS to put **your entire Mac to sleep**. You can close the main window, but keep LumaDesk running.

- **Quick countdown.** Open **Tools → Sleep timer** in the menu bar. Click **15 min**, **30 min**, **1 hr**, or **2 hr** to start immediately.
- **Custom countdown.** Click **Custom & scheduled sleep…** or press **⌘2** in the main window. Choose **Countdown**, enter a whole number of minutes from 1 to 1440, and click **Start countdown**.
- **Scheduled sleep.** Choose **One time** and set a future date and time, or choose **Daily** and set a local time. Check the preview and click **Schedule sleep**.

<p align="center">
  <img src="sleep-en.png" width="73%" alt="Sleep timer settings and sleep time preview in the main window">
  <img src="menu-sleep-active-en.png" width="23%" alt="Time remaining and Cancel timer in the menu bar">
</p>

Only one timer can run at a time. Click **Replace timer** in the main window to change it, or **Cancel timer** in either the main window or the menu bar to stop it. A reminder appears 30 seconds before sleep. For a daily timer, choose **Skip this time** to keep the schedule or **Cancel daily timer** to stop it.

You can leave **Keep Displays Awake** on. LumaDesk pauses it when the timer ends and tries to restore it when your Mac wakes. If LumaDesk isn’t running or your Mac is already asleep at the scheduled time, LumaDesk skips that occurrence. Daily timers resume at the next scheduled time.

## Brightness, color, and other tools

1. To adjust an external monitor’s backlight, start with **Hardware brightness**. The monitor, cable, and any adapters must support DDC/CI. If several display utilities use the same connection, requests may time out. Try **Software brightness** if hardware control is unavailable.
2. In **Resolution & Refresh**, filter by **HiDPI**, choose a refresh rate in the desired row, and click **Try**. LumaDesk remembers the previous mode and tries to restore it if you don’t confirm within 15 seconds. Click the star to save that combination of desktop resolution, rendering resolution, and refresh rate as a favorite.
3. In **Arrangement**, select a secondary display to align it using the direction buttons or enter coordinates. You can also change the main display or start and stop mirroring. Rearranging displays or creating a virtual display may move windows.
4. Turn on **Global shortcuts** in **Settings & Shortcuts**. Press ⌃⌥↑ or ⌃⌥↓ to change the selected display’s hardware brightness. Press ⌃⌥→ or ⌃⌥← to change the volume on a supported external display. Each press adjusts the value by 5 percentage points. Keep Awake, brightness sync, and global shortcuts are off by default and apply only while the app is running.
5. **Picture in Picture** opens the macOS picker so you can preview one display or window. Closing the preview stops capture. LumaDesk requests up to 60 frames per second and limits the longer side to 1920 pixels. The actual frame rate depends on macOS and how often the content changes. The preview stays on your Mac. LumaDesk captures no audio, saves no video, and sends no frames over the network. When previewing an entire display, move the floating window to another display to avoid showing the preview inside itself.
6. **New Virtual Display** in the sidebar creates a 60 Hz display at the desktop size you enter. With **HiDPI** enabled, LumaDesk doubles both the width and height for rendering. Removing the virtual display or quitting the app releases it. Virtual displays, the secondary display switch, built-in backlight control, and external DDC controls use some private macOS interfaces. System updates may affect their availability.

## How long settings last

| Control | What happens to the setting |
| --- | --- |
| Interface language | LumaDesk saves your choice in your macOS user preferences. The CLI reads it too. [Override the language for one command](development.en.md#command-line) |
| Sleep timer | Timers can only put your Mac to sleep while LumaDesk is running. Reopening the app restores unexpired timers and daily schedules. |
| Built-in backlight and external DDC controls | The hardware or macOS stores the setting. LumaDesk leaves it in place when you quit. Volume control requires compatible audio hardware. After an input change, you may need the monitor’s physical buttons to switch back. |
| Main display | The choice applies to the current login session. After you reconnect a display, LumaDesk shows the arrangement macOS reports. |
| Secondary display switch | Disables video output for the current login session. LumaDesk tries to restore it when you quit. Recovery records contain device identifiers and apply only to that session. |
| Software brightness, color temperature, and RGB | LumaDesk uses temporary gamma tables while running. It tries to restore the original tables on normal quit or when you click **Reset Colors**. It leaves tables changed by other tools alone. |
| ICC profiles | ColorSync stores the association for the current user. It persists after you quit. Restoring the system default removes the custom association. |
| Display modes and arrangement | Moving, extending, and mirroring displays takes effect immediately. Resolution and refresh rate also change as soon as you start a trial. Confirm within 15 seconds to keep the mode. If you cancel or the trial expires, LumaDesk tries to restore the previous mode. These settings apply to the current login session. Other software or reconnecting a display may change them. |
| Color presets and favorite modes | LumaDesk saves these in `~/Library/Application Support/LumaDesk/library.json`. You choose when to apply them. |
| EDID export | LumaDesk writes a file only when you choose to export it. The raw data may contain the monitor’s serial number. |

For more detail, see [hardware controls and EDID](ddc.en.md), [color temperature and backlight](color.en.md), [ICC profiles](profiles.en.md), and [display modes and arrangement](display.en.md).
