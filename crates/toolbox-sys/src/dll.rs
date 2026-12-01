use std::path::Path;

use toolbox_core::{DllFunc, DllResult, Result, ToolError};
use windows::core::{HSTRING, PCSTR};
use windows::Win32::Foundation::FreeLibrary;
use windows::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryW};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DllSpec {
    pub relative_path: &'static str,
    pub symbol: &'static str,
    pub func: DllFunc,
}

pub fn dll_functions() -> [DllSpec; 5] {
    [
        DllSpec {
            relative_path: r"x64\easyusbctrl.dll",
            symbol: "EasyUsb_StopWorking",
            func: DllFunc::UsbStop,
        },
        DllSpec {
            relative_path: r"x64\easyusbctrl.dll",
            symbol: "EasyUsb_StartWorking",
            func: DllFunc::UsbStart,
        },
        DllSpec {
            relative_path: r"x64\easyusbctrl.dll",
            symbol: "EasyUsb_IsWorking",
            func: DllFunc::UsbIsWorking,
        },
        DllSpec {
            relative_path: r"x64\OeNetlimit.dll",
            symbol: "DisableInternet",
            func: DllFunc::NetDisable,
        },
        DllSpec {
            relative_path: r"x64\OeNetlimit.dll",
            symbol: "EnableNet",
            func: DllFunc::NetEnable,
        },
    ]
}

type NoArgFn = unsafe extern "system" fn() -> i32;
type OutArgFn = unsafe extern "system" fn(*mut u32) -> i32;

pub fn call_dll(dll_path: &Path, func: DllFunc) -> Result<DllResult> {
    let spec = dll_functions()
        .into_iter()
        .find(|s| s.func == func)
        .ok_or_else(|| ToolError::InvalidCommand("未知 DLL 函数".into()))?;
    let module_path = HSTRING::from(dll_path.to_string_lossy().as_ref());
    let symbol = PCSTR::from_raw(spec.symbol.as_ptr());

    unsafe {
        // SAFETY: DLL 路径来自配置，加载失败立即返回；句柄在离开作用域前释放。
        let module =
            LoadLibraryW(&module_path).map_err(|e| crate::util::map_win32("LoadLibraryW", e))?;
        let address = GetProcAddress(module, symbol);
        if address.is_none() {
            let _ = FreeLibrary(module);
            return Err(ToolError::Win32 {
                op: spec.symbol,
                code: 127,
            });
        }
        let address = match address {
            Some(a) => a,
            None => {
                return Err(ToolError::Win32 {
                    op: spec.symbol,
                    code: 127,
                })
            }
        };

        let outcome = if func == DllFunc::UsbIsWorking {
            // SAFETY: 函数签名由白名单固定，输出缓冲区是本栈帧内的局部 u32。
            let function: OutArgFn = std::mem::transmute(address);
            let mut output: u32 = 0;
            let code = function(&mut output);
            if code != 0 {
                Err(ToolError::Win32 {
                    op: spec.symbol,
                    code,
                })
            } else {
                Ok(DllResult::U32(output))
            }
        } else {
            // SAFETY: 函数签名由白名单固定，不接受任何调用方提供的参数。
            let function: NoArgFn = std::mem::transmute(address);
            let code = function();
            if code != 0 {
                Err(ToolError::Win32 {
                    op: spec.symbol,
                    code,
                })
            } else {
                Ok(DllResult::I32(code))
            }
        };
        let _ = FreeLibrary(module);
        outcome
    }
}

#[cfg(test)]
mod tests {
    use toolbox_core::DllFunc;

    use crate::dll::{dll_functions, DllSpec};

    #[test]
    fn dll_function_table_has_exactly_five_fixed_calls() {
        assert_eq!(
            dll_functions(),
            [
                DllSpec {
                    relative_path: r"x64\easyusbctrl.dll",
                    symbol: "EasyUsb_StopWorking",
                    func: DllFunc::UsbStop
                },
                DllSpec {
                    relative_path: r"x64\easyusbctrl.dll",
                    symbol: "EasyUsb_StartWorking",
                    func: DllFunc::UsbStart
                },
                DllSpec {
                    relative_path: r"x64\easyusbctrl.dll",
                    symbol: "EasyUsb_IsWorking",
                    func: DllFunc::UsbIsWorking
                },
                DllSpec {
                    relative_path: r"x64\OeNetlimit.dll",
                    symbol: "DisableInternet",
                    func: DllFunc::NetDisable
                },
                DllSpec {
                    relative_path: r"x64\OeNetlimit.dll",
                    symbol: "EnableNet",
                    func: DllFunc::NetEnable
                },
            ]
        );
    }

    #[test]
    #[ignore = "需要真实学生端 DLL 与管理员权限"]
    fn net_enable_works_against_real_dll() {
        use crate::WinPlatform;
        use std::path::Path;
        use toolbox_core::Platform;
        let dll = Path::new(toolbox_core::DEFAULT_STUDENT_PATH).join(r"x64\OeNetlimit.dll");
        match WinPlatform.call_dll(&dll, DllFunc::NetEnable) {
            Ok(_) => {}
            Err(e) => panic!("call failed: {e}"),
        }
    }
}
