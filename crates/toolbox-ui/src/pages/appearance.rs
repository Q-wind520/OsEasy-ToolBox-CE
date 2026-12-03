use crate::state::{AppState, UiMessage};
use iced::widget::{button, column, row, slider, text};
use iced::Element;

pub fn opacity_percent(opacity: f32) -> u8 {
    (opacity.clamp(0.0, 1.0) * 100.0).round() as u8
}

pub fn view(state: &AppState) -> Element<'_, UiMessage> {
    let light = button("浅色主题").on_press(UiMessage::ThemeChanged(true));
    let light = if state.theme_light {
        light.style(button::primary)
    } else {
        light.style(button::secondary)
    };
    let dark = button("深色主题").on_press(UiMessage::ThemeChanged(false));
    let dark = if state.theme_light {
        dark.style(button::secondary)
    } else {
        dark.style(button::primary)
    };

    let font_path = state
        .font_path
        .as_deref()
        .map(|path| path.to_string_lossy().to_string())
        .unwrap_or_else(|| "系统默认（自动匹配中文字体）".to_string());
    let bg_path = state
        .bg_path
        .as_deref()
        .map(|path| path.to_string_lossy().to_string())
        .unwrap_or_else(|| "未设置".to_string());

    column![
        text("外观设置").size(20),
        text("主题").size(14),
        row![light, dark].spacing(8),
        text("背景不透明度").size(14),
        slider(
            0u8..=100u8,
            opacity_percent(state.bg_opacity),
            move |value| UiMessage::OpacityChanged(f32::from(value) / 100.0)
        )
        .on_release(UiMessage::OpacityReleased),
        text(format!("当前不透明度：{:.2}", state.bg_opacity)).size(12),
        text(format!("显示字体：{font_path}")).size(12),
        text(format!("背景图片：{bg_path}")).size(12),
        row![
            button("更换显示字体").on_press(UiMessage::PickFont),
            button("更换背景图片").on_press(UiMessage::PickBackground),
        ]
        .spacing(8),
        button("清除历史路径记忆").on_press(UiMessage::ClearAppearance),
    ]
    .spacing(10)
    .into()
}

#[cfg(test)]
mod tests {
    use crate::pages::appearance::opacity_percent;

    #[test]
    fn opacity_percent_clamps_and_rounds() {
        assert_eq!(opacity_percent(0.0), 0);
        assert_eq!(opacity_percent(0.25), 25);
        assert_eq!(opacity_percent(0.999), 100);
        assert_eq!(opacity_percent(-1.0), 0);
        assert_eq!(opacity_percent(2.0), 100);
    }
}
