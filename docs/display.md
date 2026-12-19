# 显示模式与多屏排列

[中文首页](../README.md) · [English](display.en.md)

## 识别显示器

`lumadesk list` 列出当前在线的显示器，主显示器排在第一位。`lumadesk modes main` 只读查询主显示器的模式，星号标出当前设置。程序从 CoreGraphics 获取 UUID，并通过 [ColorSync](https://developer.apple.com/documentation/colorsync/colorsyncdevicecopydeviceinfo%28_%3A_%3A%29) 查询名称。名称缺失时，内建屏显示为“内建显示器”，其他屏幕显示为“显示器”加编号。UUID 无法获取时使用临时标识 `cg-编号`，部分操作将不可用。拔插屏幕或更换扩展坞后，应重新查询显示器和模式编号。

列表中的分辨率表示桌面逻辑尺寸，括号内是渲染像素。使用缩放时，渲染像素可能与面板物理分辨率不同。图形界面的 HiDPI 标识意味着横纵两个方向的渲染像素都多于对应的桌面点数。系统没有提供固定刷新率时，应用显示“自动刷新率”。模式编号来自 I/O Kit，0 也可能是有效模式。只列出 macOS 可供桌面使用的模式和当前模式，不向实体显示器注入自定义时序。

## 试用与恢复

分辨率和刷新率切换先使用 [仅在应用运行期间生效的配置](https://developer.apple.com/documentation/coregraphics/cgconfigureoption/forapponly)。试用期为 15 秒。确认后，程序重新提交目标模式，让它在[本次登录期间生效](https://developer.apple.com/documentation/coregraphics/cgconfigureoption/forsession)。到期或主动取消时，程序检查设备身份和现有模式，避免覆盖随后由其他软件做出的调整。切换失败时，请先退出独占全屏的应用，再刷新列表重试。

## 主屏和副屏

在顶部从“主屏”或“副屏”下拉框选择显示器，或者点击中间的“互换”。外屏是主屏、内建屏是副屏时，点击一次“互换”即可将内建屏设为主屏，副屏开关随即控制外屏。再次点击可换回。关闭的副屏要先打开，镜像屏要先解除镜像。

多台副屏时，“副屏”下拉框用于指定要控制的副屏。选择它不会更换主屏。“互换”仅交换主屏与当前选定的副屏。切换会保持各屏幕的相对位置，macOS 可能移动窗口。

提交前会复查设备身份和排列，切换后用系统报告的主屏编号与 UUID 确认结果。若系统没有切换，顶部会显示原因和“重新检测”。

## 拖动排列

从左侧打开“屏幕排列”。在扩展模式下，按住任一屏幕图块拖动。保持按下可预览相对位置，松手后一次性应用。拖到临近边缘会自动贴合，靠近顶部、底部和中心时可对齐。白条所在屏幕始终是主屏。移动它会以新位置为原点，平移其他屏幕的坐标。选中副屏还可以使用方向按钮或输入坐标。

- 拖动中按 Esc 或回到原位松手，不会提交。完成后可用“撤销移动”恢复上一次排列。拔插屏幕或其他应用变更排列后，旧的撤销入口失效。
- 拖动时不会反复改变系统设置。松手时会检查各屏幕的身份、位置、尺寸、主屏与镜像关系。提交后读取系统实际坐标。如果系统调整了位置，界面显示实际结果和提示。
- 通过 [CGConfigureDisplayOrigin](https://developer.apple.com/documentation/coregraphics/cgconfiguredisplayorigin%28_%3A_%3A_%3A_%3A%29) 暂存当前登录会话的屏幕坐标。

## 扩展与复制（镜像）

主面板右上角和“屏幕排列”页都可以选择。选“扩展屏幕”可独立使用两个桌面区域。选“复制（镜像）”会把主屏画面显示在副屏上，系统可能调整分辨率和窗口位置。镜像组共用同一个位置，切回扩展模式即可分别拖动。

多屏时从顶部选择目标副屏，在排列页选择镜像源，再点击“复制（镜像）”。返回扩展模式时，选择正在显示副本的屏幕，再点“扩展屏幕”。配置使用 [CGConfigureDisplayMirrorOfDisplay](https://developer.apple.com/documentation/coregraphics/cgconfiguredisplaymirrorofdisplay%28_%3A_%3A_%3A%29)。由于[虚拟屏作为镜像跟随屏的兼容性风险](https://github.com/SamuelRioTz/SimpleDisplay#how-it-works)，虚拟屏仅用于扩展或作为镜像源。

## 多屏操作

- 桌面原点为主屏左上角，向右为正 X，向下为正 Y。移动副屏时，系统可能自动消除屏幕间的空隙或重叠。
- 更换主屏会平移整个桌面，各独立显示器的相对位置保持不变。排列和镜像设置按当前登录会话提交。
- 若要移动镜像副屏、将它设为主屏或单独切换其模式，先解除镜像。调整镜像源的模式时，[系统可能连带调整其他镜像成员](https://developer.apple.com/documentation/coregraphics/cgconfiguredisplaywithdisplaymode%28_%3A_%3A_%3A_%3A%29)。

## 只读验证

第一条命令使用模拟的多屏布局，第二条要求当前有可用的 macOS 图形桌面。两者均不会应用任何显示配置。

```sh
cargo test display::tests
cargo test display::tests::read_only_live_display_enumeration -- --ignored
```

有独立工作的副屏时，下面的实机检查会暂存新的主屏坐标并取消配置，随后验证现有排列未改变。

```sh
cargo test display::tests::stage_main_and_cancel -- --ignored --nocapture
```

排列和镜像配置也可分别暂存后取消，测试要求恰好两块独立工作的屏幕，外接屏为主屏，内建屏为副屏。条件不满足时会跳过配置步骤。

```sh
node scripts/layout-test.cjs
cargo test display::tests::stage_arrangement_and_mirror_then_cancel -- --ignored --nocapture
```

## 副屏开关

主面板右上角和“屏幕排列”页使用同一个开关。顶部的“副屏”框显示要操作的屏幕。点击绿色“副屏已开”直接关闭，再点击灰色“副屏已关”打开。左键点击菜单栏图标后，可用每台副屏名称右边的开关单独控制该屏。右键快捷菜单中的“副屏”勾选项与主窗口保持同步。切换中会锁定操作，防止重复提交。

从 v0.7.1 起，点击菜单栏中带 M 的主屏开关，会显示接替它的屏幕。点 **切换并关闭** 后，应用先把所选屏幕设为主屏，确认画面可用，再关闭原主屏。两块屏幕都必须是已唤醒、独立工作的实体屏。只有一块可用屏幕时，点击灰色开关会说明原因。

切换主屏后，如果菜单栏图标不见了，可以直接在新主屏的小窗口中点 **重新打开**。点 **保持关闭** 会收起小窗口。稍后可以点原屏幕的开关，或从主窗口的侧栏恢复视频输出。如果接替它的显示器仍为主屏，应用会尝试将原屏幕设回主屏。手动另选了主屏时会保留新选择。正常退出应用时也会尝试恢复原主屏。

关闭副屏会在当前登录会话中停用该显示器的视频输出，显示器是否进入待机由显示器自身决定。应用不会向显示器发送断电命令。主屏、唯一物理屏、镜像屏和虚拟屏都不会作为可关闭的副屏。应用会在执行前再检查设备身份、主屏状态和是否有可用的物理画面。

关闭后会连续检查主屏可用和副屏离线状态，主屏重配时的短暂闪断不会立即引发回滚。打开后会确认目标屏幕已在线、[可绘制](https://developer.apple.com/documentation/coregraphics/cgdisplayisactive(_:))、已唤醒且具备有效尺寸。界面还会刷新屏幕列表，以确认目标状态。遇到系统返回值与最终状态不一致的情况，以实际检测为准。可参考 [ScreenOff 的验证记录](https://github.com/zy0816/ScreenOff#how-it-works)。

被系统停用的屏幕可能从公开的在线列表中消失。LumaDesk 在操作前将所选设备的标识、型号、序列号和本次会话标识记录到 `~/Library/Application Support/LumaDesk/suspended.json`，按当前启动和登录会话隔离。恢复时重新读取显示器通道，遇到标识冲突时停止。该文件包含本机硬件标识，请勿公开。

正常退出、启动或连接变化后检测到没有可用实体屏时，程序会尝试恢复自己关闭的副屏。唤醒或重新插拔后 macOS 也可能主动恢复副屏。程序不会再次自动关闭它。若无法恢复，可尝试插拔外屏线缆、合盖再开盖，或保存工作后重新登录。系统可能不会恢复原来的窗口位置。

开关通过动态加载 SkyLight 的 CGSConfigureDisplayEnabled 和 CGSGetDisplayList 实现，依赖非公开接口，系统升级可能影响可用性。[MacDisplay 的兼容性说明](https://github.com/jjongkwann/MacDisplay#caveats)记录了重新识别离线显示器的必要性。实机接口只读检查可通过以下命令运行。

```sh
cargo test display::power::tests::live_api_and_session_read_only -- --ignored --nocapture
```

以下实机测试仅为可安全操作的副屏分别暂存关闭和打开指令，调用 CGCancelDisplayConfiguration 取消两次配置，核对显示器仍正常在线。若输出为 `0 secondary displays checked`，表示没有找到可测试的副屏。该测试不能证明显示器实际完成了熄屏与亮屏。

```sh
cargo test display::power::tests::live_stage_and_cancel -- --ignored --nocapture
```

## 常亮开关验证

下列可选检查在主屏已唤醒时短暂申请一次显示器防休眠请求，确认重复启用不会新建第二个请求，再释放它。它不会更改系统休眠时间。

```sh
mkdir -p target
xcrun clang -Wall -fobjc-arc -fblocks -mmacosx-version-min=14.0 scripts/test-awake.m -framework Carbon -framework AppKit -framework WebKit -framework IOKit -framework CoreGraphics -framework QuartzCore -o target/test_awake
target/test_awake
```
