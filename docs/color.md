# 硬件亮度与软件调色

[中文首页](../README.md) · [English](color.en.md)

优先用硬件亮度调整屏幕背光。内建显示器通过 macOS 的 DisplayServices 调节，范围为 0% 到 100%。这个接口属于系统私有接口，系统升级后可能不可用。外接显示器使用 [DDC/CI](ddc.md)。硬件设置在退出后保留，系统自动亮度功能仍可继续调节。

如果外屏无法调节背光，或者最低硬件亮度仍然太亮，可以用软件调光。它会压缩画面输出范围，可能损失暗部细节。调色通过每台显示器的 CoreGraphics 伽马表实现。在 HDR 模式、虚拟显示器或其他软件同时管理色彩时，有些调节可能失效。

| 控件 | 应用允许范围 | 默认值 |
| --- | --- | --- |
| 软件亮度 | 10% 至 100% | 100% |
| 色温 | 2000 至 10000 K | 6500 K |
| 红、绿、蓝增益 | 各 20% 至 100% | 各 100% |

6500 K 保留显示器原有白点。暖色和冷色根据黑体轨迹估算，再相对默认白点计算各通道的衰减倍数。实际效果取决于面板和校色配置，不能当作测色仪的校准结果。

## 恢复与限制

每次调节都以开始调色时读取的原始表为基础。所有控件回到默认值或正常退出应用时，程序会尝试恢复此前修改过的显示器。显示器已更换、其他程序更改了色彩表时，程序会保留新设置。强制终止、断开连接或休眠可能阻止恢复。若遇到异常颜色，可以在 macOS 的显示器设置中重新选择原有的颜色描述文件。

## 验证

在终端进入项目目录后，可运行以下两项检查。第二项需要有活跃的图形会话，只读取屏幕伽马表和内建屏亮度。

```sh
cargo test color::tests
cargo test color::tests::inspect_online_displays_read_only -- --ignored --nocapture
```

实现参考了 [Filament 对 Krystek 近似算法的说明](https://google.github.io/filament/Filament.html) 和 [Hammerspoon 中 DisplayServices 的函数签名](https://github.com/Hammerspoon/hammerspoon/blob/master/extensions/brightness/libbrightness.m)。CoreGraphics 表格接口定义见本机 macOS SDK 的 `CoreGraphics.framework/Headers/CGDirectDisplay.h`。
