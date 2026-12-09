use super::theme::*;
use crate::qr::{render_qr, QrCodeOptions, QrDotStyle, QrErrorCorrection};
use eframe::egui::{self, Color32, RichText, Stroke, TextureHandle, Vec2};
use std::path::PathBuf;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum QrContentType {
    Website,
    Text,
    Wifi,
    Email,
    Sms,
    Phone,
    Contact,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum WifiSecurity {
    Wpa,
    Wep,
    None,
}

pub(super) struct QrCodeEditor {
    content_type: QrContentType,
    website: String,
    text: String,
    wifi_name: String,
    wifi_password: String,
    wifi_security: WifiSecurity,
    wifi_hidden: bool,
    email: String,
    email_subject: String,
    email_body: String,
    sms_number: String,
    sms_message: String,
    phone_number: String,
    contact_name: String,
    contact_phone: String,
    contact_email: String,
    contact_organization: String,
    contact_website: String,
    foreground: Color32,
    background: Color32,
    dot_style: QrDotStyle,
    error_correction: QrErrorCorrection,
    logo_path: Option<PathBuf>,
    preview_key: Option<QrCodeOptions>,
    preview_texture: Option<TextureHandle>,
    preview_error: Option<String>,
}

impl Default for QrCodeEditor {
    fn default() -> Self {
        Self {
            content_type: QrContentType::Website,
            website: String::new(),
            text: String::new(),
            wifi_name: String::new(),
            wifi_password: String::new(),
            wifi_security: WifiSecurity::Wpa,
            wifi_hidden: false,
            email: String::new(),
            email_subject: String::new(),
            email_body: String::new(),
            sms_number: String::new(),
            sms_message: String::new(),
            phone_number: String::new(),
            contact_name: String::new(),
            contact_phone: String::new(),
            contact_email: String::new(),
            contact_organization: String::new(),
            contact_website: String::new(),
            foreground: Color32::from_rgb(12, 46, 68),
            background: Color32::WHITE,
            dot_style: QrDotStyle::Rounded,
            error_correction: QrErrorCorrection::Medium,
            logo_path: None,
            preview_key: None,
            preview_texture: None,
            preview_error: None,
        }
    }
}

impl QrCodeEditor {
    pub(super) fn reset(&mut self) {
        *self = Self::default();
    }

    pub(super) fn set_logo(&mut self, path: Option<PathBuf>) {
        self.logo_path = path;
        self.preview_key = None;
    }

    pub(super) fn options(&self) -> Result<QrCodeOptions, String> {
        let payload = self.build_payload()?;
        Ok(QrCodeOptions {
            payload,
            foreground: self.foreground.to_array(),
            background: self.background.to_array(),
            dot_style: self.dot_style,
            error_correction: if self.logo_path.is_some() {
                QrErrorCorrection::High
            } else {
                self.error_correction
            },
            logo_path: self.logo_path.clone(),
        })
    }

    pub(super) fn render(&mut self, ui: &mut egui::Ui, dialog_open: bool) -> bool {
        self.refresh_preview(ui.ctx());

        ui.label(RichText::new("Choose what the QR code should contain. Everything is encoded locally on this device.").size(12.5).color(MUTED));
        ui.add_space(8.0);
        self.render_type_picker(ui);
        ui.add_space(12.0);

        let mut choose_logo = false;
        let available_width = ui.available_width();
        if available_width >= 720.0 {
            ui.columns(2, |columns| {
                self.render_content(&mut columns[0]);
                choose_logo = self.render_design(&mut columns[1], dialog_open);
            });
        } else {
            self.render_content(ui);
            ui.add_space(12.0);
            choose_logo = self.render_design(ui, dialog_open);
        }
        choose_logo
    }

    fn render_type_picker(&mut self, ui: &mut egui::Ui) {
        ui.horizontal_wrapped(|ui| {
            for (kind, label) in [
                (QrContentType::Website, "Website"),
                (QrContentType::Text, "Text"),
                (QrContentType::Wifi, "Wi-Fi"),
                (QrContentType::Email, "Email"),
                (QrContentType::Sms, "SMS"),
                (QrContentType::Phone, "Phone"),
                (QrContentType::Contact, "Contact"),
            ] {
                ui.selectable_value(&mut self.content_type, kind, label);
            }
        });
    }

    fn render_content(&mut self, ui: &mut egui::Ui) {
        egui::Frame::none()
            .fill(CARD)
            .stroke(Stroke::new(1.0, BORDER_SUBTLE))
            .rounding(7.0)
            .inner_margin(egui::Margin::same(13.0))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(RichText::new("CONTENT").strong().size(10.5).color(CYAN));
                ui.add_space(9.0);
                match self.content_type {
                    QrContentType::Website => {
                        ui.label(RichText::new("Website address").size(12.0).color(TEXT_SECONDARY));
                        ui.add(egui::TextEdit::singleline(&mut self.website)
                            .desired_width(ui.available_width())
                            .hint_text("https://example.com"));
                        ui.label(RichText::new("You can paste a full link or enter a domain. Missing https:// is added automatically.").size(10.5).color(MUTED));
                    }
                    QrContentType::Text => {
                        ui.label(RichText::new("Your text").size(12.0).color(TEXT_SECONDARY));
                        ui.add(egui::TextEdit::multiline(&mut self.text)
                            .desired_width(ui.available_width())
                            .desired_rows(7)
                            .hint_text("Write anything you want to share…"));
                    }
                    QrContentType::Wifi => {
                        ui.label(RichText::new("Network name (SSID)").size(12.0).color(TEXT_SECONDARY));
                        ui.add(egui::TextEdit::singleline(&mut self.wifi_name)
                            .desired_width(ui.available_width())
                            .hint_text("My Wi-Fi"));
                        ui.add_space(6.0);
                        ui.label(RichText::new("Security").size(12.0).color(TEXT_SECONDARY));
                        egui::ComboBox::from_id_salt("qr-wifi-security")
                            .selected_text(match self.wifi_security {
                                WifiSecurity::Wpa => "WPA / WPA2 / WPA3",
                                WifiSecurity::Wep => "WEP",
                                WifiSecurity::None => "No password",
                            })
                            .width(ui.available_width())
                            .show_ui(ui, |ui| {
                                ui.selectable_value(&mut self.wifi_security, WifiSecurity::Wpa, "WPA / WPA2 / WPA3");
                                ui.selectable_value(&mut self.wifi_security, WifiSecurity::Wep, "WEP");
                                ui.selectable_value(&mut self.wifi_security, WifiSecurity::None, "No password");
                            });
                        if self.wifi_security != WifiSecurity::None {
                            ui.add_space(6.0);
                            ui.label(RichText::new("Password").size(12.0).color(TEXT_SECONDARY));
                            ui.add(egui::TextEdit::singleline(&mut self.wifi_password)
                                .password(true)
                                .desired_width(ui.available_width())
                                .hint_text("Network password"));
                        }
                        ui.checkbox(&mut self.wifi_hidden, "Hidden network");
                        ui.label(RichText::new("Scanning this code lets a supported phone join the network without typing its credentials.").size(10.5).color(MUTED));
                    }
                    QrContentType::Email => {
                        ui.label(RichText::new("Email address").size(12.0).color(TEXT_SECONDARY));
                        ui.add(egui::TextEdit::singleline(&mut self.email)
                            .desired_width(ui.available_width())
                            .hint_text("hello@example.com"));
                        ui.add_space(6.0);
                        ui.label(RichText::new("Subject").size(12.0).color(TEXT_SECONDARY));
                        ui.add(egui::TextEdit::singleline(&mut self.email_subject)
                            .desired_width(ui.available_width())
                            .hint_text("Optional subject"));
                        ui.add_space(6.0);
                        ui.label(RichText::new("Message").size(12.0).color(TEXT_SECONDARY));
                        ui.add(egui::TextEdit::multiline(&mut self.email_body)
                            .desired_width(ui.available_width())
                            .desired_rows(4)
                            .hint_text("Optional message"));
                    }
                    QrContentType::Sms => {
                        ui.label(RichText::new("Phone number").size(12.0).color(TEXT_SECONDARY));
                        ui.add(egui::TextEdit::singleline(&mut self.sms_number)
                            .desired_width(ui.available_width())
                            .hint_text("+1 555 123 4567"));
                        ui.add_space(6.0);
                        ui.label(RichText::new("Message").size(12.0).color(TEXT_SECONDARY));
                        ui.add(egui::TextEdit::multiline(&mut self.sms_message)
                            .desired_width(ui.available_width())
                            .desired_rows(4)
                            .hint_text("Optional message"));
                    }
                    QrContentType::Phone => {
                        ui.label(RichText::new("Phone number").size(12.0).color(TEXT_SECONDARY));
                        ui.add(egui::TextEdit::singleline(&mut self.phone_number)
                            .desired_width(ui.available_width())
                            .hint_text("+1 555 123 4567"));
                        ui.label(RichText::new("Scanning this code opens the phone app with the number ready to call.").size(10.5).color(MUTED));
                    }
                    QrContentType::Contact => {
                        ui.label(RichText::new("Name").size(12.0).color(TEXT_SECONDARY));
                        ui.add(egui::TextEdit::singleline(&mut self.contact_name)
                            .desired_width(ui.available_width())
                            .hint_text("Alex Morgan"));
                        ui.add_space(6.0);
                        ui.label(RichText::new("Phone").size(12.0).color(TEXT_SECONDARY));
                        ui.add(egui::TextEdit::singleline(&mut self.contact_phone)
                            .desired_width(ui.available_width())
                            .hint_text("Optional phone number"));
                        ui.add_space(6.0);
                        ui.label(RichText::new("Email").size(12.0).color(TEXT_SECONDARY));
                        ui.add(egui::TextEdit::singleline(&mut self.contact_email)
                            .desired_width(ui.available_width())
                            .hint_text("Optional email"));
                        ui.add_space(6.0);
                        ui.label(RichText::new("Organization").size(12.0).color(TEXT_SECONDARY));
                        ui.add(egui::TextEdit::singleline(&mut self.contact_organization)
                            .desired_width(ui.available_width())
                            .hint_text("Optional organization"));
                        ui.add_space(6.0);
                        ui.label(RichText::new("Website").size(12.0).color(TEXT_SECONDARY));
                        ui.add(egui::TextEdit::singleline(&mut self.contact_website)
                            .desired_width(ui.available_width())
                            .hint_text("Optional website"));
                    }
                }

                if let Err(error) = self.build_payload() {
                    if self.has_any_input() {
                        ui.add_space(8.0);
                        ui.colored_label(RED, error);
                    }
                }
            });
    }

    fn render_design(&mut self, ui: &mut egui::Ui, dialog_open: bool) -> bool {
        let mut choose_logo = false;
        egui::Frame::none()
            .fill(CARD)
            .stroke(Stroke::new(1.0, BORDER_SUBTLE))
            .rounding(7.0)
            .inner_margin(egui::Margin::same(13.0))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(RichText::new("LIVE PREVIEW").strong().size(10.5).color(CYAN));
                ui.add_space(8.0);
                ui.vertical_centered(|ui| {
                    egui::Frame::none()
                        .fill(self.background)
                        .stroke(Stroke::new(1.0, BORDER_SUBTLE))
                        .rounding(8.0)
                        .inner_margin(egui::Margin::same(8.0))
                        .show(ui, |ui| {
                            if let Some(texture) = &self.preview_texture {
                                ui.add(egui::Image::new((texture.id(), Vec2::splat(242.0))));
                            } else {
                                let (rect, _) = ui.allocate_exact_size(Vec2::splat(242.0), egui::Sense::hover());
                                ui.painter().rect_filled(rect, 5.0, self.background);
                                ui.painter().text(rect.center(), egui::Align2::CENTER_CENTER,
                                    "Your QR code\nwill appear here",
                                    egui::FontId::proportional(13.0), MUTED);
                            }
                        });
                });
                if let Some(error) = &self.preview_error {
                    ui.add_space(5.0);
                    ui.colored_label(RED, error);
                }
                ui.add_space(12.0);
                ui.label(RichText::new("STYLE").strong().size(10.5).color(CYAN));
                ui.add_space(5.0);
                ui.horizontal_wrapped(|ui| {
                    ui.selectable_value(&mut self.dot_style, QrDotStyle::Square, "Square");
                    ui.selectable_value(&mut self.dot_style, QrDotStyle::Rounded, "Rounded");
                    ui.selectable_value(&mut self.dot_style, QrDotStyle::Dots, "Dots");
                });
                ui.add_space(7.0);
                ui.horizontal(|ui| {
                    ui.label(RichText::new("QR colour").size(11.5).color(TEXT_SECONDARY));
                    ui.color_edit_button_srgba(&mut self.foreground);
                    ui.add_space(12.0);
                    ui.label(RichText::new("Background").size(11.5).color(TEXT_SECONDARY));
                    ui.color_edit_button_srgba(&mut self.background);
                });
                ui.add_space(5.0);
                ui.label(RichText::new("Quick palettes").size(10.5).color(MUTED));
                ui.horizontal_wrapped(|ui| {
                    if ui.small_button("Forge blue").clicked() {
                        self.foreground = Color32::from_rgb(12, 46, 68);
                        self.background = Color32::WHITE;
                    }
                    if ui.small_button("Midnight").clicked() {
                        self.foreground = Color32::from_rgb(23, 35, 83);
                        self.background = Color32::from_rgb(239, 244, 255);
                    }
                    if ui.small_button("Forest").clicked() {
                        self.foreground = Color32::from_rgb(22, 75, 58);
                        self.background = Color32::from_rgb(242, 250, 244);
                    }
                    if ui.small_button("Plum").clicked() {
                        self.foreground = Color32::from_rgb(91, 34, 91);
                        self.background = Color32::from_rgb(255, 246, 255);
                    }
                });
                ui.add_space(7.0);
                ui.horizontal(|ui| {
                    ui.label(RichText::new("Error correction").size(11.5).color(TEXT_SECONDARY));
                    if self.logo_path.is_some() {
                        ui.label(RichText::new("High · required for logo").size(10.5).color(CYAN));
                    } else {
                        egui::ComboBox::from_id_salt("qr-error-correction")
                            .selected_text(match self.error_correction {
                                QrErrorCorrection::Medium => "Medium",
                                QrErrorCorrection::Quartile => "High",
                                QrErrorCorrection::High => "Very high",
                            })
                            .show_ui(ui, |ui| {
                                ui.selectable_value(&mut self.error_correction, QrErrorCorrection::Medium, "Medium");
                                ui.selectable_value(&mut self.error_correction, QrErrorCorrection::Quartile, "High");
                                ui.selectable_value(&mut self.error_correction, QrErrorCorrection::High, "Very high");
                            });
                    }
                });
                ui.add_space(10.0);
                ui.label(RichText::new("CENTER LOGO").strong().size(10.5).color(CYAN));
                ui.horizontal_wrapped(|ui| {
                    let pick = ui.add_enabled(!dialog_open, egui::Button::new("Add logo"));
                    if pick.clicked() {
                        choose_logo = true;
                    }
                    if self.logo_path.is_some() && ui.small_button("Remove").clicked() {
                        self.set_logo(None);
                    }
                });
                if let Some(path) = &self.logo_path {
                    ui.label(RichText::new(path.file_name().unwrap_or_default().to_string_lossy()).size(10.5).color(TEXT_SECONDARY));
                    ui.label(RichText::new("A small center logo is used. High error correction is enabled automatically.").size(10.5).color(MUTED));
                } else {
                    ui.label(RichText::new("Add a PNG, JPG, WebP or TIFF logo. The code stays local.").size(10.5).color(MUTED));
                }

                let contrast = contrast_ratio(self.foreground, self.background);
                if contrast < 4.5 || luminance(self.foreground) >= luminance(self.background) {
                    ui.add_space(6.0);
                    ui.colored_label(WARNING, "Low contrast or inverted colours may make the QR code difficult to scan.");
                }
            });
        choose_logo
    }

    fn refresh_preview(&mut self, ctx: &egui::Context) {
        match self.options() {
            Ok(options) => {
                if self.preview_key.as_ref() == Some(&options) {
                    return;
                }
                match render_qr(&options, 640) {
                    Ok(image) => {
                        let size = [image.width() as usize, image.height() as usize];
                        let color_image = egui::ColorImage::from_rgba_unmultiplied(size, image.as_raw());
                        self.preview_texture = Some(ctx.load_texture("qr-code-preview", color_image, egui::TextureOptions::LINEAR));
                        self.preview_error = None;
                        self.preview_key = Some(options);
                    }
                    Err(error) => {
                        self.preview_texture = None;
                        self.preview_error = Some(error);
                        self.preview_key = None;
                    }
                }
            }
            Err(_) => {
                self.preview_texture = None;
                self.preview_error = None;
                self.preview_key = None;
            }
        }
    }

    fn has_any_input(&self) -> bool {
        match self.content_type {
            QrContentType::Website => !self.website.trim().is_empty(),
            QrContentType::Text => !self.text.trim().is_empty(),
            QrContentType::Wifi => !self.wifi_name.trim().is_empty(),
            QrContentType::Email => !self.email.trim().is_empty(),
            QrContentType::Sms => !self.sms_number.trim().is_empty() || !self.sms_message.trim().is_empty(),
            QrContentType::Phone => !self.phone_number.trim().is_empty(),
            QrContentType::Contact => !self.contact_name.trim().is_empty()
                || !self.contact_phone.trim().is_empty()
                || !self.contact_email.trim().is_empty(),
        }
    }

    fn build_payload(&self) -> Result<String, String> {
        match self.content_type {
            QrContentType::Website => {
                let input = self.website.trim();
                if input.is_empty() {
                    return Err("Enter a website address.".into());
                }
                if input.chars().any(char::is_whitespace) {
                    return Err("A website address cannot contain spaces.".into());
                }
                let url = if input.starts_with("https://") || input.starts_with("http://") {
                    input.to_owned()
                } else {
                    format!("https://{input}")
                };
                let authority = url.split_once("://").map(|(_, rest)| rest).unwrap_or("");
                if authority.split(['/', '?', '#']).next().unwrap_or("").is_empty() {
                    return Err("Enter a valid website address, such as https://example.com.".into());
                }
                Ok(url)
            }
            QrContentType::Text => {
                let text = self.text.trim();
                if text.is_empty() {
                    Err("Enter some text to encode.".into())
                } else {
                    Ok(text.to_owned())
                }
            }
            QrContentType::Wifi => {
                let ssid = self.wifi_name.trim();
                if ssid.is_empty() {
                    return Err("Enter the Wi-Fi network name (SSID).".into());
                }
                let security = match self.wifi_security {
                    WifiSecurity::Wpa => "WPA",
                    WifiSecurity::Wep => "WEP",
                    WifiSecurity::None => "nopass",
                };
                let hidden = if self.wifi_hidden { "true" } else { "false" };
                let mut payload = format!("WIFI:T:{security};S:{};", escape_wifi(ssid));
                if self.wifi_security != WifiSecurity::None {
                    if self.wifi_password.is_empty() {
                        return Err("Enter the Wi-Fi password or select “No password”.".into());
                    }
                    payload.push_str(&format!("P:{};", escape_wifi(&self.wifi_password)));
                }
                if self.wifi_hidden {
                    payload.push_str("H:true;");
                }
                let _ = hidden;
                payload.push(';');
                Ok(payload)
            }
            QrContentType::Email => {
                let address = self.email.trim();
                if !address.contains('@') || address.ends_with('@') {
                    return Err("Enter a valid email address.".into());
                }
                let mut payload = format!("mailto:{address}");
                let mut query = Vec::new();
                if !self.email_subject.trim().is_empty() {
                    query.push(format!("subject={}", percent_encode(self.email_subject.trim())));
                }
                if !self.email_body.trim().is_empty() {
                    query.push(format!("body={}", percent_encode(self.email_body.trim())));
                }
                if !query.is_empty() {
                    payload.push('?');
                    payload.push_str(&query.join("&"));
                }
                Ok(payload)
            }
            QrContentType::Sms => {
                let number = self.sms_number.trim();
                if number.is_empty() {
                    return Err("Enter a phone number for the SMS.".into());
                }
                Ok(format!("SMSTO:{}:{}", number, self.sms_message.trim()))
            }
            QrContentType::Phone => {
                let number = self.phone_number.trim();
                if number.is_empty() {
                    return Err("Enter a phone number.".into());
                }
                Ok(format!("tel:{}", number.chars().filter(|ch| !ch.is_whitespace()).collect::<String>()))
            }
            QrContentType::Contact => {
                let name = self.contact_name.trim();
                if name.is_empty() {
                    return Err("Enter a contact name.".into());
                }
                let mut fields = vec![
                    "BEGIN:VCARD".to_owned(),
                    "VERSION:3.0".to_owned(),
                    format!("FN:{}", escape_vcard(name)),
                    format!("N:{};;;;", escape_vcard(name)),
                ];
                if !self.contact_phone.trim().is_empty() {
                    fields.push(format!("TEL;TYPE=CELL:{}", escape_vcard(self.contact_phone.trim())));
                }
                if !self.contact_email.trim().is_empty() {
                    fields.push(format!("EMAIL:{}", escape_vcard(self.contact_email.trim())));
                }
                if !self.contact_organization.trim().is_empty() {
                    fields.push(format!("ORG:{}", escape_vcard(self.contact_organization.trim())));
                }
                if !self.contact_website.trim().is_empty() {
                    let website = self.contact_website.trim();
                    let website = if website.starts_with("https://") || website.starts_with("http://") {
                        website.to_owned()
                    } else {
                        format!("https://{website}")
                    };
                    fields.push(format!("URL:{}", escape_vcard(&website)));
                }
                fields.push("END:VCARD".to_owned());
                Ok(fields.join("\r\n"))
            }
        }
    }
}

