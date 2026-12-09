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

#[derive(Default)]
pub(super) struct QrEditorActions {
    pub choose_logo: bool,
    pub choose_output_folder: bool,
    pub export: bool,
}

impl QrEditorActions {
    fn merge(&mut self, other: Self) {
        self.choose_logo |= other.choose_logo;
        self.choose_output_folder |= other.choose_output_folder;
        self.export |= other.export;
    }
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

    pub(super) fn render(
        &mut self,
        ui: &mut egui::Ui,
        dialog_open: bool,
        running: bool,
        queue_mode: bool,
        output_dir: &std::path::Path,
    ) -> QrEditorActions {
        self.refresh_preview(ui.ctx());
        let mut actions = QrEditorActions::default();
        let available_width = ui.available_width();

        if available_width >= 1_040.0 {
            // Wide workspace: content and appearance share the left column,
            // while the QR preview and export controls stay visible at right.
            ui.columns(2, |columns| {
                self.render_content(&mut columns[0]);
                columns[0].add_space(12.0);
                actions.choose_logo = self.render_appearance(&mut columns[0], dialog_open);
                actions.merge(self.render_preview(
                    &mut columns[1], output_dir, dialog_open, running, queue_mode,
                ));
            });
        } else if available_width >= 760.0 {
            // Medium workspace: let the form use the full width, then place
            // appearance and preview side by side beneath it.
            self.render_content(ui);
            ui.add_space(12.0);
            ui.columns(2, |columns| {
                actions.choose_logo = self.render_appearance(&mut columns[0], dialog_open);
                actions.merge(self.render_preview(
                    &mut columns[1], output_dir, dialog_open, running, queue_mode,
                ));
            });
        } else {
            // Narrow window: one column, with every control allowed to wrap.
            self.render_content(ui);
            ui.add_space(12.0);
            actions.choose_logo = self.render_appearance(ui, dialog_open);
            ui.add_space(12.0);
            actions.merge(self.render_preview(ui, output_dir, dialog_open, running, queue_mode));
        }
        actions
    }

