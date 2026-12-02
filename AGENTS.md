# AGENTS.md

本项目是一个仅适用于 Windows 的 Rust 图形界面程序（egui/eframe），用于解除/移除「噢易（OsEasy）」机房学生端的限制。Rust workspace 在仓库根目录，旧 Python 实现已删除。

## 结构与入口

- `src/main.rs` —— 二进制入口：管理员检查与 UAC 提权、`--intercept-scr` 拦截子命令、加载配置、首次启动确认，然后启动 eframe。
- `crates/toolbox-sys/` —— 全项目**唯一**允许 `unsafe` 的地方：Win32 封装（服务、进程、注册表、热键、截图）、5 个固定 DLL 调用。只暴露安全函数。
- `crates/toolbox-core/` —— `#![forbid(unsafe_code)]`：配置迁移、广播命令解析/生成、`.bat` 生成、操作编排（通过 `Platform` trait，可用 `MockPlatform` 测试）。
- `crates/toolbox-ui/` —— `#![forbid(unsafe_code)]`：7 个 egui 页面，只调用 core 的安全 API。`AppState` 用 `mpsc` 通道接收后台消息。

## 运行与验证

- 构建：`cargo build --release`；依赖由 `Cargo.lock` 固定，无 Python 运行时。
- 验证：`cargo test --workspace`、`cargo fmt --all -- --check`、`cargo clippy --workspace --all-targets -- -D warnings`、`powershell -File scripts/check-unsafe.ps1`（`unsafe` 出现在 `toolbox-sys` 之外即失败）。
- `scripts/release.ps1` 校验 `resources/gp_net35.exe` 的 SHA-256；`resources/` 未纳入仓库，需维护者提供资源与哈希文件，缺失时脚本按设计退出 1。
- 程序需要管理员权限；非管理员会通过 `ShellExecuteW(..., "runas", ...)` 提权并退出原进程。硬编码 `Administrator` 路径，换用户或在 Linux/macOS 上无法运行。
- 入口使用 `#![windows_subsystem = "windows"]`，不额外弹控制台窗口；启动与操作信息显示在界面底部的「日志」折叠面板，无窗口的 `--intercept-scr` 模式把结果写入 `C:\Users\Administrator\prod\toolbox.log`。

## 硬编码状态与已知限制

- 配置：`C:\ToolBoxConfig.json`（serde 强类型 schema，兼容旧 JSON 的布尔/整数/null）。外观键：`themeLight`、`bgOpacity`、`fontPath`、`bgPath`；学生端默认路径 `C:\Program Files (x86)\Os-Easy\os-easy multicast teaching system\`，默认进程 `Student.exe`（v10.9.1+ 为 `MmcStudent.exe`，运行时检测）。
- 外观：主题与透明度持久化并应用于窗口底色；背景图按 `bgPath` 解码绘制（只启用 png/jpeg），字体按 `fontPath` 注册到 egui；改动字体/背景图后需重启程序才会在新会话生效。
- 生成脚本与拦截命令目录：`C:\Users\Administrator\prod`；`--intercept-scr` 默认写入其中的 `SCCMD.txt`（会自动创建目录）。首次启动会询问后才重命名 Autodesk `AdSyncNamespace.dll`。
- 热键按钮目前只调用 `RegisterHotKey`，没有 WM_HOTKEY 消息循环，因此按键不会触发对应动作；这是已知限制。
- `README.md` 是用户使用说明（版本相关行为 V10.8.2.4411 / V10.9.0.4881）；旧的「外部一言」功能已从代码与文档中移除，配置里的旧键会被忽略。
- `docs/superpowers/` 与 `.superpowers/` 是过程性工作文档/临时目录，已在 `.gitignore` 中忽略，不要当作产品文档维护。
