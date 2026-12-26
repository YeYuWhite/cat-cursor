# Cat Cursor · Windows Rust 版

[**下载 Windows x64 便携 ZIP**](https://github.com/YeYuWhite/cat-cursor/releases/download/win-v0.3.1/CatCursor-Windows-x64-v0.3.1.zip) · [发行页与 SHA-256](https://github.com/YeYuWhite/cat-cursor/releases/tag/win-v0.3.1)

这是 [wxwxOk/cat-cursor](https://github.com/wxwxOk/cat-cursor) 的非官方 Windows 移植。使用 Rust 和 Win32 实时计算 3D 骨骼、IK、轮廓、动画和音效，不使用 Electron、后台网络服务或图片帧替代动画。

![v0.3.0 实际设置与动画机构检视器，v0.3.1 布局保持一致](media/windows-app-ui-v030.png)

## 开始使用

1. **先从旧版猫图标右键 → 退出。** 解压新包后双击 CatCursor.exe。原有设置保留，无需 Rust 或管理员权限。
2. 任务栏右下角的小箭头里找到猫图标，**左键打开完整设置面板**，右键是高级选项。
3. 新增三花、蓝灰英短、布偶，共八种毛色/外观。可以选择柔和立体或经典贴纸，连续调整大小、声音，选择跟随指针/伴侣模式、目标标记。
4. 如果互动开关关闭，点击【恢复默认互动】才会重新开启猫声、音量喵叫、摇晃互动、滚轮翻滚和闲置打盹。升级不会偷偷覆盖你之前的选择。
5. 点击设置中喵叫、呼噜、转晕、伸展、翻滚或睡觉，猫会在设置窗旁表演，即使已暂停也能临时观看，演示结束回到暂停。
6. 【机构与动作图鉴】含 360° 骨架转盘、17 段动画、单帧与速度、骨架叠印、动作图鉴，以及毛线球乐园。

![八种猫咪实际渲染图](media/windows-breeds.png)

## 如何触发动作

| 行为 | 操作 |
|---|---|
| 走路 / 奔跑 | 连续或快速移动指针，猫逐步加减速 |
| 左爪 / 右爪 / 双爪 | 左键 / 右键 / 中键；远距离时追赶再拍击 |
| 拖动 | 按住左键拖动 |
| 呼噜 + 金色爱心 | 开启摇晃互动，在约 0.6 秒内短幅、连续左右来回轻揉，约 30–60 逻辑像素 |
| 定身追踪 → 猛扑 | 中等幅度、速度地左右扫几次，约 90–150 逻辑像素；停住后给猫扑过来的时间 |
| 转圈晕倒 + 星星 | 短时间快速连续左右甩动，不必画圈；也可直接点设置里的【转晕】 |
| 滚轮翻滚 | 向上或向下滚轮，带方向惯性回正展开 |
| 系统音量喵叫 | 同时开启【猫声】与【音量喵叫】；调节 Windows 默认输出设备的主音量/静音，可先用系统音量面板验证。应用单独的混音器音量不一定触发，系统静音可能只见动作不闻声 |
| 睡觉 / 起床 | 把指针停住；猫走到栖息位，到时间休息。再移动时醒来 |

原版动作判断使用约 0.62 秒的轨迹窗口，并区分轻揉、中幅逗猫、快速甩动。实际位移受鼠标加速度和系统缩放影响。Windows 版按 DPI 归一处理，在 60/165/300fps 的受控轨迹测试中验证同一逻辑。

![猫的喵声、呼噜、转晕动画（本程序实际渲染，无音频）](media/windows-actions-v030.gif)

## v0.3.1：圆脸与自然伙伴停靠

- 重构头部和耳廓真实曲面而不只做抗锯齿，三种造型 A/B/C 选择比例适中的 **B 圆脸弯耳**，两种外观模式均更新。修复距离场过早截断导致的耳脸硬折线。保持 8 种毛色及原 17 段动画，坐姿与起身平滑过渡。
- 伙伴模式不再固定右侧：依猫的当前位置、最近指针轨迹、屏幕边界在八方向择座。右侧略优但不会无故绕过去；静止不会频繁换边，再次移动会重新评估。靠屏幕角落时选内侧、确保猫在画面内。
- [经典轮廓局部原版/三种候选对照](media/windows-head-classic-v031.png) · [全身对照](media/windows-head-full-v031.png) · [四角实际渲染](media/windows-companion-corners-v031.png)

![新版柔和轮廓三候选，B为正式采用](media/windows-head-comparison-v031.png)

![实际连续伙伴轨迹](media/windows-companion-v031.gif)

[新版完整审查](AUDIT-v031.md) · [实机性能](PERFORMANCE-v031.md)

## v0.3.0 修正

- **不会在设置窗内隐藏猫。** 预览旁置，可以暂停后看动作。明确开关状态和恢复默认按钮；旧的关闭设置仍被保留。
- **更轻盈的比例与更柔和的连接。** 头/耳、肩颈、躯干/尾、腿/爪采用平滑的距离场融合，不把四肢轮廓强行粘在一起。柔和立体风格有毛色依附的曲面颜色、暖色轮廓、柔和遮蔽、眼睛高光；原有经典贴纸仍可切换。
- 三花是奶油底色、橘色和深色曲面斑块；英短为圆脸/稍短耳、蓝灰毛色与琥珀眼；布偶为浅色重点纹、蓝眼与略蓬松尾巴。它们是原猫骨架上的风格化品种，不是生物学精确模型。
- 喵叫姿态与猫声本来就来自上游的程序化动作与音效；这次修正 Windows 移植中不必要的强制转头、过于简单的嘴和气泡。保留上游造型逻辑，未使用外找音效。
- 机构检视器静态布局与像素图缓存，只有动态区更新，独立限频；高 DPI 放大时对预乘 Alpha 插值，不用低质量近邻拉伸。实际绘制耗时见 [性能测试](PERFORMANCE-v030.md)。

![同角度、相同原动作的旧版与新版实绘对照](media/windows-pose-comparison.png)

## 性能与诊断

默认自动匹配当前显示器刷新率，手动 30–300 FPS（常用档位在设置，全部档位在右键菜单）。活动时使用独立高精度计时器，闲置自动降频，暂停停止绘制。165Hz 屏推荐自动；300 档增加的是程序提交次数，并不能增加物理屏幕刷新率。柔和立体/三花复杂着色比经典版占用更高。实测新旧 CPU、提交间隔 P95/P99、内存、GUI 绘制时间及边界见 [v0.3.0 性能实测](PERFORMANCE-v030.md)。

如果你开了互动但仍不响应，设置中的【20秒诊断（仅计数）】会先询问是否开始，再临时统计应用收到的必要鼠标事件、动作触发、音量通知、音效尝试/成功、帧提交和时长。不会记录坐标、应用名称、键盘、实际音量或屏幕内容，不改系统音量；结果保存在本机 %LOCALAPPDATA%\CatCursorRust\diagnostic.json，只有你决定分享时才分享。

## 验证边界与隐私

- 实时骨架和原 17 段动画来自原版源码，Rust 通过等价数值采样、插值、IK 与物理状态运行；14 个原猫声音效随毛色与主音量调音高。Windows 与 macOS 的 AppKit/CoreGraphics 矢量轮廓、声音设备和全屏系统行为本就不同，不能保证逐像素一致。
- [四轮验收](AUDIT-v030.md) 包括单测、真实原生托盘/窗体路径、全部八种毛色/17 段实际渲染，以及顺序性能对照。受控轨迹驱动真实应用更新/提交，不等于测试用户的物理鼠标；端点回调注册与受控通知不等于真人听到音效。旧版用户已确认听到喵叫，新版未改变测试设备实际音量。
- 无自动启动、管理员权限、网络服务或遥测。只观察实现交互所需的鼠标位置、按键边沿与滚轮、默认播放设备必要音量状态。不监听通用键盘；可选 Ctrl+Alt+P 默认为关。不会绕过 UAC/安全桌面；独占全屏、各类特殊软件、多屏 DPI 的视觉/输入行为仍需要实际使用检验。
- 设置位于 %LOCALAPPDATA%\CatCursorRust\settings.ini。程序未做商业代码签名；请从正式 fork 发行页下载及校验 SHA-256，不需关闭安全防护。退出后删除程序即可卸载。

## 自行构建

Windows x64 + stable Rust。首条运行测试，第二条生成可执行文件。

```powershell
cargo test --locked --manifest-path win/Cargo.toml
cargo build --release --locked --manifest-path win/Cargo.toml
.\win\target\release\cat-cursor.exe
```

复测（仅专用 QA 实例自己的窗口，不捕获真实桌面、不移动实体鼠标）：
- cat-cursor.exe --render-qa out：17 × 8 个实际 PPM 画面。
- cat-cursor.exe --render-clip out 15 33：真实喵叫姿态动画，12 转晕、13 呼噜、6 睡眠。
- cat-cursor.exe --audio-probe report.json：只读默认 Core Audio 端点、实际回调注册与模拟通知结构测试。
- python win/tools/smoke_gui_v030.py win/target/release/cat-cursor.exe win/qa/ui：Pillow，真实应用托盘/设置路径、预览提交和窗体。
- python win/tools/compare_v030.py <旧版.exe> <新版.exe> <输出目录>：顺序性能与四种受控动作轨迹。
- python win/tools/compare_gui_v030.py <旧版.exe> <新版.exe> <输出目录>：三页真实 Win32 窗口绘制耗时。
- 重新生成上游动作/音频资源：bash win/tools/bake-poses.sh（Swift 工具链），python win/tools/bake-sounds.py（PyAV）。

v0.2.0 的 [历史审查](AUDIT.md) 和 [历史性能](PERFORMANCE.md) 保留用于对照。

## 致谢与许可

原设计、3D 骨架、程序化动画与猫声音源由 **wxwxOk** 的 [cat-cursor](https://github.com/wxwxOk/cat-cursor/tree/7f35ce1d55dd2d3234263f53fbb18a0c1cd153cf) 提供，遵循 [MIT 许可证](../LICENSE)。Windows 移植同为 MIT；Microsoft windows-rs 系列绑定采用 MIT 或 Apache-2.0，发行包附 MIT 许可。本 fork 非官方，不代表原作者。
