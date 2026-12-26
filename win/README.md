# Cat Cursor · Windows Rust 版

[**下载 Windows x64 便携 ZIP**](https://github.com/YeYuWhite/cat-cursor/releases/download/win-v0.2.0/CatCursor-Windows-x64-v0.2.0.zip)　·　[版本与 SHA-256](https://github.com/YeYuWhite/cat-cursor/releases/tag/win-v0.2.0)

这是 [wxwxOk/cat-cursor](https://github.com/wxwxOk/cat-cursor) 的非官方 Windows 移植。原版的琥珀圆环眼、白色贴纸描边、抖耳、爪子和甩动的长尾，及原有的 UI 设计尽量保留。使用原生 Rust + Win32，无 Electron、浏览器、Swift 运行时或后台服务。

![Windows 实际原生设置面板与骨架检视器截图](media/windows-app-ui.png)

## 开始使用

1. **升级先从任务栏旧猫图标右键 → 退出旧版。** 解压新包后双击 `CatCursor.exe`；不用安装 Rust，也不需要管理员权限。原设置保留。
2. 任务栏右下角小箭头中找到猫图标。**左键打开完整设置面板**，右键打开 Windows 原生高级菜单；可以直接调五种毛色、连续大小/猫咪音量、跟随模式、目标标记、互动开关、追随帧率和动作预览。
3. 设置面板的「机构与动作图鉴」：浅灰纸张与琥珀高亮的三标签窗口，支持八方向 3D 转台、自由拖动、17 段动画、倍速、精确时间轴、骨架叠加、逐帧图鉴、带物理毛线球的互动乐园。
4. 出于兼容性，`Ctrl+Alt+P` 默认关闭，可以在高级菜单开启。暂停/退出在设置面板和高级菜单中。系统指针不替换，猫的透明层不拦截点击。

## 怎么触发小猫的各种动作？

| 动作 | 操作 |
|---|---|
| 走路 / 奔跑 | 轻移或快速移动指针；猫会逐渐加速、减速，快速追赶 |
| 左爪 / 右爪 / 双爪 | 左键 / 右键 / 中键点击；距离远时先追上再拍 |
| 拖动 | 按住左键拖走指针 |
| **呼噜 + 金色爱心** | 在猫附近短幅左右来回揉动（约30–60个逻辑像素），几次快速反向 |
| **原地追视 → 猛扑** | 中等速度大幅左右扫动（约90–150个逻辑像素），猫盯着两侧；停下来就扑过去 |
| **转晕倒地 + 星星** | **短时间很快地左右反复甩动**，不需要画圈，猫会自己转圈然后倒下；可以在设置中点「转晕」立刻看完整动作 |
| 滚轮翻滚 | 向上/向下滚轮；卷成毛球，按滚动方向旋转，停止后惯性减速、回正并展开 |
| 系统音量喵叫 | 启用设置中的「音量喵叫」和猫咪声音，调 Windows 当前默认扬声器的主音量/静音。音量决定喵叫音高；系统静音时可能只见动作、不闻声音。应用单独音量混音器并非系统主音量 |
| 闲置 | 指针停住会先坐、闭眼、卧倒，之后进入睡眠；轻动大于唤醒死区后伸懒腰 |

这些摇晃判定来自上游的 0.62 秒轨迹窗口：快甩至少4次有效反向、累计移动520逻辑像素且均速1350逻辑像素/秒；轻揉至少3次反向、范围≤80且累计≥120；中幅逗猫至少2次反向、范围≥85，速度介于360和1450。手势按物理屏幕 DPI 归一，并在 60/165/300fps 同一轨迹下验证。可在乐园模拟音量；这个模拟滑条不修改实际系统音量。

![转晕、呼噜、喵叫与睡觉的实际动画逐帧样例](media/windows-expressions.png)

## 帧率与资源

默认按猫所在屏幕的当前刷新率自动适配；手动 30–300 FPS（常用四档也在设置面板，所有档位在右键菜单）。高刷使用独立 Windows 可等待高精度计时器，不修改全机计时精度，不忙等。空闲会降至低频，睡眠约11次提交/秒，暂停停止动画定时。用户当前 165 Hz 屏幕推荐自动，300 档可以增加程序提交次数但不能使165Hz屏实际显示300个独立画面。详细的[本机新旧性能、P95/P99及拖动窗口对照](PERFORMANCE.md)。

## 设计与平台对应

| 上游设计 | Windows v0.2.0 |
|---|---|
| 5套毛色与原生猫样 | 原色表、耳根局部距离场平滑、橘/虎斑3D表面条纹、燕尾服白胸爪、立体彩色骨架、22°正交投影 |
| 17 段姿态动画 | 19 组（17 段+左右爪角度变体）上游 Swift 曲线各129组控制量，经 Rust 连续插值；原时长与逻辑帧数 |
| 追逐与姿态 | 加速度上限、行跑滞回、临界阻尼转向、五次缓动、按地面坐标固定脚爪和交替抬爪；12节尾巴；闲置与睡眠死区 |
| 动作反馈 | 三层摇晃判定、三段滚动回正、立体星星、爱心、呼噜波纹、眩晕旋涡眼、MEOW气泡与睡眠 Zzz |
| 系统声音 | 14 上游猫咪音效，独立音频线程，毛色音高+系统主音量变调；只读 Core Audio 端点回调与低频回退、默认设备轮询重绑 |
| Windows 桌面 | 可点击穿透透明窗；独立短小鼠标按键回调，始终转发应用原事件，不观察或记录普通键盘与屏幕内容。普通弹窗置顶修复可在高级菜单关闭；不绕过 UAC/安全桌面 |
| 设置和检视器 | 真正的浅色 Win32 设置面板；五毛色实时骨架缩略、大小/音量滑杆、快捷动作、帧率选项、完整三标签和逐帧浏览 |

![坐姿耳根同骨架同角度前后比较](media/windows-ear-comparison.png)

## 验证边界与隐私

本移植不播放录屏或位图动画序列：实时计算 Rust 3D 骨架、IK、贴图和特效，使用小块 CPU 栅格器并向系统提交预乘透明像素。没有复用 AppKit、SwiftUI 或 CoreGraphics 的 Marching Squares 管线，UI 原生 Windows 窗口边框、图标、文字、视角切换和细微渲染/音效可能有差异；不是逐像素完全一致。源自上游的姿态曲线与状态阈值经过实际对照和移植，拖动、不同输入驱动/独占全屏、触控板精准滚动及音频设备兼容性仍以真实场景为准。

不启动后台服务，不自动开机运行，无网络/遥测；只有进程存活且未暂停时观察猫互动所需的鼠标边沿和位置、默认播放设备主音量。设置仅在更改后写入 `%LOCALAPPDATA%\CatCursorRust\settings.ini`。退出后删除 exe 文件即可卸载。音频回调在本机真实注册并验证模拟回调/变调；自动验收没有更改系统实际音量或逐个点击用户使用中的其他软件。

[四轮验收记录、证据和已知限制](AUDIT.md) · [实测性能](PERFORMANCE.md)

## 自行构建

Windows 64 位 + stable Rust。首个命令用于本地测试，第二个生成可执行文件，无需编译上游 Swift 或额外下载美术/声音文件。

```powershell
cargo test --locked --manifest-path win/Cargo.toml
cargo build --release --locked --manifest-path win/Cargo.toml
.\win\target\release\cat-cursor.exe
```

可选开发检查：
- `cat-cursor.exe --render-qa out`：17×5 张离线 PPM。不会启动桌宠。
- `cat-cursor.exe --render-clip out 12 32`：转晕动作的32张实际渲染帧；13呼噜、15喵叫、6睡眠。
- `cat-cursor.exe --audio-probe report.json`：读取默认端点、实际回调注册、模拟回调是否成功；不会修改系统音量。
- 比较不同版本使用 `tools/instrument_baseline.py` 和 `tools/compare_perf.py`（顺序短采样）；`tools/test_overlap.py` 验证自己的非激活置顶窗口，`tools/test_drag_frames.py` 移动自己的测试窗口，`tools/vblank.py` 等待 DXGI 物理刷新，不捕获画面。
- `python win/tools/smoke_gui.py win/target/release/cat-cursor.exe win/qa/ui`：需要 Pillow；用隔离设置/QA实例启动，验收真实输入控件与自身窗口截图，不读取桌面内容、不捕获真实鼠标。
- 仅在上游动作/音频有修改时才需要重做内嵌资源：`bash win/tools/bake-poses.sh`（Swift 编译器）、`python win/tools/bake-sounds.py`（PyAV）。

## 致谢与许可

原设计、几何参数、动画和猫声源自 **wxwxOk** 的 [cat-cursor](https://github.com/wxwxOk/cat-cursor/tree/7f35ce1d55dd2d3234263f53fbb18a0c1cd153cf)，保留上游 [MIT 许可](../LICENSE) 与署名。Windows 代码同为 MIT；Microsoft windows-rs 系列绑定采用 MIT 或 Apache-2.0，本发行包随附其 MIT 声明。该 fork 不代表上游作者。
