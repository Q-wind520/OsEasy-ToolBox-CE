# Rust 全面重写设计（2026-11-30）

## 1. 背景与目标

现有实现是 `src/` 下 3 个 Python 文件（约 73 KB）：`REmainv3.py`（Flet UI）、`remain.py`（后端辅助）、`Fake_SCR.py`（广播命令拦截替身）。项目将继续由社区自维护，并采用自动合并 PR 的流程。

**首要目标：程序本身安全，具体定义为内存与类型安全。**

- 业务代码不写 `unsafe`；所有不可避免的 Win32 / DLL 调用收敛到一个可审计的 crate。
- 消除运行时拼接字符串命令、裸指针传参、`unwrap` 导致的崩溃路径。
- 让低信任贡献（自动合并的 PR）难以引入内存不安全代码或被替换的二进制资源。

这不是系统安全加固：粘滞键注册、进程挂起、删除驱动/文件等高危功能按原样保留，不在本次范围。

## 2. 范围

**包含**：现有 7 个功能页全部移植 —— 进程管理、其他管理、广播管理、广播命令、DLL工具、外观、关于。

**不包含 / 明确变化**：

- 不新增功能，不追求与 Flet 界面像素级一致。
- 不支持 Windows 7（原项目已有独立的 Lite 版本）。
- `Fake_SCR.py` 不再是独立脚本，改为同一二进制的 `--intercept-scr` 子命令。
- 首次启动重命名 Autodesk `AdSyncNamespace.dll` 的行为保留，但改为**显式确认后执行**，不再静默。
- 不再依赖 Python 运行时；发布物为单个 `.exe` 加外部资源目录。

## 3. 架构

Cargo workspace，三个 crate：

| crate | 职责 | unsafe |
| --- | --- | --- |
| `toolbox-sys` | 唯一允许 `unsafe` 的地方。用 `windows` crate 包装管理员检查/UAC 提权、服务查询与控制、进程挂起/恢复/终止、注册表、全局热键、截图、DLL 加载与固定函数调用。只暴露安全函数，不含业务逻辑。 | 允许，必须逐一注释理由 |
| `toolbox-core` | `#![forbid(unsafe_code)]`。配置与迁移、学生端路径/版本探测、广播命令结构化解析与生成、一言解析、`.bat` 内容生成、进程/服务操作编排、行为决策。不依赖 UI。 | 禁止 |
| `toolbox-ui` | egui/eframe 的 7 个页面，只调用 core 的安全 API。 | 禁止 |

根 crate 的 `main.rs`：管理员检查（非管理员则通过 `ShellExecuteW(..., "runas", ...)` 请求 UAC 提权并退出原进程，与现版一致）→ 解析子命令 → `--intercept-scr` 走拦截流程，否则进入 eframe。

额外静态约束：`toolbox-core` 与 `toolbox-ui` 对 `clippy::unwrap_used`、`clippy::expect_used` 设为 deny；`scripts/check-unsafe.ps1` 扫描全部 `.rs`，`unsafe` 出现在 `toolbox-sys` 之外即失败。

## 4. 页面到模块的映射

- **进程管理**：`MMPC` 服务状态/长按开关、挂起/恢复学生端、重取学生端路径、启动学生端、粘滞键注册、cmd 守护进程、Alt+X 截图 → `service` / `process` / `registry` / `hotkey`。
- **其他管理**：删除生成脚本、删除键盘锁驱动与控屏程序、三类备份恢复、停止网络管控、USB 管控（原版标注不可用）→ `scripts` / `backup`。
- **广播管理**：ScreenRender 替换与还原、读取拦截命令、Ctrl+Alt+F / Alt+K / Alt+U 热键 → `screenrender` / `hotkey` / `process`。
- **广播命令**：教师机 IP 生成命令、完整命令粘贴与本地 IP 替换、从日志提取命令 → `broadcast` / `log`。
- **DLL工具**：5 个固定调用，签名写死在 `toolbox-sys`（见第 8 节）。
- **外观**：背景图、主题、不透明度、外部一言、自定义字体、清除历史路径 → `config` / `yiyan`。
- **关于**：文本与 GitHub 链接。

## 5. 关键流程与数据流

UI 事件 → core 的 typed 操作 → sys 的安全包装 → Win32；结果统一为 `Result<T, ToolError>`，UI 显示为提示条 + 可展开详情（对应现有 `show_snakemessage`）。

- 耗时操作（替换 SCR 约 6 秒、守护循环、全局热键监听）放到独立线程，通过 `mpsc` channel 通知 UI，不阻塞 egui 主线程。
- 所有路径用 `PathBuf`；所有外部进程调用用 `std::process::Command` 加固定参数数组，不再有 `os.popen("字符串命令")`。
- `--intercept-scr` 与广播命令页共用 `broadcast` 模块，命令解析/序列化只保留一份实现。输出路径作为参数传入，默认 `C:\Users\Administrator\prod\SCCMD.txt`，测试时注入临时目录。
- 守护循环用 `TerminateProcess` 代替每 0.2 秒一次的 `taskkill` 字符串调用。

