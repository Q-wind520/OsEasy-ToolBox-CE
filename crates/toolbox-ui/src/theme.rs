use std::path::Path;

use eframe::egui;

pub fn load_texture(ctx: &egui::Context, path: &Path) -> Result<egui::TextureHandle, String> {
    let decoded = image::open(path).map_err(|error| error.to_string())?;
    let rgba = decoded.to_rgba8();
    let (width, height) = rgba.dimensions();
    let color =
        egui::ColorImage::from_rgba_unmultiplied([width as usize, height as usize], rgba.as_raw());
    Ok(ctx.load_texture(
        path.display().to_string(),
        color,
        egui::TextureOptions::LINEAR,
    ))
}

pub fn install_font(ctx: &egui::Context, path: &Path) -> Result<(), String> {
    let bytes = std::fs::read(path).map_err(|error| error.to_string())?;
    let mut fonts = egui::FontDefinitions::default();
    fonts.font_data.insert(
        "custom".to_owned(),
        egui::FontData::from_owned(bytes).into(),
    );
    fonts
        .families
        .entry(egui::FontFamily::Proportional)
        .or_default()
        .insert(0, "custom".to_owned());
    fonts
        .families
        .entry(egui::FontFamily::Monospace)
        .or_default()
        .insert(0, "custom".to_owned());
    ctx.set_fonts(fonts);
    Ok(())
}

pub fn reset_font(ctx: &egui::Context) {
    ctx.set_fonts(egui::FontDefinitions::default());
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use crate::theme::{install_font, load_texture};

    #[test]
    fn missing_image_path_is_reported() {
        let ctx = egui::Context::default();
        assert!(load_texture(&ctx, Path::new(r"C:\no-such-image-toolbox.png")).is_err());
    }

    #[test]
    fn generated_png_loads_as_texture() {
        let ctx = egui::Context::default();
        let path = std::env::temp_dir().join("os-easy-toolbox-bg-test.png");
        let image = image::RgbaImage::from_pixel(1, 1, image::Rgba([255, 0, 0, 255]));
        match image.save(&path) {
            Ok(()) => {}
            Err(e) => panic!("fixture save failed: {e}"),
        }
        let result = load_texture(&ctx, &path);
        let _ = std::fs::remove_file(&path);
        assert!(result.is_ok(), "{:?}", result.err());
    }

    #[test]
    fn missing_font_path_is_reported() {
        let ctx = egui::Context::default();
        assert!(install_font(&ctx, Path::new(r"C:\no-such-font-toolbox.ttf")).is_err());
    }
}
