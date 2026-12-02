# AGENTS.md

本项目是一个仅适用于 Windows 的 Flet 图形界面程序，用于解除/移除「噢易（OsEasy）」机房学生端的限制。全部代码都在 `src/` 下；仓库中没有构建配置、CI、测试套件，也没有 `opencode.json`。

## 结构与入口

- `src/REmainv3.py` —— 程序入口。只有一个 `Ui` 类，其 `SWC_MainPages_*` 方法对应各个界面页，文件末尾是 `ft.app(target=ToolBox.main)`。
- `src/remain.py` —— 后端辅助代码，通过 `from remain import *` 整体导入。包含 `ToolBoxCfg`、DLL 调用、生成的 `.bat` 脚本、进程/服务控制。它通过模块全局变量 `Ui_Class` 回调界面，该变量在 `Ui.main` 里由 `pass_ui_class(self)` 赋值；在 `main` 运行之前调用这些后端函数会因 `None` 而失败。
- `src/Fake_SCR.py` —— 独立的 `ScreenRender.exe` 替身：改写拦截到的广播命令（`#fullscreen#:1` → `0`），并写入 `C:\Users\Administrator\prod\SCCMD.txt`。

## 运行与验证

- Python >= 3.10.9；Flet 锁定为 0.18.0（`src/requirements.txt`）。该文件有两处问题：`remain.py` 导入了 `pygetwindow`，但依赖表里没有；最后一行 `python_version >= "3.10.9"` 不是合法的依赖声明（已用 pip 解析器验证会报错）——把它当作版本说明，不要当成包。
- 运行 `python src/REmainv3.py` 会在导入时触发 `run_upto_admin()`：通过 `ShellExecuteW(..., "runas", ...)` 申请 UAC 提权，随后原进程退出。所以会弹出提权提示；在非管理员终端里"什么都没发生"是正常的。代码中硬编码了 `Administrator` 路径，换其他 Windows 用户或在 Linux/macOS 上无法运行。
- 导入 `remain.py` 会立即创建 `C:\Users\Administrator\prod` 和 `C:\Backups`。轻量冒烟检查：在 `src/` 下执行 `python -c "import remain"`。仓库没有统一的测试/lint 命令，不要凭空编造。
- 首次启动（以 `C:\ToolBoxConfig.json` 中的 `first_launch_time` 为标记）会把 `C:\Program Files\Autodesk\Autodesk Sync\AdSyncNamespace.dll` 重命名为 `.bak`，以规避 Qt/Autodesk 的 DLL 冲突。这是有意设计，不是冗余代码。

## 硬编码状态与缺失资源

- 配置文件：`C:\ToolBoxConfig.json`（JSON）。键包括 `first_launch_time`、`yiyan`/`fort`/`bg`、`fontPath`/`bgPath`/`yiyanPath`、`studentPath`、`studentExeName`、`studentPath_have_been_modified`、`studentClientVer`。`get_config_key_data`/`set_config_key_data` 实际是 `get_style_path`/`set_style_path` 的别名。
- 生成的辅助脚本（`k.bat`、`kv2.bat`、`d.bat`、`net.bat`、`usb.bat`、`temp.bat`）放在 `C:\Users\Administrator\prod`，备份放在 `C:\Backups`。学生端默认路径为 `C:\Program Files (x86)\Os-Easy\os-easy multicast teaching system\`，默认进程名 `Student.exe`（v10.9.1+ 改为 `MmcStudent.exe`，运行时自动检测）。
- `resources/gp_net35.exe`（GodPotato 提权工具）在开发环境下应位于 `resources/`，PyInstaller 打包后位于 `sys._MEIPASS/resources/`，但 `resources/` 目录并未纳入仓库，需另行提供。
- 默认字体为 `C:\Windows\Fonts\simhei.ttf`。`README.md` 记录了与版本相关的行为说明（V10.8.2.4411 / V10.9.0.4881）；`外部一言格式说明.md` 定义了外部「一言」文本格式（用 `^` 分隔、末尾不能有 `^`、句子内可换行）。
