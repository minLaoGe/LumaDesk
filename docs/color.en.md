# Hardware brightness and software color adjustments

[简体中文](color.md) · [English home](README.en.md)

Start with **硬件亮度** (hardware brightness) to adjust the backlight. On the built-in display, LumaDesk uses macOS DisplayServices to set brightness from 0% to 100%. This private interface may become unavailable after a macOS update. External displays use [DDC/CI](ddc.en.md). Hardware settings persist after you quit LumaDesk. Automatic brightness in macOS can still adjust the backlight.

Use **软件亮度** (software brightness) if the external monitor's backlight control is unavailable or its lowest setting is still too bright. Software dimming compresses the output range and may reduce shadow detail. LumaDesk applies software adjustments through each display's CoreGraphics gamma table. Some adjustments may have no effect in HDR mode, on virtual displays or when another app manages color at the same time.

| Control | Range in LumaDesk | Default |
| --- | --- | --- |
| Software brightness (软件亮度) | 10% to 100% | 100% |
| Color temperature (色温) | 2,000 to 10,000 K | 6,500 K |
| Red, green and blue gain (RGB 通道增益) | 20% to 100% per channel | 100% per channel |

At 6,500 K, LumaDesk preserves the display's original white point. For warmer or cooler settings, it estimates the target white point along the blackbody locus and calculates how much to attenuate each channel relative to the default white point. Results depend on the panel and its color profile. These estimates cannot replace calibration with a colorimeter.

## Restoring colors

LumaDesk bases every adjustment on the original gamma table it read when you started adjusting that display. When you return all controls to their defaults or quit normally, the app tries to restore the original tables on the displays it changed. It leaves the current settings in place if you replaced a display or another app changed its gamma table.

Force-quitting, disconnecting a display or putting the Mac to sleep can interrupt restoration. If colors look wrong, reselect the original [color profile](profiles.en.md) in **System Settings → Displays**.

## Verification

Run these checks in Terminal from the project root. The second requires an active graphical session and only reads the displays' gamma tables and the built-in display's brightness.

```sh
cargo test color::tests
cargo test color::tests::inspect_online_displays_read_only -- --ignored --nocapture
```

The implementation draws on [Filament's explanation of the Krystek approximation](https://google.github.io/filament/Filament.html) and [Hammerspoon's DisplayServices function signatures](https://github.com/Hammerspoon/hammerspoon/blob/master/extensions/brightness/libbrightness.m). The macOS SDK defines the CoreGraphics gamma table interfaces in `CoreGraphics.framework/Headers/CGDirectDisplay.h`.
