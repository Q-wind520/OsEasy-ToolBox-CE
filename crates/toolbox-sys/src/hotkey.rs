use toolbox_core::{Result, ToolError};
use windows::Win32::UI::Input::KeyboardAndMouse::{RegisterHotKey, HOT_KEY_MODIFIERS};

pub fn register_hotkey(id: u32, mods: u32, vk: u32) -> Result<()> {
    // SAFETY: RegisterHotKey 只接受数值参数，不解引用任何调用方指针。
    let registered = unsafe { RegisterHotKey(None, id as i32, HOT_KEY_MODIFIERS(mods), vk) };
    match registered {
        Ok(()) => Ok(()),
        Err(_) => Err(ToolError::Win32 {
            op: "RegisterHotKey",
            code: -1,
        }),
    }
}
