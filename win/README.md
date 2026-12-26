# Cat Cursor · Windows Rust 版

[**下载 Windows x64 便携 ZIP**](https://github.com/YeYuWhite/cat-cursor/releases/download/win-v0.1.0/CatCursor-Windows-x64-v0.1.0.zip)　·　[版本与 SHA-256](https://github.com/YeYuWhite/cat-cursor/releases/tag/win-v0.1.0)

这是 [wxwxOk/cat-cursor](https://github.com/wxwxOk/cat-cursor) 的非官方 Windows 移植。原版的琥珀色圆环眼、白色贴纸描边、抖耳、爪子和会随着奔跑甩动的长尾都保留了。Windows 版是原生 Rust 单文件程序：没有 Electron、浏览器、Swift 运行时或后台服务。

![Windows 渲染器实际输出，五种毛色和动作示例](media/windows-gallery.png)

## 使用

1. 解压，双击 `CatCursor.exe`，不用安装，也不需要管理员权限。
2. 移动鼠标，看猫咪追上来；左、右、中键对应不同爪击，左键拖动会带着猫走，滚轮会翻滚。停下来会坐下、卧倒、睡着。
3. 在任务栏右下角的小箭头里找到猫图标。右键切换毛色/大小、声音、行为或打开「机构、动作图鉴与毛线球」。程序不会替换系统指针或拦截点击。如果猫挡住小字，开启「伙伴偏移」即可。退出也在这个菜单里。
4. 可选暂停快捷键 `Ctrl+Alt+P` 默认关闭，有冲突不会抢占。首次默认开声；可单独关闭猫声或对系统音量的反应。无开机自启、网络请求、键盘记录或遥测。设置仅在更改后写入 `%LOCALAPPDATA%\CatCursorRust\settings.ini`。退出后删除 exe 即可移除程序。

## 保留的设计

| 部分 | Windows 实现 |
|---|---|
| 猫的外形 | 黑、橘、燕尾服、雪白、虎斑五色，条纹/胸斑、眼环、描边、阴影；22° 正交摄影机、独立四肢 IK、12 节尾巴、朝向随运动改变 |
| 动作 | 待机、走、跑、坐、加载、躺下、睡眠、醒来、左/右/双爪、拖拽、转晕倒地、呼噜转身、伸懒腰、喵叫、翻滚。17 段上游曲线，另保留两个爪击变体 |
| 桌面 | 透明穿透窗口、按距离追逐/出爪、轻揉/晃动、滚动惯性、闲置入睡和唤醒死区、音量变化触发喵叫；目标点可关或选圆点/激光，可缩放 60–160% |
| 声音 | 内嵌上游 14 个猫咪音效，按毛色变调。读取 Windows 默认播放设备主音量/静音状态，不会修改系统音量 |
| 检视器 | 可拖动的骨架转盘、八方向、速度与时间轴、17 段动作和分帧图鉴、带绒线球和模拟音量条的互动区域 |

![Windows 原生动作图鉴实机界面](media/windows-inspector.png)

## 使用和验证的边界

这是移植，不是对 macOS 窗口的录屏，也不是逐像素复刻。姿态通道用原 Swift 动画函数离线生成，每段 129 个采样点，运行时由 Rust 插值，连续计算骨架、IK、贴图和特效。Windows 使用小块 CPU 栅格器并向系统提交预乘透明像素，没有复用 CoreGraphics 的 Marching Squares；极细边缘、粒子、混音与状态过渡会有差异。检视器使用 Windows 原生控件风格，而非 macOS 原样窗口。只验证了 Windows 11 x64；未在 ARM64、每种 DPI/双屏配置、独占全屏、触控板或每一种声卡上实测。为了不打扰桌面用户，自动验收没有播放可听的猫声或改动真实系统音量。

[本次实测 CPU、内存、帧率和方法](PERFORMANCE.md)。CPU 确认的是本机 Windows 进程占用，不是与 macOS 原版的对照实验。GPU 没有独立测量，不宣称 GPU 为零。高 DPI、大尺寸或同时开检视器可能增加消耗。

## 自行构建

Windows 64 位 + stable Rust。首个命令用于本地测试，第二个生成可执行文件，无需编译上游 Swift 或额外下载美术/声音文件。

```powershell
cargo test --locked --manifest-path win/Cargo.toml
cargo build --release --locked --manifest-path win/Cargo.toml
.\win\target\release\cat-cursor.exe
```

可选开发检查：
- `cat-cursor.exe --render-qa out`：17×5 张离线 PPM。不会启动桌宠。
- `python win/tools/bench.py win/target/release/cat-cursor.exe win/qa/perf --seconds 20`：依次暂停、模拟活动追随和静置，经真实 Win32 窗口提交。不移动物理鼠标，结束后自动退出。
- `python win/tools/smoke_gui.py win/target/release/cat-cursor.exe win/qa/ui`：需要 Pillow；在隔离的设置目录打开自己的检视器，检查托盘入口、单实例、穿透和三个页面，不截取桌面。
- 仅在上游动作/音频有修改时才需要重做内嵌资源：`bash win/tools/bake-poses.sh`（Swift 编译器）、`python win/tools/bake-sounds.py`（PyAV）。

## 致谢与许可

原设计、几何参数、动画和猫声源自 **wxwxOk** 的 [cat-cursor](https://github.com/wxwxOk/cat-cursor/tree/7f35ce1d55dd2d3234263f53fbb18a0c1cd153cf)，保留上游 [MIT 许可](../LICENSE) 与署名。Windows 代码同为 MIT；Microsoft windows-rs 系列绑定采用 MIT 或 Apache-2.0，本发行包随附其 MIT 声明。该 fork 不代表上游作者。