## 6. 错误处理

`ToolError` 至少包含：Win32 错误（操作上下文 + 错误码）、IO、JSON、广播命令格式、IP 格式、找不到学生端路径、版本未知、用户取消。所有 core / sys 公开 API 返回 `Result<T, ToolError>`；业务路径禁止 `unwrap` / `expect` / `panic!`。UI 只负责展示错误，不参与决策。

## 7. 配置与迁移

- 沿用 `C:\ToolBoxConfig.json`，避免用户设置丢失。
- serde 定义强类型 schema，对旧数据宽松反序列化：`studentPath_have_been_modified`（布尔）、`studentClientVer`（整数）、写入的 `null`、旧外观键 `yiyan` / `fort` / `bg`、`fontPath` / `bgPath` / `yiyanPath`、`studentPath` / `studentExeName`、`first_launch_time`。保存时写回规范 JSON。
- 旧 `get_config_key_data` / `set_config_key_data` 实际是 `get_style_path` / `set_style_path` 的别名，迁移时合并为同一组字段。
- 用从旧版抓取的 JSON fixture 做迁移测试，断言背景/一言/字体/学生端路径不丢。
- 其他固定路径：学生端默认 `C:\Program Files (x86)\Os-Easy\os-easy multicast teaching system\`，默认进程 `Student.exe`（v10.9.1+ 为 `MmcStudent.exe`），生成脚本目录 `C:\Users\Administrator\prod`，备份目录 `C:\Backups`，默认字体 `C:\Windows\Fonts\simhei.ttf`。

## 8. DLL 调用（固定 5 个）

在 `toolbox-sys` 中用 `LoadLibraryW` + `GetProcAddress` 加载配置学生端路径下的 DLL，按写死签名声明 `extern "system"` 函数：

- `x64\easyusbctrl.dll`：`EasyUsb_StopWorking()`、`EasyUsb_StartWorking()`、`EasyUsb_IsWorking(*mut u32)`。
- `x64\OeNetlimit.dll`：`DisableInternet()`、`EnableNet()`。

`EasyUsb_IsWorking` 的输出参数用局部 `u32` 包装，校验返回值后转成 `Result`；调用方看不到裸指针。不提供用户自定义 DLL / 函数名 / 签名的入口。

## 9. 测试与安全守门

- `cargo test -p toolbox-core`：广播命令解析/生成（含 `#fullscreen#:1 → 0`）、一言解析（`^` 分隔、末尾无 `^`、句内换行）、配置迁移、`.bat` 内容生成、学生端版本判断（109/108/105）。跨平台，无需管理员。
- `cargo fmt --all -- --check`、`cargo clippy --workspace --all-targets -- -D warnings`。
- `scripts/check-unsafe.ps1`：扫描 `.rs`，`unsafe` 出现在 `toolbox-sys` 之外即失败。
- `resources/gp_net35.exe`（GodPotato）不在仓库中；发布脚本校验其固定 SHA-256，防止自动合并的 PR 替换二进制。
- Windows 集成测试（可选，`#[cfg(windows)]`）：以样例 argv 调用拦截逻辑，断言生成的 `SCCMD.txt` 内容。

## 10. 构建与分发

`cargo build --release` 产出单个 `.exe`；`resources/gp_net35.exe` 作为外部资源随发布包提供，开发时位于 `resources/`，运行时按 exe 所在目录解析（替代 PyInstaller 的 `sys._MEIPASS`）。不引入安装器。

## 11. 风险与取舍

- egui 的观感需要手工复刻，不追求与 Flet 一致；文件选择用 `rfd`。
- 保留粘滞键注册等高危功能，因为本次安全目标限定为内存与类型安全，不是系统行为安全。
- 首次启动的 Autodesk DLL 重命名改为显式确认，可能与"功能完全等价"有轻微差异（已确认接受）。
- 自动合并 PR 仍可能引入逻辑漏洞；本设计只保证内存安全边界与二进制完整性，不能替代代码审查。

## 12. 验收标准

1. `cargo build --release` 成功，产物为单 `.exe`，无 Python 依赖。
2. `cargo test -p toolbox-core`、`cargo fmt --check`、`cargo clippy -- -D warnings`、`scripts/check-unsafe.ps1` 全部通过。
3. 7 个页面功能可用；`--intercept-scr` 能拦截并改写广播命令，且 `fullscreen` 被置为 0。
4. 旧 `ToolBoxConfig.json` 加载后用户设置不丢。
5. 5 个 DLL 固定调用可正常执行；`unsafe` 仅存在于 `toolbox-sys`。
6. 非管理员运行有明确提示；首次启动的 Autodesk 重命名需要用户确认。
