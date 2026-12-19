# Display modes and arrangement

[简体中文](display.md) · [English home](README.en.md)

## Identify displays

Run `lumadesk list` to see all online displays, with the main display first. Run `lumadesk modes main` to list the main display’s modes without changing them. An asterisk marks the current mode.

LumaDesk gets the display UUID from CoreGraphics and looks up the display name through [ColorSync](https://developer.apple.com/documentation/colorsync/colorsyncdevicecopydeviceinfo%28_%3A_%3A%29). If the name is missing, the built-in display appears as **Built-in Display** (内建显示器). Other displays appear as **Display** (显示器) followed by a number. If the UUID is unavailable, LumaDesk uses a temporary identifier such as `cg-2` and disables some operations. Check the display and mode IDs again after reconnecting a display or changing docks.

The resolution in the list is the logical desktop size in points. The numbers in parentheses give the rendering resolution in pixels. With scaling, that resolution can differ from the panel’s physical resolution. In the graphical interface, **HiDPI** means that the rendering dimensions in pixels exceed the desktop dimensions in points on both axes. When macOS reports no fixed refresh rate, LumaDesk shows **Automatic Refresh Rate** (自动刷新率).

Mode IDs come from I/O Kit. Zero can be a valid ID. LumaDesk lists the current mode and the modes macOS makes available for desktop use. It doesn’t add custom timings to physical displays.

## Try a mode and restore the previous one

Changing the resolution or refresh rate starts a 15-second trial. The change takes effect immediately using a [configuration scoped to the running app](https://developer.apple.com/documentation/coregraphics/cgconfigureoption/forapponly). Click **Keep** (保留) to apply the mode again for the [current login session](https://developer.apple.com/documentation/coregraphics/cgconfigureoption/forsession).

If you click **Restore Now** (立即还原) or let the trial expire, LumaDesk checks the display’s identity and current mode before trying to restore the previous mode. This helps preserve any changes another app made during the trial. If switching fails, quit any app with exclusive full-screen access, refresh the list, and try again.

## Main and secondary displays

Choose a display from the **Main** (主屏) or **Secondary** (副屏) menu at the top of the window, or click **Swap** (互换) between them. For example, if your external monitor is the main display, click **Swap** to make the built-in display the main one. The secondary display switch now controls the external monitor. Click **Swap** again to switch back. Before swapping, turn any disabled display back on and stop mirroring on the displays involved.

If you have several secondary displays, the **Secondary** menu selects the display you want to control. The main display stays the same until you change it. **Swap** exchanges the roles of the main display and the selected secondary display only. The displays keep their positions relative to each other, though macOS may move windows.

LumaDesk rechecks display identities and the layout before applying the change. It then checks the main display’s ID and UUID as reported by macOS. If the main display didn’t change, look at the top of the window for an explanation and **Detect Again** (重新检测).

## Drag displays into place

Open **Display Arrangement** (屏幕排列) in the sidebar. In extended mode, drag any display tile. You can preview the layout as you drag. Release the tile to apply the change once. Tiles snap to nearby edges, with guides for aligning their tops, bottoms, and centers.

The white bar marks the main display. When you move it, its new position becomes the desktop origin and the other displays’ coordinates shift accordingly. For a secondary display, you can also use the direction buttons or enter coordinates.

- Press Esc during a drag or return the tile to its starting point before releasing it to cancel. After a move, click **Undo Move** (撤销移动) to restore the previous layout. Reconnecting a display or changing the arrangement in another app invalidates the previous undo action.
- While dragging, only the preview changes. On release, LumaDesk checks each display’s identity, position, size, main display status, and mirroring relationships. It reads back the actual coordinates after applying the layout. If macOS adjusts a position, the app shows the resulting layout and a message.
- LumaDesk uses [CGConfigureDisplayOrigin](https://developer.apple.com/documentation/coregraphics/cgconfiguredisplayorigin%28_%3A_%3A_%3A_%3A%29) to stage display positions for the current login session.

## Extend or mirror the desktop

Choose a mode in the upper-right corner of the main panel or on the **Display Arrangement** (屏幕排列) page. **Extend Desktop** (扩展屏幕) gives each display its own area of the desktop. **复制（镜像）** (Duplicate or Mirror) shows the main display’s content on the secondary display by default. macOS may adjust the resolution and move windows. Mirrored displays share one position on the map. Switch back to extended mode to drag them separately.

With several displays, select the target secondary display at the top of the window. On the arrangement page, choose a **Mirror Source** (镜像源), then click **复制（镜像）**. To stop mirroring, select the display showing the copy and click **Extend Desktop**.

LumaDesk uses [CGConfigureDisplayMirrorOfDisplay](https://developer.apple.com/documentation/coregraphics/cgconfiguredisplaymirrorofdisplay%28_%3A_%3A_%3A%29) to apply the change. Because [mirroring onto a virtual display can cause compatibility problems](https://github.com/SamuelRioTz/SimpleDisplay#how-it-works), virtual displays can only extend the desktop or serve as the mirror source.

## Working with multiple displays

- The origin is the upper-left corner of the main display. Positive X points right and positive Y points down. When you move a secondary display, macOS may automatically remove gaps or overlaps.
- Changing the main display shifts the coordinates of the entire desktop while preserving the relative positions of independent displays. Arrangement and mirroring settings apply to the current login session.
- Stop mirroring before moving a secondary display that shows a copy, making it the main display, or changing its mode independently. Changing the source display’s mode [may also change the modes of other displays in the mirror group](https://developer.apple.com/documentation/coregraphics/cgconfiguredisplaywithdisplaymode%28_%3A_%3A_%3A_%3A%29).

## Read-only checks

The first command tests simulated layouts. The second requires an active macOS desktop session. Neither applies a display configuration.

```sh
cargo test display::tests
cargo test display::tests::read_only_live_display_enumeration -- --ignored
```

When an independent secondary display is available, the following check stages the coordinates for a new main display, cancels the configuration, and verifies that the layout stayed the same.

```sh
cargo test display::tests::stage_main_and_cancel -- --ignored --nocapture
```

The Node.js tests use simulated layouts. The Rust check stages and cancels arrangement and mirroring changes separately. It requires exactly two independent displays, with an external monitor as the main display and the built-in display as the secondary one. If the setup doesn’t match, the check returns without staging the changes.

```sh
node scripts/layout-test.cjs
cargo test display::tests::stage_arrangement_and_mirror_then_cancel -- --ignored --nocapture
```

## Secondary display switch

The upper-right corner of the main panel and the **Display Arrangement** (屏幕排列) page share the same switch. The **Secondary** (副屏) menu at the top shows which display it controls. Click the green **On** (副屏已开) switch to disable output immediately. Click the gray **Off** (副屏已关) switch to restore it.

Click the menu bar icon to control each secondary display individually with the switch beside its name. The **Secondary** checkmark in the right-click menu follows the selection in the main window. LumaDesk locks the controls during a change to prevent duplicate requests.

Starting with v0.7.1, click the switch next to the main display (marked **M**) to see which display will take over. Choose **Switch & Turn Off**. LumaDesk makes the selected display the main one and verifies that it is working before disabling the previous main display. Both displays must be awake, physical, and independent. If no suitable display is available, click the dimmed switch to see why.

If the menu bar icon disappears, click **Turn Back On** in the recovery window on the new main display. **Keep Off** dismisses this window. Later, you can use the switch or the sidebar to restore output. If the replacement display is still the main display, LumaDesk tries to restore the original display as the main one. If you have selected another main display, LumaDesk preserves your selection. LumaDesk also tries to restore the original main display on normal quit.

Turning off a secondary display disables its video output for the current login session. The monitor decides whether to enter standby. LumaDesk sends no power-off command to the monitor. The switch protects the main display, the only physical display, displays in a mirror group, and virtual displays. Before proceeding, the app rechecks the target’s identity and role and verifies that a working physical main display will remain available.

After disabling output, LumaDesk checks repeatedly that the main display remains available and the secondary display goes offline. A brief interruption while macOS reconfigures the main display doesn’t immediately trigger a rollback. When restoring output, LumaDesk checks that the display is online, [available for drawing](https://developer.apple.com/documentation/coregraphics/cgdisplayisactive(_:)), awake, and reporting valid dimensions. The interface also refreshes the display list. If the system’s return code and the observed state disagree, the app uses the observed state. See [ScreenOff’s verification notes](https://github.com/zy0816/ScreenOff#how-it-works).

### Recovery and privacy

A disabled display can disappear from the public list of online displays. Before disabling it, LumaDesk saves its identifiers, model, serial number, and session information in `~/Library/Application Support/LumaDesk/suspended.json`. Recovery records apply only to the same boot and login session. When restoring a display, LumaDesk checks the available display connections again and stops if the identifiers conflict. **Keep this file private.** It contains hardware identifiers for your Mac and displays.

LumaDesk tries to restore the displays it disabled when you quit normally. It also tries to restore them if it finds no usable physical display at startup or after a connection change. macOS may restore a display on its own after waking or reconnecting. LumaDesk won’t automatically disable it again.

If a display stays offline, try reconnecting the external display cable or closing and reopening the laptop lid. If necessary, save your work, log out, and log back in. macOS may leave windows in different positions.

### Compatibility and checks

The switch dynamically loads the private SkyLight interfaces `CGSConfigureDisplayEnabled` and `CGSGetDisplayList`. A macOS update may affect availability. [MacDisplay’s compatibility notes](https://github.com/jjongkwann/MacDisplay#caveats) explain why offline displays need to be identified again. Run the following command for a read-only check of the interfaces on your Mac.

```sh
cargo test display::power::tests::live_api_and_session_read_only -- --ignored --nocapture
```

The next check stages separate disable and enable requests for each eligible secondary display. It calls `CGCancelDisplayConfiguration` to cancel both configurations and checks that the display remains online. If the output includes `0 secondary displays checked`, the test found no eligible secondary display. This test cannot establish whether the screen will actually go dark or light up again.

```sh
cargo test display::power::tests::live_stage_and_cancel -- --ignored --nocapture
```

## Verify Keep Awake

When the main display is awake, this optional check briefly requests that macOS prevent idle display sleep. It verifies that enabling **Keep Awake** (保持常亮) twice creates only one request, then releases it. Your system sleep timer stays unchanged.

```sh
mkdir -p target
xcrun clang -Wall -fobjc-arc -fblocks -mmacosx-version-min=14.0 scripts/test-awake.m -framework Carbon -framework AppKit -framework WebKit -framework IOKit -framework CoreGraphics -framework QuartzCore -o target/test_awake
target/test_awake
```
