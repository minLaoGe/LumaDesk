# 切换 ICC 颜色描述文件

[中文首页](../README.md) · [English](profiles.en.md)

应用通过系统 ColorSync 读取显示器的[当前描述文件](https://developer.apple.com/documentation/colorsync/colorsyncprofilecreatewithdisplayid%28_%3A%29)。若该文件位于 ColorSync 已安装列表中，应用按文件 URL 匹配其本地化名称。没有匹配项时，仍会尝试显示当前文件自带的名称。

列表仅包含 ColorSync 已验证、类别为显示器、颜色空间为 RGB 的已安装文件。两个文件名称相同时，应用会附上文件名。若附上文件名仍无法区分，则不允许选择该项。每次应用前会重新查询列表并确认设备身份。应用不安装文件，也不接受自定义文件路径。

更改关联会影响当前用户在这台 Mac 上使用该显示器时的颜色管理，退出应用后仍会保留。其他型号显示器的校准文件也可能出现在列表中。应优先使用适合当前显示器的文件。恢复默认会[移除自定义关联并恢复 ColorSync 注册的出厂描述文件](https://developer.apple.com/documentation/colorsync/colorsyncdevicesetcustomprofiles%28_%3A_%3A_%3A%29)，不会删除任何 ICC 文件。若原先已手动指定过其他文件，想回到该设置时需重新选择它。

## 只读测试

第一条命令检查重名处理，第二条在活动的 macOS 图形桌面上读取主屏配置。两者均不修改颜色关联。

```sh
cargo test profiles::tests
cargo test profiles::tests::list_only -- --ignored --nocapture
```
