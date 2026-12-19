# DDC/CI and EDID for external displays

[简体中文](ddc.md) · [English home](README.en.md)

LumaDesk uses IOKit to communicate with external displays on Apple silicon Macs. The monitor, video connection and any adapters must all support DDC/CI. DisplayLink, docks that block DDC and some HDMI adapters can carry video even when hardware controls are unavailable. The built-in display uses a [separate brightness interface](color.en.md).

## Supported controls

| Control | MCCS VCP code | Raw values |
| --- | --- | --- |
| Brightness (硬件亮度) | 0x10 | 0 to the maximum reported by the monitor |
| Contrast (对比度) | 0x12 | 0 to the maximum reported by the monitor |
| Volume (硬件音量) | 0x62 | 0 to the maximum reported by the monitor |
| Mute (静音) | 0x8D | 1 to mute, 2 to unmute |
| Video input (视频输入源) | 0x60 | Commonly 15 and 16 for DisplayPort 1 and 2, 17 and 18 for HDMI 1 and 2 |

Monitor firmware determines which controls work. A display may support brightness adjustments but offer no volume control. A successful send means macOS accepted the command. The monitor may still ignore it or round the value.

Input codes vary by manufacturer. **Switching to an input with no signal can leave the display blank.** You may need to use the monitor's physical buttons to switch back to your Mac.

## Display matching and error handling

For each request, LumaDesk enumerates the external `DCPAVServiceProxy` services. It matches the manufacturer ID, product code and numeric serial number in the EDID base block to the selected CoreGraphics display, then checks that the connection is still valid.

If either side lacks a numeric serial number, for example when the monitor supplies only a text serial number, LumaDesk can match by manufacturer and model alone. This requires exactly one display of that model in CoreGraphics, exactly one matching DDC channel and readable identifiers on every external channel. LumaDesk stops if the numeric serial numbers conflict, no match exists or more than one match is possible.

This module cannot write to the built-in panel or to virtual displays without a matching service. `IOAVService` has no stable public API and may become unavailable after a macOS update.

LumaDesk sends a Get VCP request and checks the reply's length, opcode, feature code, checksum and value range. If the reply is invalid, it waits and retries once. Each process handles DDC requests one at a time. Other apps can use the same channel, so running several display controllers at once may cause timeouts.

## EDID export

LumaDesk first checks the `IOAVService` cache for the display's Extended Display Identification Data (EDID). If the cache is unavailable, it tries to read from DDC2B address `0x50`. When cached data is incomplete, direct reads are limited to the first two blocks, which a single-byte offset can address.

Before export, LumaDesk checks the base block, the advertised number of extension blocks and the checksum of each block. It reports an error if it cannot obtain the complete data.

**Check the file before sharing it.** EDID may include the monitor's serial number.

## References

- [VESA DDC/CI 1.1, sections 4.3 and 4.4](https://glenwing.github.io/docs/VESA-DDCCI-1.1.pdf#page=19) specifies requests, replies, checksums and timing.
- [VESA MCCS 2.2a](https://files.lunar.fyi/mccs.pdf) defines monitor controls.
- [Decoding monitor EDID on macOS](https://notes.alinpanaitiu.com/Decoding%20monitor%20EDID%20on%20macOS) describes the IOKit services and data interfaces on Apple silicon.
- [m1ddc's compatibility notes and source code](https://github.com/waydabber/m1ddc) cover the MCDP29xx HDMI bridge address and an incorrect length byte returned by some firmware versions.
- [MonitorControl's Apple silicon implementation](https://github.com/MonitorControl/MonitorControl/blob/main/MonitorControl/Support/Arm64DDC.swift) provides a reference for `IOAVService` read offsets and wait times.
