use std::borrow::Cow;
use std::path::{Path, PathBuf};

use iced::font::{Family, Font};
use iced::widget::image::Handle;

/// Windows font files that contain Simplified Chinese glyphs, in preference
/// order. iced uses basic text shaping by default, which does not perform font
/// fallback, so the selected default font itself must cover Chinese.
const SYSTEM_CJK_FONTS: [&str; 4] = ["msyh.ttc", "simhei.ttf", "Deng.ttf", "simsun.ttc"];

/// Loads a font file and resolves the family name stored inside the TTF so the
/// registered font can actually be selected by iced.
pub fn load_font(path: &Path) -> Result<(Cow<'static, [u8]>, Font), String> {
    if !path.is_file() {
        return Err(format!("字体文件不存在：{}", path.display()));
    }
    let bytes =
        std::fs::read(path).map_err(|e| format!("读取字体文件失败：{}：{}", path.display(), e))?;
    let family = font_family(&bytes)?;
    let font = Font {
        family: Family::Name(family),
        ..Font::DEFAULT
    };
    Ok((Cow::Owned(bytes), font))
}

/// Reads the Unicode family name from a TrueType/OpenType font.
pub fn font_family(bytes: &[u8]) -> Result<&'static str, String> {
    let face =
        ttf_parser::Face::parse(bytes, 0).map_err(|error| format!("解析字体失败：{error}"))?;
    let family = face
        .names()
        .into_iter()
        .filter(|name| name.name_id == ttf_parser::name_id::FAMILY && name.is_unicode())
        .find_map(|name| name.to_string())
        .ok_or_else(|| "字体缺少 family name".to_string())?;
    Ok(Box::leak(family.into_boxed_str()))
}

/// Returns true when a font contains the common Chinese characters used by the
/// interface. iced's default basic shaping does not fall back to other fonts,
/// so a font without these glyphs renders Chinese text as tofu boxes.
pub fn font_supports_chinese(bytes: &[u8]) -> bool {
    const SAMPLE: [char; 5] = ['中', '文', '设', '置', '志'];

    ttf_parser::Face::parse(bytes, 0)
        .map(|face| {
            SAMPLE
                .iter()
                .all(|character| face.glyph_index(*character).is_some())
        })
        .unwrap_or(false)
}

/// Loads the first available Windows font with Chinese glyphs. This is used as
/// the default font (and as a fallback for unusable custom fonts), because
/// iced's built-in default family has no Chinese coverage on a typical Windows
/// installation.
pub fn default_cjk_font() -> Option<(Cow<'static, [u8]>, Font)> {
    let windows_dir = std::env::var_os("WINDIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(r"C:\Windows"));
    let fonts_dir = windows_dir.join("Fonts");

    SYSTEM_CJK_FONTS.iter().find_map(|file_name| {
        let path = fonts_dir.join(file_name);
        if !path.is_file() {
            return None;
        }

        match load_font(&path) {
            Ok((bytes, font)) if font_supports_chinese(&bytes) => Some((bytes, font)),
            _ => None,
        }
    })
}

/// Builds an image handle from a PNG/JPEG file on disk after checking that the
/// file really decodes, so a bad background is reported instead of silently
/// rendering nothing.
pub fn load_texture(path: &Path) -> Result<Handle, String> {
    if !path.is_file() {
        return Err(format!("背景图片不存在：{}", path.display()));
    }
    image::ImageReader::open(path)
        .map_err(|error| format!("读取背景图片失败：{}：{error}", path.display()))?
        .with_guessed_format()
        .map_err(|error| format!("识别背景图片格式失败：{}：{error}", path.display()))?
        .decode()
        .map_err(|error| format!("解码背景图片失败：{}：{error}", path.display()))?;
    Ok(Handle::from_path(path))
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use iced::font::Family;

    use crate::theme::{
        default_cjk_font, font_family, font_supports_chinese, load_font, load_texture,
    };

    #[test]
    fn load_font_missing_path_errors() {
        let path = Path::new(r"C:\no-such-font-toolbox.ttf");
        assert!(load_font(path).is_err());
    }

    #[test]
    fn invalid_font_bytes_are_rejected() {
        assert!(font_family(b"not a font").is_err());
    }

    #[test]
    fn load_font_reads_a_real_windows_font_family() {
        let path = Path::new(r"C:\Windows\Fonts\arial.ttf");
        if !path.is_file() {
            return;
        }
        match load_font(path) {
            Ok((bytes, font)) => {
                assert!(!bytes.is_empty());
                let name = format!("{:?}", font.family);
                assert!(name.to_lowercase().contains("arial"), "{name}");
            }
            Err(error) => panic!("font load failed: {error}"),
        }
    }

    #[test]
    fn load_font_reads_a_font_collection() {
        let path = Path::new(r"C:\Windows\Fonts\msyh.ttc");
        if !path.is_file() {
            return;
        }
        match load_font(path) {
            Ok((bytes, font)) => {
                assert!(font_supports_chinese(&bytes));
                let name = format!("{:?}", font.family);
                assert!(name.contains("YaHei"), "{name}");
            }
            Err(error) => panic!("font collection load failed: {error}"),
        }
    }

    #[test]
    fn font_supports_chinese_accepts_a_chinese_system_font() {
        let path = Path::new(r"C:\Windows\Fonts\msyh.ttc");
        if !path.is_file() {
            return;
        }
        let Ok(bytes) = std::fs::read(path) else {
            return;
        };
        assert!(font_supports_chinese(&bytes));
    }

    #[test]
    fn font_supports_chinese_rejects_a_latin_only_font() {
        let path = Path::new(r"C:\Windows\Fonts\arial.ttf");
        if !path.is_file() {
            return;
        }
        let Ok(bytes) = std::fs::read(path) else {
            return;
        };
        assert!(!font_supports_chinese(&bytes));
    }

    #[test]
    fn default_cjk_font_covers_chinese() {
        let Some((bytes, font)) = default_cjk_font() else {
            return;
        };
        assert!(font_supports_chinese(&bytes));
        match font.family {
            Family::Name(name) => assert!(!name.is_empty()),
            family => panic!("unexpected default font family: {family:?}"),
        }
    }

    #[test]
    fn load_texture_missing_path_is_reported() {
        let path = Path::new(r"C:\no-such-image-toolbox.png");
        assert!(load_texture(path).is_err());
    }

    #[test]
    fn load_texture_existing_image_returns_a_handle() {
        let path = std::env::temp_dir().join("os-easy-toolbox-bg.png");
        let image = image::RgbaImage::new(2, 2);
        if let Err(error) = image.save(&path) {
            panic!("failed to write test image: {error}");
        }
        assert!(load_texture(&path).is_ok());
        let _ = std::fs::remove_file(path);
    }

    #[test]
    fn load_texture_rejects_a_file_that_is_not_an_image() {
        let path = std::env::temp_dir().join("os-easy-toolbox-bg-invalid.png");
        if let Err(error) = std::fs::write(&path, b"not an image") {
            panic!("failed to write test file: {error}");
        }
        assert!(load_texture(&path).is_err());
        let _ = std::fs::remove_file(path);
    }
}