    fn render_content(&mut self, ui: &mut egui::Ui) {
        egui::Frame::none()
            .fill(CARD)
            .stroke(Stroke::new(1.0_f32, BORDER_SUBTLE))
            .rounding(7.0)
            .inner_margin(egui::Margin::same(15.0))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(RichText::new("CONTENT TYPE").strong().size(10.5).color(CYAN));
                ui.add_space(4.0);
                ui.label(RichText::new("Choose what opens after scanning").size(10.5).color(MUTED));
                ui.add_space(10.0);
                self.render_type_picker(ui);
                ui.add_space(10.0);
                ui.separator();
                ui.add_space(7.0);

                match self.content_type {
                    QrContentType::Website => {
                        ui.label(RichText::new("Website address").size(12.0).color(TEXT_SECONDARY));
                        ui.add(egui::TextEdit::singleline(&mut self.website)
                            .desired_width(ui.available_width())
                            .hint_text("https://example.com"));
                        ui.label(RichText::new("Paste a full link or enter a domain. https:// is added when needed.").size(10.5).color(MUTED));
                    }
                    QrContentType::Text => {
                        ui.label(RichText::new("Your text").size(12.0).color(TEXT_SECONDARY));
                        ui.add(egui::TextEdit::multiline(&mut self.text)
                            .desired_width(ui.available_width())
                            .desired_rows(5)
                            .hint_text("Write anything you want to share…"));
                    }
                    QrContentType::Wifi => {
                        ui.label(RichText::new("Network name (SSID)").size(12.0).color(TEXT_SECONDARY));
                        ui.add(egui::TextEdit::singleline(&mut self.wifi_name)
                            .desired_width(ui.available_width())
                            .hint_text("My Wi-Fi"));
                        ui.add_space(7.0);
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
                            ui.add_space(7.0);
                            ui.label(RichText::new("Password").size(12.0).color(TEXT_SECONDARY));
                            ui.add(egui::TextEdit::singleline(&mut self.wifi_password)
                                .password(true)
                                .desired_width(ui.available_width())
                                .hint_text("Network password"));
                        }
                        ui.checkbox(&mut self.wifi_hidden, "Hidden network");
                    }
                    QrContentType::Email => {
                        ui.label(RichText::new("Email address").size(12.0).color(TEXT_SECONDARY));
                        ui.add(egui::TextEdit::singleline(&mut self.email)
                            .desired_width(ui.available_width())
                            .hint_text("hello@example.com"));
                        ui.add_space(7.0);
                        ui.label(RichText::new("Subject").size(12.0).color(TEXT_SECONDARY));
                        ui.add(egui::TextEdit::singleline(&mut self.email_subject)
                            .desired_width(ui.available_width())
                            .hint_text("Optional subject"));
                        ui.add_space(7.0);
                        ui.label(RichText::new("Message").size(12.0).color(TEXT_SECONDARY));
                        ui.add(egui::TextEdit::multiline(&mut self.email_body)
                            .desired_width(ui.available_width())
                            .desired_rows(3)
                            .hint_text("Optional message"));
                    }
                    QrContentType::Sms => {
                        ui.label(RichText::new("Phone number").size(12.0).color(TEXT_SECONDARY));
                        ui.add(egui::TextEdit::singleline(&mut self.sms_number)
                            .desired_width(ui.available_width())
                            .hint_text("+1 555 123 4567"));
                        ui.add_space(7.0);
                        ui.label(RichText::new("Message").size(12.0).color(TEXT_SECONDARY));
                        ui.add(egui::TextEdit::multiline(&mut self.sms_message)
                            .desired_width(ui.available_width())
                            .desired_rows(3)
                            .hint_text("Write an SMS message…"));
                    }
                    QrContentType::Phone => {
                        ui.label(RichText::new("Phone number").size(12.0).color(TEXT_SECONDARY));
                        ui.add(egui::TextEdit::singleline(&mut self.phone_number)
                            .desired_width(ui.available_width())
                            .hint_text("+1 555 123 4567"));
                    }
                    QrContentType::Contact => {
                        ui.label(RichText::new("Name").size(12.0).color(TEXT_SECONDARY));
                        ui.add(egui::TextEdit::singleline(&mut self.contact_name)
                            .desired_width(ui.available_width())
                            .hint_text("Alex Morgan"));
                        ui.add_space(7.0);
                        ui.label(RichText::new("Phone").size(12.0).color(TEXT_SECONDARY));
                        ui.add(egui::TextEdit::singleline(&mut self.contact_phone)
                            .desired_width(ui.available_width())
                            .hint_text("Optional phone number"));
                        ui.add_space(7.0);
                        ui.label(RichText::new("Email").size(12.0).color(TEXT_SECONDARY));
                        ui.add(egui::TextEdit::singleline(&mut self.contact_email)
                            .desired_width(ui.available_width())
                            .hint_text("Optional email"));
                        ui.add_space(7.0);
                        ui.label(RichText::new("Organization").size(12.0).color(TEXT_SECONDARY));
                        ui.add(egui::TextEdit::singleline(&mut self.contact_organization)
                            .desired_width(ui.available_width())
                            .hint_text("Optional organization"));
                        ui.add_space(7.0);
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

    fn render_type_picker(&mut self, ui: &mut egui::Ui) {
        let tile_width = ui.available_width().clamp(66.0, 78.0);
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
                let active = self.content_type == kind;
                let (rect, response) = ui.allocate_exact_size(
                    Vec2::new(tile_width, 68.0),
                    egui::Sense::click(),
                );
                let fill = if active { ACTIVE_BG } else { INPUT };
                let edge = if active { ACCENT } else { BORDER_SUBTLE };
                ui.painter().rect_filled(rect, 7.0, fill);
                ui.painter().rect_stroke(rect, 7.0, Stroke::new(1.0_f32, edge));

                let icon_center = egui::pos2(rect.center().x, rect.top() + 24.0);
                let icon_rect = egui::Rect::from_center_size(icon_center, Vec2::splat(27.0));
                paint_qr_type_icon(
                    ui.painter(),
                    icon_rect,
                    kind,
                    if active { CYAN_SOFT } else { TEXT_SECONDARY },
                );
                ui.painter().text(
                    egui::pos2(rect.center().x, rect.bottom() - 13.0),
                    egui::Align2::CENTER_CENTER,
                    label,
                    egui::FontId::proportional(10.5),
                    if active { TEXT } else { TEXT_SECONDARY },
                );

                if response.hovered() {
                    ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                }
                if response.clicked() {
                    self.content_type = kind;
                }
            }
        });
    }

    fn render_appearance(&mut self, ui: &mut egui::Ui, dialog_open: bool) -> bool {
        let mut choose_logo = false;
        egui::Frame::none()
            .fill(CARD)
            .stroke(Stroke::new(1.0_f32, BORDER_SUBTLE))
            .rounding(8.0)
            .inner_margin(egui::Margin::same(15.0))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(RichText::new("APPEARANCE").strong().size(10.5).color(CYAN));
                ui.add_space(12.0);

                ui.label(RichText::new("MODULE SHAPE").strong().size(9.5).color(MUTED));
                ui.add_space(6.0);
                ui.horizontal_wrapped(|ui| {
                    for (style, label) in [
                        (QrDotStyle::Square, "Square"),
                        (QrDotStyle::Rounded, "Rounded"),
                        (QrDotStyle::Dots, "Dots"),
                    ] {
                        let selected = self.dot_style == style;
                        let button = egui::Button::new(
                            RichText::new(label)
                                .size(11.0)
                                .strong()
                                .color(if selected { CYAN_SOFT } else { TEXT_SECONDARY }),
                        )
                        .fill(if selected { ACTIVE_BG } else { INPUT })
                        .stroke(Stroke::new(
                            1.0_f32,
                            if selected { ACCENT } else { BORDER_SUBTLE },
                        ))
                        .min_size(Vec2::new(84.0, 32.0));
                        if ui.add(button).clicked() {
                            self.dot_style = style;
                        }
                    }
                });

                ui.add_space(14.0);
                ui.label(RichText::new("COLOURS").strong().size(9.5).color(MUTED));
                ui.add_space(7.0);
                ui.horizontal_wrapped(|ui| {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("Code").size(11.0).color(TEXT_SECONDARY));
                        ui.color_edit_button_srgba(&mut self.foreground);
                    });
                    ui.add_space(10.0);
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("Background").size(11.0).color(TEXT_SECONDARY));
                        ui.color_edit_button_srgba(&mut self.background);
                    });
                });
                ui.add_space(6.0);
                ui.label(RichText::new("PRESETS").size(9.5).color(MUTED));
                ui.add_space(5.0);
                ui.horizontal_wrapped(|ui| {
                    for (label, foreground, background) in [
                        ("Forge", Color32::from_rgb(12, 46, 68), Color32::WHITE),
                        ("Midnight", Color32::from_rgb(23, 35, 83), Color32::from_rgb(239, 244, 255)),
                        ("Forest", Color32::from_rgb(22, 75, 58), Color32::from_rgb(242, 250, 244)),
                        ("Plum", Color32::from_rgb(91, 34, 91), Color32::from_rgb(255, 246, 255)),
                    ] {
                        let selected = self.foreground == foreground && self.background == background;
                        let button = egui::Button::new(
                            RichText::new(label)
                                .size(10.5)
                                .strong()
                                .color(foreground),
                        )
                        .fill(background)
                        .stroke(Stroke::new(
                            if selected { 1.8_f32 } else { 1.0_f32 },
                            if selected { ACCENT } else { BORDER_SUBTLE },
                        ))
                        .min_size(Vec2::new(66.0, 30.0));
                        if ui.add(button).clicked() {
                            self.foreground = foreground;
                            self.background = background;
                        }
                    }
                });

                ui.add_space(14.0);
                ui.label(RichText::new("ERROR CORRECTION").strong().size(9.5).color(MUTED));
                ui.add_space(5.0);
                if self.logo_path.is_some() {
                    egui::Frame::none()
                        .fill(ACTIVE_BG)
                        .rounding(6.0)
                        .inner_margin(egui::Margin::symmetric(9.0, 7.0))
                        .show(ui, |ui| {
                            ui.label(RichText::new("High · enabled for center logo")
                                .size(10.5).color(CYAN_SOFT));
                        });
                } else {
                    egui::ComboBox::from_id_salt("qr-error-correction")
                        .selected_text(match self.error_correction {
                            QrErrorCorrection::Medium => "Medium",
                            QrErrorCorrection::Quartile => "High",
                            QrErrorCorrection::High => "Very high",
                        })
                        .width(ui.available_width())
                        .show_ui(ui, |ui| {
                            ui.selectable_value(&mut self.error_correction, QrErrorCorrection::Medium, "Medium");
                            ui.selectable_value(&mut self.error_correction, QrErrorCorrection::Quartile, "High");
                            ui.selectable_value(&mut self.error_correction, QrErrorCorrection::High, "Very high");
                        });
                }

                ui.add_space(14.0);
                ui.label(RichText::new("CENTER LOGO").strong().size(9.5).color(MUTED));
                ui.add_space(6.0);
                ui.horizontal_wrapped(|ui| {
                    if ui.add_enabled(!dialog_open, egui::Button::new("Add logo")).clicked() {
                        choose_logo = true;
                    }
                    if self.logo_path.is_some() && ui.small_button("Remove").clicked() {
                        self.set_logo(None);
                    }
                    if let Some(path) = &self.logo_path {
                        ui.add(egui::Label::new(
                            RichText::new(path.file_name().unwrap_or_default().to_string_lossy())
                                .size(10.5).color(TEXT_SECONDARY),
                        ).truncate());
                    }
                });
                if self.logo_path.is_none() {
                    ui.label(RichText::new("PNG, JPG, WebP or TIFF").size(10.0).color(MUTED));
                }

                let contrast = contrast_ratio(self.foreground, self.background);
                if contrast < 4.5 || luminance(self.foreground) >= luminance(self.background) {
                    ui.add_space(8.0);
                    ui.colored_label(
                        WARNING,
                        "Low contrast or inverted colours may make the QR code difficult to scan.",
                    );
                }
            });
        choose_logo
    }

    fn render_preview(
        &mut self,
        ui: &mut egui::Ui,
        output_dir: &std::path::Path,
        dialog_open: bool,
        running: bool,
        queue_mode: bool,
    ) -> QrEditorActions {
        let mut actions = QrEditorActions::default();
        let options = self.options().ok();
        let can_export = options.is_some() && !running;

        egui::Frame::none()
            .fill(CARD)
            .stroke(Stroke::new(1.0_f32, BORDER_SUBTLE))
            .rounding(8.0)
            .inner_margin(egui::Margin::same(15.0))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(RichText::new("LIVE PREVIEW").strong().size(10.5).color(CYAN));
                ui.add_space(12.0);

                let preview_side = (ui.available_width() - 14.0).max(1.0).min(250.0);
                ui.vertical_centered(|ui| {
                    egui::Frame::none()
                        .fill(self.background)
                        .stroke(Stroke::new(1.0_f32, BORDER_SUBTLE))
                        .rounding(9.0)
                        .inner_margin(egui::Margin::same(7.0))
                        .show(ui, |ui| {
                            if let Some(texture) = &self.preview_texture {
                                ui.add_sized(
                                    [preview_side, preview_side],
                                    egui::Image::new((texture.id(), Vec2::splat(preview_side))),
                                );
                            } else {
                                let (rect, _) = ui.allocate_exact_size(
                                    Vec2::splat(preview_side),
                                    egui::Sense::hover(),
                                );
                                ui.painter().rect_filled(rect, 5.0, self.background);
                                ui.painter().text(
                                    rect.center(),
                                    egui::Align2::CENTER_CENTER,
                                    "Your QR code\nwill appear here",
                                    egui::FontId::proportional(12.0),
                                    MUTED,
                                );
                            }
                        });
                });
                if let Some(error) = &self.preview_error {
                    ui.add_space(6.0);
                    ui.colored_label(RED, error);
                }
                ui.add_space(10.0);
                ui.label(RichText::new("Square PNG · 1024 × 1024 px")
                    .size(10.5).color(MUTED));
                ui.add_space(13.0);
                ui.separator();
                ui.add_space(10.0);

                ui.label(RichText::new("SAVE TO").strong().size(9.5).color(CYAN));
                ui.add_space(5.0);
                ui.horizontal_wrapped(|ui| {
                    ui.add(egui::Label::new(
                        RichText::new(output_dir.display().to_string())
                            .size(10.5).color(TEXT_SECONDARY),
                    ).truncate());
                    if ui.add_enabled(
                        !dialog_open && !running,
                        egui::Button::new("Browse…"),
                    ).clicked() {
                        actions.choose_output_folder = true;
                    }
                });

                ui.add_space(12.0);
                let button_width = ui.available_width();
                if button_width >= 280.0 {
                    ui.horizontal(|ui| {
                        if ui.add_enabled(
                            options.is_some(),
                            egui::Button::new("Copy content").min_size(Vec2::new(108.0, 40.0)),
                        ).clicked() {
                            if let Some(options) = &options {
                                ui.ctx().copy_text(options.payload.clone());
                            }
                        }
                        let label = if queue_mode { "Add to queue" } else { "Save QR as PNG" };
                        if ui.add_enabled(
                            can_export,
                            egui::Button::new(RichText::new(label).strong())
                                .fill(ACCENT)
                                .min_size(Vec2::new(140.0, 40.0)),
                        ).clicked() {
                            actions.export = true;
                        }
                    });
                } else {
                    if ui.add_enabled(
                        options.is_some(),
                        egui::Button::new("Copy content").min_size(Vec2::new(button_width, 38.0)),
                    ).clicked() {
                        if let Some(options) = &options {
                            ui.ctx().copy_text(options.payload.clone());
                        }
                    }
                    let label = if queue_mode { "Add to queue" } else { "Save QR as PNG" };
                    if ui.add_enabled(
                        can_export,
                        egui::Button::new(RichText::new(label).strong())
                            .fill(ACCENT)
                            .min_size(Vec2::new(button_width, 42.0)),
                    ).clicked() {
                        actions.export = true;
                    }
                }
            });
        actions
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

