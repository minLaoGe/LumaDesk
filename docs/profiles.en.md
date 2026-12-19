# Switching ICC color profiles

[简体中文](profiles.md) · [English home](README.en.md)

Open **ICC 描述文件…** (ICC profiles) in the display's brightness and color panel. LumaDesk asks ColorSync for the display's [current profile](https://developer.apple.com/documentation/colorsync/colorsyncprofilecreatewithdisplayid%28_%3A%29). It matches the file URL against ColorSync's list of installed profiles to find the localized name. If there is no match, it tries to show the name stored in the profile itself.

The list includes only installed RGB display profiles that ColorSync has validated. If two profiles share a name, LumaDesk appends their filenames. If the labels are still identical, you cannot select those entries. Before applying a profile, LumaDesk refreshes the list and verifies the display's identity. It can only select installed profiles and cannot install files or accept custom file paths.

## What changes

The profile assignment affects color management for the current user on this Mac whenever they use that display. **The assignment persists after you quit LumaDesk.** The list may include profiles calibrated for other monitor models, so choose one suited to your display.

Choose **恢复系统默认关联** (restore the system default) to [remove the custom assignment and restore the factory profile registered with ColorSync](https://developer.apple.com/documentation/colorsync/colorsyncdevicesetcustomprofiles%28_%3A_%3A_%3A%29). This leaves all ICC files on disk. To return to a profile you previously assigned by hand, select it again.

## Read-only tests

The first command checks how LumaDesk handles duplicate names. The second reads the main display's profile settings and requires an active macOS desktop session. Both leave profile assignments unchanged.

```sh
cargo test profiles::tests
cargo test profiles::tests::list_only -- --ignored --nocapture
```
