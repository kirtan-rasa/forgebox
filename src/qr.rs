use image::imageops::{self, FilterType};
use image::{Rgba, RgbaImage};
use qrcode::{Color, EcLevel, QrCode};
use std::path::PathBuf;

const QUIET_ZONE_MODULES: usize = 4;
const MAX_LOGO_BYTES: u64 = 8 * 1024 * 1024;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum QrDotStyle {
    Square,
    Rounded,
    Dots,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum QrErrorCorrection {
    Medium,
    Quartile,
    High,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct QrCodeOptions {
    pub payload: String,
    pub foreground: [u8; 4],
    pub background: [u8; 4],
    pub dot_style: QrDotStyle,
    pub error_correction: QrErrorCorrection,
    pub logo_path: Option<PathBuf>,
}

impl Default for QrCodeOptions {
    fn default() -> Self {
        Self {
            payload: String::new(),
            foreground: [12, 46, 68, 255],
            background: [255, 255, 255, 255],
            dot_style: QrDotStyle::Rounded,
            error_correction: QrErrorCorrection::Medium,
            logo_path: None,
        }
    }
}

impl QrCodeOptions {
    fn ec_level(&self) -> EcLevel {
        if self.logo_path.is_some() {
            return EcLevel::H;
        }
        match self.error_correction {
            QrErrorCorrection::Medium => EcLevel::M,
            QrErrorCorrection::Quartile => EcLevel::Q,
            QrErrorCorrection::High => EcLevel::H,
        }
    }
}

/// Render a local, static QR code as an RGBA image.
///
/// Functional modules (finder, timing, alignment, and format patterns) remain
/// square. Only data modules receive the selected decorative shape.
pub fn render_qr(options: &QrCodeOptions, requested_size: u32) -> Result<RgbaImage, String> {
    let payload = options.payload.trim();
    if payload.is_empty() {
        return Err("Enter the information to encode in the QR code.".into());
    }
    if requested_size < 128 {
        return Err("QR output size must be at least 128 pixels.".into());
    }

    let code = QrCode::with_error_correction_level(payload.as_bytes(), options.ec_level())
        .map_err(|error| format!("Could not encode this content as a QR code: {error}"))?;
    let modules = code.width();
    let total_modules = modules + QUIET_ZONE_MODULES * 2;
    let module_px = (requested_size as usize / total_modules).max(1);
    if module_px < 2 {
        return Err("This QR code contains too much data for a clean image. Shorten the content or use a shorter link.".into());
    }

    let side = (total_modules * module_px) as u32;
    let foreground = Rgba(options.foreground);
    let background = Rgba(options.background);
    let mut image = RgbaImage::from_pixel(side, side, background);
    let colors = code.to_colors();

    for y in 0..modules {
        for x in 0..modules {
            if colors[y * modules + x] != Color::Dark {
                continue;
            }

            let left = ((x + QUIET_ZONE_MODULES) * module_px) as u32;
            let top = ((y + QUIET_ZONE_MODULES) * module_px) as u32;
            let functional = code.is_functional(x, y);

            if functional || options.dot_style == QrDotStyle::Square {
                fill_rect(&mut image, left, top, module_px as u32, foreground);
            } else {
                match options.dot_style {
                    QrDotStyle::Square => fill_rect(&mut image, left, top, module_px as u32, foreground),
                    QrDotStyle::Rounded => {
                        fill_rounded_rect(&mut image, left, top, module_px as u32, foreground);
                    }
                    QrDotStyle::Dots => {
                        fill_circle(
                            &mut image,
                            left + module_px as u32 / 2,
                            top + module_px as u32 / 2,
                            (module_px as u32 * 42 / 100).max(1),
                            foreground,
                        );
                    }
                }
            }
        }
    }

    if let Some(path) = &options.logo_path {
        add_center_logo(&mut image, path, background)?;
    }

    Ok(image)
}

fn fill_rect(image: &mut RgbaImage, left: u32, top: u32, side: u32, color: Rgba<u8>) {
    for y in top..top + side {
        for x in left..left + side {
            image.put_pixel(x, y, color);
        }
    }
}

fn fill_rounded_rect(image: &mut RgbaImage, left: u32, top: u32, side: u32, color: Rgba<u8>) {
    let radius = (side / 4).max(1);
    let radius_sq = (radius * radius) as i64;
    for y in 0..side {
        for x in 0..side {
            let nearest_x = if x < radius { radius } else if x >= side - radius { side - radius - 1 } else { x };
            let nearest_y = if y < radius { radius } else if y >= side - radius { side - radius - 1 } else { y };
            let dx = x as i64 - nearest_x as i64;
            let dy = y as i64 - nearest_y as i64;
            if dx * dx + dy * dy <= radius_sq {
                image.put_pixel(left + x, top + y, color);
            }
        }
    }
}

fn fill_circle(image: &mut RgbaImage, center_x: u32, center_y: u32, radius: u32, color: Rgba<u8>) {
    let radius_sq = (radius * radius) as i64;
    let left = center_x.saturating_sub(radius);
    let top = center_y.saturating_sub(radius);
    let right = (center_x + radius + 1).min(image.width());
    let bottom = (center_y + radius + 1).min(image.height());
    for y in top..bottom {
        for x in left..right {
            let dx = x as i64 - center_x as i64;
            let dy = y as i64 - center_y as i64;
            if dx * dx + dy * dy <= radius_sq {
                image.put_pixel(x, y, color);
            }
        }
    }
}

fn add_center_logo(image: &mut RgbaImage, path: &PathBuf, background: Rgba<u8>) -> Result<(), String> {
    let metadata = std::fs::metadata(path)
        .map_err(|error| format!("Could not read the selected QR logo: {error}"))?;
    if metadata.len() > MAX_LOGO_BYTES {
        return Err("The QR logo image is larger than 8 MB.".into());
    }

    let decoded = image::open(path)
        .map_err(|error| format!("Could not load the QR logo image: {error}"))?;
    let box_side = (image.width().min(image.height()) * 22 / 100).max(24);
    let logo_side = (box_side * 78 / 100).max(16);
    let logo = decoded.thumbnail(logo_side, logo_side).to_rgba8();

    let left = (image.width() - box_side) / 2;
    let top = (image.height() - box_side) / 2;
    fill_rounded_rect(image, left, top, box_side, background);

    let logo_left = (image.width() - logo.width()) / 2;
    let logo_top = (image.height() - logo.height()) / 2;
    imageops::overlay(image, &logo, logo_left as i64, logo_top as i64);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{render_qr, QrCodeOptions, QrDotStyle};

    #[test]
    fn qr_renderer_creates_a_square_image_with_a_quiet_zone() {
        let options = QrCodeOptions {
            payload: "https://example.com/forgebox".into(),
            ..QrCodeOptions::default()
        };
        let image = render_qr(&options, 512).expect("render QR");
        assert_eq!(image.width(), image.height());
        assert!(image.width() >= 128);
        assert_eq!(image.get_pixel(0, 0).0, options.background);
    }

    #[test]
    fn qr_renderer_supports_all_data_module_styles() {
        for dot_style in [QrDotStyle::Square, QrDotStyle::Rounded, QrDotStyle::Dots] {
            let options = QrCodeOptions {
                payload: "WIFI:T:WPA;S:ForgeBox;P:local-only;;".into(),
                dot_style,
                ..QrCodeOptions::default()
            };
            assert!(render_qr(&options, 512).is_ok());
        }
    }

    #[test]
    fn qr_renderer_rejects_empty_payloads() {
        assert!(render_qr(&QrCodeOptions::default(), 512).is_err());
    }
}
