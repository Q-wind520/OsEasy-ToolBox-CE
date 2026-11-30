# Rust 全面重写 Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** 用 Rust 重写 OsEasy ToolBox，7 个功能页全部保留，内存与类型安全优先，`unsafe` 只存在于 `toolbox-sys`。

**Architecture:** Cargo workspace 分三 crate：`toolbox-sys`（唯一 `unsafe`，实现 `Platform` trait）、`toolbox-core`（`forbid(unsafe_code)`，配置/命令/编排，用 `MockPlatform` 跨平台测试）、`toolbox-ui`（egui/eframe，7 页）。根二进制负责 UAC 提权与 `--intercept-scr` 子命令。

**Tech Stack:** Rust 2021、`windows`、`eframe`/`egui`、`serde`/`serde_json`、`rfd`、`thiserror`、PowerShell 守门脚本。

**Spec:** `docs/superpowers/specs/2026-11-30-rust-rewrite-design.md`

## Global Constraints

- 仅 Windows；假设 `Administrator` 账户；脚本目录 `C:\Users\Administrator\prod`，备份目录 `C:\Backups`，配置 `C:\ToolBoxConfig.json`。
- 学生端默认路径 `C:\Program Files (x86)\Os-Easy\os-easy multicast teaching system\`；默认进程 `Student.exe`，v10.9.1+ 为 `MmcStudent.exe`。
- 广播命令模板逐字保留：`{#decoderName#:#h264#,#fullscreen#:0,#local#:#172.18.36.132#,#port#:7778,#remote#:#229.1.36.200#,#teacher_ip#:0,#verityPort#:7788}`（注意原拼写 `verityPort` 不能改）。
- `toolbox-core` / `toolbox-ui`：`#![forbid(unsafe_code)]` + `clippy::unwrap_used` / `expect_used` = deny。
- 禁止字符串拼命令：一律 `std::process::Command` + 固定参数数组；路径一律 `PathBuf`。
- 依赖不得超出 Tech Stack 列表；不得引入 Python 运行时、WebView、JS。
- `--intercept-scr` 默认输出 `C:\Users\Administrator\prod\SCCMD.txt`，但函数必须接受注入的输出路径以便测试。
- 首次启动重命名 Autodesk `AdSyncNamespace.dll` 必须显式确认，不得静默执行。

## Review Focus

1. 旧 `ToolBoxConfig.json` 同时含 `yiyan`/`yiyanPath`、`fort`/`fontPath`、布尔 `studentPath_have_been_modified`、整数 `studentClientVer`、`null` —— 期望加载不报错且规范键优先。（Task 3 Step 1）
2. 广播命令的字段顺序与 `verityPort` 拼写、以及 `#local#` / `#remote#` 替换 —— 期望解析后序列化逐字还原，替换只动目标字段。（Task 4 Step 1）
3. ScreenRender 替换的前置条件（根服务已停、同目录有 `ScreenRender_Helper.exe`）—— 期望条件不满足时拒绝且不产生任何文件操作。（Task 9 Step 1）
4. 外部一言文本末尾多一个 `^` 或空文件 —— 期望不产生末尾空条目、不崩溃。（Task 5 Step 1）
5. `.bat` 中学生端路径含空格，以及非管理员启动 —— 期望路径被正确加引号、启动先走 UAC 提权。（Task 6 Step 1、Task 7 Step 1）

## File Structure

```
Cargo.toml                                  workspace 根
src/main.rs                                 根二进制：提权、子命令、启动 eframe
crates/toolbox-sys/{Cargo.toml,src/lib.rs,src/{admin,service,process,registry,hotkey,screenshot,dll,command}.rs}
crates/toolbox-core/{Cargo.toml,src/lib.rs,src/{error,platform,config,broadcast,yiyan,student,scripts,ops}.rs}
crates/toolbox-ui/{Cargo.toml,src/lib.rs,src/{app,state}.rs,src/pages/{mod,process,other,broadcast,command,dll,appearance,about}.rs}
tests/fixtures/legacy_config.json           旧版配置样本
tests/fixtures/screenrender_gbk.log         GBK 日志样本
scripts/check-unsafe.ps1                    unsafe 守门
scripts/release.ps1                         资源哈希校验与发布检查
```

---

### Task 1: Workspace 脚手架与 unsafe 守门

**Files:** Create `Cargo.toml`, `src/main.rs`, `crates/toolbox-{sys,core,ui}/Cargo.toml`, `crates/toolbox-{sys,core,ui}/src/lib.rs`, `scripts/check-unsafe.ps1`

**Interfaces:**
- Consumes: 无
- Produces: 四个 package（`os-easy-toolbox` bin，`toolbox_sys` / `toolbox_core` / `toolbox_ui` lib）；`scripts/check-unsafe.ps1` 退出码 0/1。

- [ ] **Step 1: 写 workspace 清单**

`Cargo.toml` 声明 members 为三个 crate + 根 bin；各 crate 的 `Cargo.toml` 只列实际需要的依赖（按 Tech Stack）。
验证：`cargo metadata --no-deps --format-version 1` 输出包含 4 个 package 名。

- [ ] **Step 2: 写 lib.rs 与根 main.rs 占位**

`toolbox_core`/`toolbox_ui` 的 `lib.rs` 首行 `#![forbid(unsafe_code)]`，并加 `#![deny(clippy::unwrap_used, clippy::expect_used)]`；`toolbox_sys/src/lib.rs` 写明「本 crate 是全项目唯一允许 unsafe 的地方」；`src/main.rs` 仅打印占位并退出 0。
验证：`cargo check --workspace` 通过。

- [ ] **Step 3: 写守门脚本并验证它能拦住违规**

`scripts/check-unsafe.ps1` 递归扫描所有 `.rs`（忽略 `target/` 与 `.git/`），发现 `unsafe` 出现在 `crates/toolbox-sys/` 以外即以退出码 1 失败。
验证：干净树上退出 0；临时创建 `crates/toolbox-core/src/unsafe_probe.rs` 内容为 `unsafe {}` 时退出 1，删除该文件后恢复 0。

- [ ] **Step 4: Commit**

`git add . && git commit -m "chore: rust workspace scaffold and unsafe guard"`

---

### Task 2: ToolError 与 Platform trait

**Files:** Create `crates/toolbox-core/src/error.rs`, `crates/toolbox-core/src/platform.rs`；Modify `crates/toolbox-core/src/lib.rs`

**Interfaces:**
- Consumes: Task 1 的 crate 结构
- Produces:
  - `pub enum ToolError { Win32 { op: &'static str, code: i32 }, Io(std::io::Error), Json(serde_json::Error), InvalidCommand(String), InvalidIp(String), StudentPathNotFound, UnknownVersion, Cancelled }`
  - `pub type Result<T> = std::result::Result<T, ToolError>;`
  - `pub enum ServiceStatus { Running, Stopped, NotFound }`
  - `pub enum DllFunc { UsbStop, UsbStart, UsbIsWorking, NetDisable, NetEnable }`
  - `pub enum DllResult { I32(i32), U32(u32) }`
  - `pub trait Platform`（对象安全，`&self`）：`is_admin() -> bool`、`elevate() -> Result<()>`、`service_status(&str) -> Result<ServiceStatus>`、`set_service(&str, bool) -> Result<()>`、`suspend_process(&str) -> Result<()>`、`resume_process(&str) -> Result<()>`、`terminate_process(&str) -> Result<()>`、`write_registry_string(&str, &str, &str) -> Result<()>`、`register_hotkey(u32, u32, u32) -> Result<()>`、`screenshot(&Path) -> Result<()>`、`rename(&Path, &Path) -> Result<()>`、`copy(&Path, &Path) -> Result<()>`、`remove_file(&Path) -> Result<()>`、`run_script(&Path) -> Result<()>`、`call_dll(&Path, DllFunc) -> Result<DllResult>`

- [ ] **Step 1: 写失败测试**

在 `error.rs` 内 `#[cfg(test)]` 断言：`ToolError::Win32 { op: "sc stop MMPC", code: 5 }` 的 `to_string()` 同时包含 `sc stop MMPC` 和 `5`；`ToolError::InvalidCommand("x".into())` 的 Display 包含 `x`。

- [ ] **Step 2: 运行确认失败**

Run: `cargo test -p toolbox-core error::`
Expected: 编译失败，`ToolError` 未定义。

- [ ] **Step 3: 实现 error.rs 与 platform.rs**

按 Interfaces 写出类型与 trait 定义；`Win32` 变体的 Display 必须带 `op` 与 `code`。不要实现任何 Platform。

- [ ] **Step 4: 运行测试通过**

Run: `cargo test -p toolbox-core error::`
Expected: PASS，2 个测试。

- [ ] **Step 5: Commit**

`git commit -m "feat: typed errors and platform contract"`

---

### Task 3: 配置 schema 与旧版迁移

**Files:** Create `crates/toolbox-core/src/config.rs`, `tests/fixtures/legacy_config.json`；Modify `crates/toolbox-core/src/lib.rs`

**Interfaces:**
- Consumes: `ToolError`, `Result<T>`（Task 2）
- Produces:
  - `pub struct Config { pub first_launch_time: Option<String>, pub yiyan_path: Option<PathBuf>, pub font_path: Option<PathBuf>, pub bg_path: Option<PathBuf>, pub student_path: PathBuf, pub student_exe_name: String, pub student_path_modified: bool, pub student_client_ver: Option<u16> }`
  - `Config::load(path: &Path) -> Result<Self>`（文件不存在时返回默认值，不报错）
  - `Config::from_legacy_json(raw: &str) -> Result<Self>`
  - `Config::save(&self, path: &Path) -> Result<()>`
  - `pub fn default_config_path() -> &'static Path`（`C:\ToolBoxConfig.json`）

**Review Focus 覆盖:** 旧配置混合类型与重复键。

- [ ] **Step 1: 写失败测试（固定 Review Focus 第 1 条）**

fixture `tests/fixtures/legacy_config.json` 内容为：
`{"first_launch_time":"2024-01-01","studentPath_have_been_modified":true,"studentClientVer":109,"yiyan":"C:\\old\\yiyan.txt","yiyanPath":"C:\\new\\yiyan.txt","fort":"C:\\old\\font.ttf","fontPath":"C:\\new\\font.ttf","bg":null,"studentPath":"C:\\Program Files (x86)\\Os-Easy\\os-easy multicast teaching system\\","studentExeName":"MmcStudent.exe"}`

测试断言：`from_legacy_json` 成功；`yiyan_path == C:\new\yiyan.txt`（规范键胜出）；`font_path == C:\new\font.ttf`；`bg_path == None`；`student_path_modified == true`；`student_client_ver == Some(109)`；`student_exe_name == "MmcStudent.exe"`。另测：加载不存在的临时路径返回默认配置，`student_exe_name == "Student.exe"` 且 `student_path` 为 Global Constraints 中的默认路径。

- [ ] **Step 2: 运行确认失败**

Run: `cargo test -p toolbox-core config::`
Expected: 编译失败，`Config` 未定义。

- [ ] **Step 3: 实现 config.rs**

用 serde 宽松解析：规范键优先，旧键 `yiyan`/`fort`/`bg` 作为回退；布尔/整数/`null` 都要能读入；非法 JSON 返回 `ToolError::Json`。`save` 写规范键的格式化 JSON。

- [ ] **Step 4: 运行测试通过**

Run: `cargo test -p toolbox-core config::`
Expected: PASS。

- [ ] **Step 5: Commit**

`git commit -m "feat: config schema with legacy migration"`

---

### Task 4: 广播命令解析、生成与拦截

**Files:** Create `crates/toolbox-core/src/broadcast.rs`；Modify `crates/toolbox-core/src/lib.rs`

**Interfaces:**
- Consumes: `ToolError`, `Result<T>`
- Produces:
  - `pub struct BroadcastCommand { pub decoder_name: String, pub fullscreen: String, pub local: String, pub port: String, pub remote: String, pub teacher_ip: String, pub verity_port: String }`
  - `BroadcastCommand::TEMPLATE`（Global Constraints 中的逐字模板）
  - `parse(s: &str) -> Result<Self>`、`to_command(&self) -> String`、`with_fullscreen_off(&self) -> Self`、`with_local(&self, ip: &str) -> Self`、`with_remote(&self, ip: &str) -> Self`
  - `pub fn parse_log_file(path: &Path) -> Result<Vec<String>>`（按字节读，匹配 ASCII 模式 `\d{2}-\d{2} \d{2}:\d{2}:\d{2} (\{.*\})`，把 `"` 换成 `#`）
  - `pub fn intercept(argv: &[String], out_path: &Path) -> Result<()>`（取含 `{...}` 的最后一个参数，强制 fullscreen=0，写入 out_path）

**Review Focus 覆盖:** 第 2 条。

- [ ] **Step 1: 写失败测试（固定 Review Focus 第 2 条）**

断言：`parse(TEMPLATE)` 的 `decoder_name == "h264"`、`fullscreen == "0"`、`local == "172.18.36.132"`、`verity_port == "7788"`，且 `to_command() == TEMPLATE`；把模板中 `#fullscreen#:0` 换成 `#fullscreen#:1` 后 `parse(...).with_fullscreen_off().to_command() == TEMPLATE`；`with_local("10.0.0.2")` 只把 local 字段改成 `10.0.0.2`，`with_remote("229.1.1.1")` 同理且不改 verity_port。日志 fixture `tests/fixtures/screenrender_gbk.log` 含一行 GBK 中文前缀 + `24-05-30 17:21:01 {"decoderName":"h264","fullscreen":1,"local":"1.2.3.4","port":7778,"remote":"229.1.36.200","teacher_ip":0,"verityPort":7788}`，断言 `parse_log_file` 返回 1 条且 `#decoderName#:#h264#` 出现、`"` 不出现。`intercept` 测试用临时输出路径，断言文件内容含 `#fullscreen#:0`。

- [ ] **Step 2: 运行确认失败**

Run: `cargo test -p toolbox-core broadcast::`
Expected: 编译失败。

- [ ] **Step 3: 实现 broadcast.rs**

按 Interfaces 实现；日志按字节扫描后再把匹配段转为 UTF-8，避免引入 GBK 解码依赖；字段顺序固定为模板顺序。

- [ ] **Step 4: 运行测试通过**

Run: `cargo test -p toolbox-core broadcast::`
Expected: PASS。

- [ ] **Step 5: Commit**

`git commit -m "feat: structured broadcast command handling"`

---

### Task 5: 一言解析与学生端版本判断

**Files:** Create `crates/toolbox-core/src/yiyan.rs`, `crates/toolbox-core/src/student.rs`；Modify `crates/toolbox-core/src/lib.rs`

**Interfaces:**
- Consumes: `Result<T>`
- Produces:
  - `pub fn parse_yiyan(text: &str) -> Vec<String>`
  - `pub fn pick_yiyan(lines: &[String], index: usize) -> Option<&str>`
  - `pub fn guess_version(exe_name: &str) -> Option<u16>`（`LissHelper.exe`→109、`MultiClient.exe`→108、`MouseKeyBoradControl.exe`→105）
  - `pub fn default_student_paths() -> [&'static str; 3]`（上述三个 exe 名）

**Review Focus 覆盖:** 第 4 条。

- [ ] **Step 1: 写失败测试（固定 Review Focus 第 4 条）**

断言：`parse_yiyan("a^b^c") == ["a","b","c"]`；`parse_yiyan("a^b^") == ["a","b"]`（末尾 `^` 不产生空串）；`parse_yiyan("a\nb^c")` 保留句内换行，得到 `["a\nb","c"]`；`parse_yiyan("") == []`；`pick_yiyan(&lines, 1) == Some("b")`。版本断言三个 exe → 109/108/105，未知名 → None。

- [ ] **Step 2: 运行确认失败**

Run: `cargo test -p toolbox-core yiyan:: student::`
Expected: 编译失败。

- [ ] **Step 3: 实现 yiyan.rs 与 student.rs**

按 Interfaces 实现，不引入随机依赖（UI 负责选 index）。

- [ ] **Step 4: 运行测试通过**

Run: `cargo test -p toolbox-core yiyan:: student::`
Expected: PASS。

- [ ] **Step 5: Commit**

`git commit -m "feat: yiyan parsing and student version detection"`

---

### Task 6: 辅助脚本内容生成

**Files:** Create `crates/toolbox-core/src/scripts.rs`；Modify `crates/toolbox-core/src/lib.rs`

**Interfaces:**
- Consumes: `Result<T>`
- Produces:
  - `pub enum ScriptKind { K, Kv2, D, Net, Usb, Temp }`
  - `pub fn script_names() -> [&'static str; 6]`（`k.bat`, `d.bat`, `temp.bat`, `kv2.bat`, `net.bat`, `usb.bat`）
  - `pub fn script_content(kind: ScriptKind, student_path: &Path, student_exe: &str, del_multi_client: bool, logout: bool) -> String`
  - `pub const SCRIPT_DIR: &str = r"C:\Users\Administrator\prod"`

**Review Focus 覆盖:** 第 5 条（路径含空格）。

- [ ] **Step 1: 写失败测试（固定 Review Focus 第 5 条）**

断言：`script_names()` 恰好为上述 6 个名字且顺序一致；`script_content(ScriptKind::D, Path::new(r"C:\Program Files (x86)\Os-Easy\os-easy multicast teaching system\"), "MmcStudent.exe", true, true)` 包含 `cd /D "C:\Program Files (x86)\..."`（带引号）、`del /F /S LockKeyboard.dll`、`del /F /S MultiClient.exe`、`shutdown /l`；`logout=false` 时不含 `shutdown`；`script_content(ScriptKind::Net, ...)` 含 `taskkill /f /t /im MmcStudent.exe` 且含 `:a` 与 `goto a`；`ScriptKind::Usb` 含两次 `sc delete easyusbflt`。

- [ ] **Step 2: 运行确认失败**

Run: `cargo test -p toolbox-core scripts::`
Expected: 编译失败。

- [ ] **Step 3: 实现 scripts.rs**

生成 `.bat` 文本；所有学生端路径用引号包裹；不执行任何命令，只返回字符串。

- [ ] **Step 4: 运行测试通过**

Run: `cargo test -p toolbox-core scripts::`
Expected: PASS。

- [ ] **Step 5: Commit**

`git commit -m "feat: typed bat script generation"`

---

### Task 7: toolbox-sys —— 管理员、服务、进程、注册表、命令执行

**Files:** Create `crates/toolbox-sys/src/{lib,admin,service,process,registry,command}.rs`

**Interfaces:**
- Consumes: `Platform` trait（Task 2）
- Produces: `pub struct WinPlatform;` 实现 `Platform` 的 `is_admin`、`elevate`、`service_status`、`set_service`、`suspend_process`、`resume_process`、`terminate_process`、`write_registry_string`、`rename`、`copy`、`remove_file`、`run_script`；`pub fn build_script_command(path: &Path) -> Command`（参数 `/C` + 路径）。

**Review Focus 覆盖:** 第 5 条（启动提权）。

- [ ] **Step 1: 写失败测试（固定 Review Focus 第 5 条）**

`#[cfg(windows)]` 测试：`is_admin()` 不 panic（返回 bool）；`service_status("NoSuchService_M-toolbox-test")` 返回 `Ok(ServiceStatus::NotFound)`；`build_script_command(Path::new(r"C:\Users\Administrator\prod\d.bat"))` 的 `get_args()` 恰为 `["/C", r"C:\Users\Administrator\prod\d.bat"]`。另写 `#[ignore]` 的 `elevate` 手动验证用例，注释说明需非管理员终端执行并观察 UAC。

- [ ] **Step 2: 运行确认失败**

Run: `cargo test -p toolbox-sys --lib`
Expected: 编译失败，`WinPlatform` 未定义。

- [ ] **Step 3: 实现 sys 第一部分**

用 `windows` crate 逐项实现；每个 `unsafe` 块写一行注释说明为何必要；`set_service` 用服务控制管理器而非字符串 `sc` 命令；`suspend_process` / `resume_process` 用 `OpenProcess` + `SuspendThread` / `ResumeThread`；`terminate_process` 用 `TerminateProcess`。

- [ ] **Step 4: 运行测试通过**

Run: `cargo test -p toolbox-sys --lib`
Expected: PASS（ignored 用例不计）。

- [ ] **Step 5: Commit**

`git commit -m "feat: win32 platform wrappers part one"`

---

### Task 8: toolbox-sys —— 热键、截图与 5 个固定 DLL 调用

**Files:** Create `crates/toolbox-sys/src/{hotkey,screenshot,dll}.rs`；Modify `crates/toolbox-sys/src/lib.rs`

**Interfaces:**
- Consumes: `DllFunc`, `DllResult`（Task 2）、`Platform`（Task 2）
- Produces: 补齐 `Platform` 的 `register_hotkey`、`screenshot`、`call_dll`；`pub struct DllSpec { pub relative_path: &'static str, pub symbol: &'static str, pub func: DllFunc }`；`pub fn dll_functions() -> [DllSpec; 5]`。

- [ ] **Step 1: 写失败测试**

断言 `dll_functions()` 恰好为：`x64\easyusbctrl.dll`/`EasyUsb_StopWorking`/UsbStop、`x64\easyusbctrl.dll`/`EasyUsb_StartWorking`/UsbStart、`x64\easyusbctrl.dll`/`EasyUsb_IsWorking`/UsbIsWorking、`x64\OeNetlimit.dll`/`DisableInternet`/NetDisable、`x64\OeNetlimit.dll`/`EnableNet`/NetEnable，顺序一致。写 `#[ignore]` 的 Windows 集成用例：从配置学生端路径加载真实 DLL 调用 `NetEnable` 并检查返回值。

- [ ] **Step 2: 运行确认失败**

Run: `cargo test -p toolbox-sys --lib dll::`
Expected: 编译失败。

- [ ] **Step 3: 实现 sys 第二部分**

`call_dll` 用 `LoadLibraryW` + `GetProcAddress`，按 `DllFunc` 静态声明 `extern "system"` 签名；`UsbIsWorking` 用局部 `u32` 接收输出并返回 `DllResult::U32`，其余返回 `DllResult::I32`；返回非 0 时用 `FormatMessageW` 生成 `ToolError::Win32`。热键用 `RegisterHotKey`，截图用 GDI `BitBlt` 保存 BMP。

- [ ] **Step 4: 运行测试通过**

Run: `cargo test -p toolbox-sys --lib dll::` 与 `cargo check --workspace`
Expected: PASS；`cargo check` 无错误。

- [ ] **Step 5: Commit**

`git commit -m "feat: hotkeys, screenshot and fixed dll calls"`

---

### Task 9: core 操作编排（MockPlatform）

**Files:** Create `crates/toolbox-core/src/ops.rs`；Modify `crates/toolbox-core/src/lib.rs`

**Interfaces:**
- Consumes: `Platform`, `Config`, `ScriptKind`, `SCCMD`/广播模块（Task 2/3/4/6）
- Produces:
  - `pub struct Ops<P: Platform> { pub platform: P, pub config: Config }`
  - `set_service(&self, start: bool) -> Result<()>`（操作 `"MMPC"`）
  - `suspend_student(&self) -> Result<()>`、`resume_student(&self) -> Result<()>`
  - `replace_screenrender(&self, helper_source: &Path) -> Result<()>`、`restore_screenrender(&self) -> Result<()>`
  - `register_sticky_key(&self, kind: ScriptKind) -> Result<()>`
  - `check_first_launch(&mut self) -> Result<bool>`

**Review Focus 覆盖:** 第 3 条。

- [ ] **Step 1: 写失败测试（固定 Review Focus 第 3 条）**

用记录调用的 `MockPlatform`（只在本测试模块内定义）断言：`service_status` 返回 `Running` 时调用 `replace_screenrender` 得到 `Err`，且 `rename`/`copy` 调用次数为 0；`Stopped` 但 helper 路径不存在时同样 `Err` 且无文件操作；`Stopped` 且 helper 存在时依次调用 `rename(ScreenRender.exe→ScreenRender_Y.exe)`、`copy(helper→student_path)`、`rename(ScreenRender_Helper.exe→ScreenRender.exe)`。`restore_screenrender` 在 `ScreenRender_Y.exe` 不存在时返回 `Err`。`register_sticky_key(K)` 写入的注册表键为 `HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Image File Execution Options\sethc.exe`、值为 `Debugger`、数据以 `k.bat` 结尾。`check_first_launch` 首次返回 true 且写入时间。

- [ ] **Step 2: 运行确认失败**

Run: `cargo test -p toolbox-core ops::`
Expected: 编译失败。

- [ ] **Step 3: 实现 ops.rs**

严格按现版顺序编排；所有文件操作经 `Platform`，core 内不做 IO；拒绝条件不满足时返回 `ToolError::Cancelled`，不产生部分操作。

- [ ] **Step 4: 运行测试通过**

Run: `cargo test -p toolbox-core ops::`
Expected: PASS。

- [ ] **Step 5: Commit**

`git commit -m "feat: orchestration with mockable platform"`

---

### Task 10: UI 应用外壳、提示条与首次启动确认

**Files:** Create `crates/toolbox-ui/src/{lib,app,state}.rs`；Modify `src/main.rs`

**Interfaces:**
- Consumes: `Ops<WinPlatform>`、`ToolError`、`Config`（Task 3/7/9）
- Produces: `pub struct AppState { pub toast: Option<String>, pub confirm_autodesk_rename: bool, pub rx: Receiver<UiMessage> }`；`pub enum UiMessage { Toast(String), Error(ToolError) }`；`AppState::new(rx: Receiver<UiMessage>) -> Self`；`AppState::push_message(&mut self, UiMessage)`；`AppState::confirm_autodesk(&mut self, bool)`；`pub fn run(platform: WinPlatform)`。

- [ ] **Step 1: 写失败测试**

用 `std::sync::mpsc::channel()` 构造 `AppState::new(rx)` 后断言：`push_message(UiMessage::Toast("ok"))` 后 `toast == Some("ok")`；`push_message(UiMessage::Error(ToolError::InvalidCommand("坏命令".into())))` 后 toast 含 `坏命令`；`confirm_autodesk(true)` 后 `confirm_autodesk_rename == true` 且 toast 被清空。

- [ ] **Step 2: 运行确认失败**

Run: `cargo test -p toolbox-ui state::`
Expected: 编译失败。

- [ ] **Step 3: 实现 app.rs / state.rs / main.rs**

`main.rs` 先 `platform.is_admin()`，非管理员则 `platform.elevate()`；若 argv 含 `--intercept-scr`，调用 `broadcast::intercept(&args, Path::new(SCRIPT_DIR).join("SCCMD.txt"))` 后直接退出，不启动 GUI；否则加载配置，若 `check_first_launch()` 为 true 则显示 Autodesk 重命名确认框，确认后才执行重命名；最后调 `run(platform)` 进入 eframe，7 个 tab 先放空页。后台线程通过 `mpsc` 把 `UiMessage` 送回 UI。

- [ ] **Step 4: 运行测试与编译**

Run: `cargo test -p toolbox-ui state::` 与 `cargo check --workspace`
Expected: PASS。

- [ ] **Step 5: Commit**

`git commit -m "feat: egui shell, toast and first-launch confirmation"`

---

### Task 11: 页面组 A —— 进程管理、其他管理、广播管理

**Files:** Create `crates/toolbox-ui/src/pages/{mod,process,other,broadcast}.rs`

**Interfaces:**
- Consumes: `Ops<P>`、`AppState`、`ServiceStatus`
- Produces: `pub fn service_label(s: ServiceStatus) -> &'static str`；`pub fn replace_status_label(installed: bool) -> &'static str`；各页 `pub fn ui(ui: &mut egui::Ui, state: &mut AppState, ops: &Ops<WinPlatform>)`

- [ ] **Step 1: 写失败测试**

断言：`service_label(Running)=="正在运行"`、`Stopped=="未运行"`、`NotFound=="未知"`；`replace_status_label(true)=="已替换"`、`false=="未替换"`。

- [ ] **Step 2: 运行确认失败**

Run: `cargo test -p toolbox-ui pages::`
Expected: 编译失败。

- [ ] **Step 3: 实现三个页面**

按第 2 节映射接线：进程管理（服务状态/开关、挂起/恢复、重取路径、启动学生端、粘滞键注册、守护进程、Alt+X）；其他管理（删脚本、删驱动、三类恢复、网络/USB）；广播管理（替换/还原 SCR、读拦截命令、Ctrl+Alt+F / Alt+K / Alt+U）。所有操作结果通过 `AppState::push_message` 展示。

- [ ] **Step 4: 运行测试通过**

Run: `cargo test -p toolbox-ui pages::`
Expected: PASS。

- [ ] **Step 5: Commit**

`git commit -m "feat: process, other and broadcast pages"`

---

### Task 12: 页面组 B —— 广播命令、DLL工具、外观、关于

**Files:** Create `crates/toolbox-ui/src/pages/{command,dll,appearance,about}.rs`；Modify `crates/toolbox-ui/src/pages/mod.rs`

**Interfaces:**
- Consumes: `BroadcastCommand`、`Config`、`dll_functions()`、`parse_yiyan`
- Produces: `pub fn validate_ipv4(s: &str) -> Result<Ipv4Addr, String>`；`pub fn dll_button_labels() -> [&'static str; 5]`

- [ ] **Step 1: 写失败测试**

断言：`validate_ipv4("172.18.36.132")` 为 Ok；`"999.1.1.1"` 与 `"abc"` 为 Err；`dll_button_labels()` 恰为 `["关闭USB管控","启动USB管控","查询USB管控状态","开启网络管控","关闭网络管控"]`，且与 `dll_functions()` 一一对应。

- [ ] **Step 2: 运行确认失败**

Run: `cargo test -p toolbox-ui pages::`
Expected: 编译失败。

- [ ] **Step 3: 实现四个页面**

广播命令（教师机 IP 生成、完整命令粘贴与本地 IP 替换、从日志提取）；DLL工具（5 个固定按钮 → `Platform::call_dll`）；外观（背景/主题/透明度/一言/字体/清除历史路径，文件路径用 `rfd`）；关于（文本 + GitHub 链接）。

- [ ] **Step 4: 运行测试通过**

Run: `cargo test -p toolbox-ui pages::`
Expected: PASS。

- [ ] **Step 5: Commit**

`git commit -m "feat: command, dll, appearance and about pages"`

---

### Task 13: 发布脚本与整体验收

**Files:** Create `scripts/release.ps1`, `scripts/test-release.ps1`

**Interfaces:**
- Consumes: `resources/gp_net35.exe`、`scripts/check-unsafe.ps1`
- Produces: `scripts/release.ps1 -Root <dir>`（默认仓库根），校验 `<Root>/resources/gp_net35.exe.sha256` 与文件实际 SHA-256 一致；缺失哈希文件时报错并给出生成命令。哈希文件内容为 `Get-FileHash` 输出的第一列（64 位十六进制）。

- [ ] **Step 1: 写失败测试脚本**

创建 `scripts/test-release.ps1`：在临时目录造假资源文件与正确哈希，调用 `release.ps1 -Root <temp>` 断言退出 0；把哈希改成错误值断言退出 1；删掉哈希文件断言退出 1。

- [ ] **Step 2: 运行确认失败**

Run: `powershell -File scripts/test-release.ps1`
Expected: FAIL —— `release.ps1` 尚不存在。

- [ ] **Step 3: 实现 release.ps1**

接受 `-Root` 参数（默认仓库根）；用 `Get-FileHash -Algorithm SHA256` 比较；只校验哈希，不下载、不替换资源。

- [ ] **Step 4: 运行测试通过**

Run: `powershell -File scripts/test-release.ps1`
Expected: PASS。

- [ ] **Step 5: 整体验收**

Run: `cargo fmt --all -- --check`、`cargo clippy --workspace --all-targets -- -D warnings`、`cargo test --workspace`、`powershell -File scripts/check-unsafe.ps1`、`powershell -File scripts/release.ps1`
Expected: 全部通过（`release.ps1` 在维护者提供哈希文件前按设计失败一次，记录为已知前置条件）。
Windows 手动清单（需管理员）：非管理员启动能看到 UAC 提权；首次启动出现 Autodesk 重命名确认；停根服务后替换/还原 SCR；5 个 DLL 按钮可执行；旧 `ToolBoxConfig.json` 设置不丢。

- [ ] **Step 6: Commit**

`git commit -m "chore: release verification scripts"`

---

## 自检结果

- Spec 各节均有对应 Task：架构→1/2/7/8，页面→10/11/12，错误→2，配置→3，DLL→8，测试守门→1/13，构建→1/13，验收→13。
- Review Focus 5 条分别落在 Task 3/4/9/5/6/7 的 Step 1。
- 跨任务名称一致：`Platform`、`ToolError`、`Config`、`BroadcastCommand`、`ScriptKind`、`Ops<P>`、`AppState`、`DllFunc`、`DllResult`、`ServiceStatus`。
- 未覆盖项：真实学生端 DLL 行为需 Windows 手工验证（Task 8 的 `#[ignore]` 用例），已在 Task 13 手动清单中列出。