fn escape_wifi(value: &str) -> String {
    let mut escaped = String::with_capacity(value.len());
    for ch in value.chars() {
        if matches!(ch, '\\' | ';' | ',' | ':' | '"') {
            escaped.push('\\');
        }
        escaped.push(ch);
    }
    escaped
}

fn escape_vcard(value: &str) -> String {
    value.replace('\\', "\\\\")
        .replace(';', "\\;")
        .replace(',', "\\,")
        .replace('\r', "")
        .replace('\n', "\\n")
}

fn percent_encode(value: &str) -> String {
    let mut encoded = String::new();
    for byte in value.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b'~') {
            encoded.push(byte as char);
        } else {
            encoded.push_str(&format!("%{byte:02X}"));
        }
    }
    encoded
}

fn luminance(color: Color32) -> f32 {
    let channels = color.to_array();
    let linear = |value: u8| {
        let value = f32::from(value) / 255.0;
        if value <= 0.04045 { value / 12.92 } else { ((value + 0.055) / 1.055).powf(2.4) }
    };
    0.2126 * linear(channels[0]) + 0.7152 * linear(channels[1]) + 0.0722 * linear(channels[2])
}

fn contrast_ratio(foreground: Color32, background: Color32) -> f32 {
    let a = luminance(foreground);
    let b = luminance(background);
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

#[cfg(test)]
mod tests {
    use super::{percent_encode, escape_wifi, QrCodeEditor, QrContentType, WifiSecurity};

    #[test]
    fn website_input_accepts_domains_and_pasted_https_links() {
        let mut editor = QrCodeEditor::default();
        editor.website = "example.com/path?a=1".into();
        assert_eq!(editor.build_payload().unwrap(), "https://example.com/path?a=1");
        editor.website = "https://example.com/path".into();
        assert_eq!(editor.build_payload().unwrap(), "https://example.com/path");
    }

    #[test]
    fn wifi_payload_escapes_special_characters_and_hidden_network_flag() {
        let mut editor = QrCodeEditor::default();
        editor.content_type = QrContentType::Wifi;
        editor.wifi_name = "Lab;Network".into();
        editor.wifi_password = "my:pass;word".into();
        editor.wifi_security = WifiSecurity::Wpa;
        editor.wifi_hidden = true;
        assert_eq!(editor.build_payload().unwrap(), "WIFI:T:WPA;S:Lab\\;Network;P:my\\:pass\\;word;H:true;;");
    }

    #[test]
    fn email_subject_and_body_are_percent_encoded() {
        assert_eq!(percent_encode("Hello there!"), "Hello%20there%21");
    }

    #[test]
    fn wifi_escape_handles_quotes_and_backslashes() {
        assert_eq!(escape_wifi("a\\b;c"), "a\\\\b\\;c");
    }
}