fn paint_qr_type_icon(
    painter: &egui::Painter,
    rect: egui::Rect,
    kind: QrContentType,
    color: Color32,
) {
    let center = rect.center();
    let stroke = Stroke::new(1.7_f32, color);
    let point = |x: f32, y: f32| egui::pos2(center.x + x, center.y + y);

    match kind {
        QrContentType::Website => {
            // A globe reads more cleanly with a curved meridian instead of
            // two straight vertical strokes.
            painter.circle_stroke(center, 9.0, stroke);
            painter.line_segment([point(-8.0, 0.0), point(8.0, 0.0)], stroke);
            painter.add(egui::Shape::line(
                sample_ellipse_arc(
                    center,
                    4.2,
                    8.1,
                    0.0,
                    std::f32::consts::TAU,
                    36,
                ),
                Stroke::new(1.0, color),
            ));
        }
        QrContentType::Text => {
            painter.line_segment([point(-9.0, -6.0), point(9.0, -6.0)], stroke);
            painter.line_segment([point(-9.0, 0.0), point(6.0, 0.0)], stroke);
            painter.line_segment([point(-9.0, 6.0), point(2.0, 6.0)], stroke);
        }
        QrContentType::Wifi => {
            // Two sampled semicircles give the Wi-Fi mark smooth, even arcs.
            let arc_center = point(0.0, 7.2);
            painter.add(egui::Shape::line(
                sample_ellipse_arc(
                    arc_center,
                    11.5,
                    11.5,
                    std::f32::consts::PI * 1.25,
                    std::f32::consts::PI * 1.75,
                    24,
                ),
                stroke,
            ));
            painter.add(egui::Shape::line(
                sample_ellipse_arc(
                    arc_center,
                    6.2,
                    6.2,
                    std::f32::consts::PI * 1.25,
                    std::f32::consts::PI * 1.75,
                    20,
                ),
                stroke,
            ));
            painter.circle_filled(point(0.0, 8.8), 1.7, color);
        }
        QrContentType::Email => {
            let envelope = egui::Rect::from_center_size(center, Vec2::new(23.0, 16.0));
            painter.rect_stroke(envelope, 3.0, stroke);
            painter.line_segment([envelope.left_top(), center], stroke);
            painter.line_segment([envelope.right_top(), center], stroke);
        }
        QrContentType::Sms => {
            // Trace the speech bubble as one continuous outline so the tail
            // joins the rounded body without overlapping line segments.
            let mut outline = vec![point(-6.0, -8.0), point(6.0, -8.0)];
            outline.extend(
                sample_ellipse_arc(
                    point(6.0, -5.0),
                    3.0,
                    3.0,
                    -std::f32::consts::FRAC_PI_2,
                    0.0,
                    6,
                )
                .into_iter()
                .skip(1),
            );
            outline.push(point(9.0, 3.0));
            outline.extend(
                sample_ellipse_arc(
                    point(6.0, 3.0),
                    3.0,
                    3.0,
                    0.0,
                    std::f32::consts::FRAC_PI_2,
                    6,
                )
                .into_iter()
                .skip(1),
            );
            outline.extend([
                point(-2.0, 6.0),
                point(-7.0, 10.0),
                point(-5.0, 6.0),
                point(-6.0, 6.0),
            ]);
            outline.extend(
                sample_ellipse_arc(
                    point(-6.0, 3.0),
                    3.0,
                    3.0,
                    std::f32::consts::FRAC_PI_2,
                    std::f32::consts::PI,
                    6,
                )
                .into_iter()
                .skip(1),
            );
            outline.push(point(-9.0, -5.0));
            outline.extend(
                sample_ellipse_arc(
                    point(-6.0, -5.0),
                    3.0,
                    3.0,
                    std::f32::consts::PI,
                    std::f32::consts::PI * 1.5,
                    6,
                )
                .into_iter()
                .skip(1),
            );
            painter.add(egui::Shape::line(outline, stroke));
            painter.line_segment(
                [point(-4.0, -1.5), point(4.0, -1.5)],
                Stroke::new(1.1, color),
            );
            painter.line_segment(
                [point(-4.0, 2.0), point(1.5, 2.0)],
                Stroke::new(1.1, color),
            );
        }
        QrContentType::Phone => {
            let phone = egui::Rect::from_center_size(center, Vec2::new(15.0, 25.0));
            painter.rect_stroke(phone, 3.5, stroke);
            painter.line_segment([point(-3.0, -8.5), point(3.0, -8.5)], Stroke::new(1.1, color));
            painter.circle_filled(point(0.0, 8.5), 1.1, color);
        }
        QrContentType::Contact => {
            painter.circle_stroke(point(0.0, -5.0), 4.5, stroke);
            painter.line_segment([point(-9.0, 9.0), point(-7.0, 4.0)], stroke);
            painter.line_segment([point(-7.0, 4.0), point(-3.0, 1.0)], stroke);
            painter.line_segment([point(-3.0, 1.0), point(3.0, 1.0)], stroke);
            painter.line_segment([point(3.0, 1.0), point(7.0, 4.0)], stroke);
            painter.line_segment([point(7.0, 4.0), point(9.0, 9.0)], stroke);
            painter.line_segment([point(-9.0, 9.0), point(9.0, 9.0)], stroke);
        }
    }
}

fn sample_ellipse_arc(
    center: egui::Pos2,
    radius_x: f32,
    radius_y: f32,
    start_angle: f32,
    end_angle: f32,
    segments: usize,
) -> Vec<egui::Pos2> {
    (0..=segments)
        .map(|step| {
            let fraction = step as f32 / segments.max(1) as f32;
            let angle = start_angle + (end_angle - start_angle) * fraction;
            egui::pos2(
                center.x + radius_x * angle.cos(),
                center.y + radius_y * angle.sin(),
            )
        })
        .collect()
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
