# 外接显示器 DDC/CI 与 EDID

[中文首页](../README.md) · [English](ddc.en.md)

本模块通过 macOS 的 IOKit 访问 Apple 芯片 Mac 的外接显示器。显示器、视频连接和转接设备都需要支持 DDC/CI。内建显示器使用另一套亮度接口。经由 DisplayLink、隔离 DDC 的扩展坞或部分 HDMI 转接器时，即使能看到画面，硬件控制也可能不可用。

## 支持的控制项

| 控制项 | MCCS VCP | 原始值 |
| --- | --- | --- |
| 亮度 | 0x10 | 0 至显示器返回的最大值 |
| 对比度 | 0x12 | 0 至显示器返回的最大值 |
| 音量 | 0x62 | 0 至显示器返回的最大值 |
| 静音 | 0x8D | 1 静音、2 取消静音 |
| 输入源 | 0x60 | 例如 15、16 对应 DP 1、2，17、18 对应 HDMI 1、2 |

支持情况取决于显示器固件。同一台显示器可能支持亮度调整，但无法调节音量。输入源编号可能因厂商而异。切换到无信号的接口会中断 Mac 上的画面，恢复时可能要使用显示器实体按钮。发送成功仅代表系统接收了命令，显示器可能忽略命令或对数值取整。

## 匹配与错误处理

每次调用都枚举外接的 DCPAVServiceProxy，通过 EDID 基础块的厂商、产品和数字序列号匹配当前 CoreGraphics 显示器，并检查连接有效性。如果一侧没有数字序列号，例如显示器只提供文本序列号，只有系统和 DDC 通道中各存在一台该型号的设备、且所有外接通道的标识均可读取，才按厂商和型号匹配。双方数字序列号不一致、未匹配或存在歧义时停止。内建面板和无对应服务的虚拟屏无法通过该模块写入。IOAVService 没有公开的稳定接口，系统升级后可能不可用。

先发送 Get VCP 查询，再读取并校验回复的长度、操作码、控制项、校验和与数值范围。无效回复会追加一次延迟重试。每个进程内的 DDC 请求串行执行。其他程序也可能使用同一通道，同时运行多个控制器可能造成超时。

EDID 优先从 IOAVService 缓存读取，缺少缓存时尝试从 DDC2B 的 0x50 地址读取。导出前检查基础块、扩展块数量和每块校验和。如果缓存不全，仅直接读取可由单字节偏移访问的前两个块。无法获得完整数据时报告错误。EDID 可能包含显示器序列号，分享导出文件前应留意。

## 参考

- [VESA DDC/CI 1.1 第 4.3、4.4 节](https://glenwing.github.io/docs/VESA-DDCCI-1.1.pdf#page=19) 规定请求、响应、校验和及时间间隔。
- [VESA MCCS 2.2a](https://files.lunar.fyi/mccs.pdf) 定义显示器控制项。
- [Apple 芯片 Mac 的 EDID 读取方法](https://notes.alinpanaitiu.com/Decoding%20monitor%20EDID%20on%20macOS) 说明 IOKit 的服务与数据接口。
- [m1ddc 的硬件兼容性说明和源码](https://github.com/waydabber/m1ddc) 提供 MCDP29xx HDMI 桥接地址与部分固件长度字节异常的参考。
- [MonitorControl 的 Apple 芯片通信实现](https://github.com/MonitorControl/MonitorControl/blob/main/MonitorControl/Support/Arm64DDC.swift) 提供 IOAVService 读偏移与等待时间的参考。
