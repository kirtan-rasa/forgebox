use super::super::{ForgeApp, QueueStatus};
use super::super::theme::*;
use super::files::{file_glyph, reorder_item, reorder_item_to_index};
use super::icons::{glyph_text, icon_font};
use super::parameters::parameter_ui;
use super::widgets::{square_nav_button, paint_check_mark, reorder_arrow_button, section_header};
use crate::catalog::{info, ToolId};
use eframe::egui::{self, Align, Color32, FontId, Layout, RichText, Stroke, Vec2};
use std::path::PathBuf;

impl ForgeApp {
    pub(super) fn render_workspace(
        &mut self,
        ctx: &egui::Context,
        content_width: f32,
        compact_ui: bool,
        dragging_external_files: bool,
    ) {
        let page_margin = if content_width < 620.0 { 18.0 } else if content_width < 920.0 { 22.0 } else { 28.0 };
        egui::CentralPanel::default()
            .frame(egui::Frame::none().fill(BG).inner_margin(egui::Margin::symmetric(page_margin, if compact_ui { 10.0 } else { 14.0 })))
            .show(ctx, |ui| {
            // Use the complete remaining width. Individual controls already calculate
            // their compact layout from the actual available width; an extra centered
            // max-width container here made the stepper believe it had more room than it did.
            // Keep title, stepper and navigation outside the scroll area. Only the active step content scrolls.
            // This prevents egui from restoring a stale scroll offset above the upload panel.
            ui.set_width(ui.available_width());
            if matches!(self.selected_tool, ToolId::GenerateQr | ToolId::VideoSticker) {
                self.render_studio_workspace(ui, dragging_external_files);
                return;
            }
            let tool = info(self.selected_tool);
            ui.add_space(6.0);
            // Compact, centered tool heading: constrain the card width as well as
            // centering its text. Use the standard UI font; hierarchy comes from size/weight.
            let full_header_width = ui.available_width();
            let header_width = full_header_width.min(if compact_ui { 520.0 } else { 840.0 });
            ui.with_layout(Layout::top_down(Align::Center), |ui| {
                egui::Frame::none()
                    .fill(CARD)
                    .stroke(Stroke::new(1.0_f32, BORDER_SUBTLE))
                    .rounding(6.0)
                    .inner_margin(egui::Margin { left: 12.0, right: 12.0, top: 9.0, bottom: 9.0 })
                    .show(ui, |ui| {
                        ui.set_width((header_width - 24.0).max(1.0));
                        ui.vertical_centered(|ui| {
                            ui.label(
                                RichText::new(tool.name)
                                    .size(if compact_ui { 22.0 } else { 29.0 })
                                    .strong()
                                    .color(CYAN),
                            );
                            ui.add_space(3.0);
                            ui.add(
                                egui::Label::new(
                                    RichText::new(tool.description)
                                        .size(13.0)
                                        .color(Color32::from_rgb(111, 163, 194)),
                                )
                                .halign(Align::Center)
                                .wrap(),
                            );
                            ui.add(
                                egui::Label::new(
                                    RichText::new(format!("Requires: {}", tool.dependencies))
                                        .size(10.5)
                                        .color(MUTED),
                                )
                                .halign(Align::Center)
                                .wrap(),
                            );
                        });
                    });
            });
            ui.add_space(7.0);

            // One connected wizard bar. Tools without options expose only Files and Save.
            let visible_steps = self.wizard_step_sequence();
            let first_label = if self.selected_tool == ToolId::VideoSticker { "Video" } else { "Files" };
            let options_label = if self.selected_tool == ToolId::VideoSticker {
                "Edit"
            } else if self.selected_tool == ToolId::GenerateQr {
                "Create"
            } else {
                "Options"
            };
            egui::Frame::none()
                .fill(PANEL)
                .stroke(Stroke::new(1.0_f32, Color32::from_rgb(24, 76, 106)))
                .rounding(6.0)
                .inner_margin(egui::Margin::symmetric(12.0, 8.0))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    let full_width = ui.available_width();
                    let small_controls = compact_ui || full_width < 680.0;
                    // Preserve full step names on narrow layouts by placing navigation
                    // on a separate row instead of crushing the progress buttons.
                    let controls_width = 96.0;
                    // Allocate the whole row, then position the stepper and navigation
                    // explicitly. No implicit horizontal spacing can push Back/Next inward.
                    let nav_gap = 34.0_f32;
                    let flow_width = (full_width - controls_width - nav_gap).max(0.0);
                    // Hide labels only when the stepper itself has too little room.
                    // This keeps numbered steps readable instead of squeezing their captions.
                    let show_step_labels = flow_width >= 340.0;
                    ui.allocate_ui_with_layout(Vec2::new(full_width, 40.0), Layout::left_to_right(Align::Center), |row_ui| {
                        row_ui.spacing_mut().item_spacing.x = 0.0;
                        let row_rect = row_ui.max_rect();
                        row_ui.allocate_ui_with_layout(Vec2::new(flow_width, 40.0), Layout::left_to_right(Align::Center), |ui| {
                            let spacing = ui.spacing().item_spacing.x;
                            let base_node_width = |step_id: usize| -> f32 {
                                match (step_id, small_controls) {
                                    (0, true) => 94.0,
                                    (1, true) => 112.0,
                                    (2, true) => 86.0,
                                    (0, false) => 100.0,
                                    (1, false) => 136.0,
                                    (2, false) => 144.0,
                                    _ => 100.0,
                                }
                            };
                            let arrow_count = visible_steps.len().saturating_sub(1);
                            let item_count = visible_steps.len() + arrow_count;
                            let total_spacing = spacing * item_count.saturating_sub(1) as f32;
                            // Reserve a little room for the arrows, then shrink step
                            // buttons proportionally when the available width is tight.
                            let base_total_node_width: f32 = visible_steps.iter().map(|step_id| base_node_width(*step_id)).sum();
                            let available_for_nodes = (ui.available_width() - total_spacing - arrow_count as f32 * 8.0).max(0.0);
                            let node_scale = if base_total_node_width > 0.0 {
                                (available_for_nodes / base_total_node_width).min(1.0)
                            } else {
                                1.0
                            };
                            let node_width = |step_id: usize| -> f32 { base_node_width(step_id) * node_scale };
                            let total_node_width: f32 = visible_steps.iter().map(|step_id| node_width(*step_id)).sum();
                            let arrow_width = if arrow_count > 0 {
                                ((ui.available_width() - total_node_width - total_spacing) / arrow_count as f32).max(0.0)
                            } else {
                                0.0
                            };
                            let current_index = visible_steps.iter().position(|step_id| *step_id == self.wizard_step).unwrap_or(0);

                            for (visible_index, step_id) in visible_steps.iter().copied().enumerate() {
                                let label = match step_id {
                                    0 => first_label,
                                    1 => options_label,
                                    _ => "Save",
                                };
                                let active = self.wizard_step == step_id;
                                let complete = current_index > visible_index;
                                let fill = if active { ACTIVE_BG } else { Color32::TRANSPARENT };
                                let edge = Color32::TRANSPARENT;
                                // Keep completion marks independent of fonts; some systems render ✓ as a missing-glyph square.
                                let caption = if show_step_labels {
                                    format!("{}  {label}", visible_index + 1)
                                } else {
                                    (visible_index + 1).to_string()
                                };
                                let step_button = ui.add_sized(
                                    [node_width(step_id), 34.0],
                                    egui::Button::new(RichText::new(caption).font(egui::FontId::monospace(if small_controls { 10.5 } else { 11.5 })).strong().color(if active { CYAN } else if complete { GREEN } else { MUTED }))
                                        .fill(fill)
                                        .stroke(Stroke::new(1.0_f32, edge)),
                                );
                                if step_button.clicked() && !self.running {
                                    if visible_index <= current_index {
                                        self.wizard_step = step_id;
                                    } else if visible_index == current_index + 1 {
                                        let can_advance = match self.wizard_step {
                                            0 => self.can_advance_from_files(),
                                            1 => self.can_advance_from_options(),
                                            _ => false,
                                        };
                                        if can_advance {
                                            self.wizard_step = step_id;
                                        }
                                    }
                                }
                                if visible_index + 1 < visible_steps.len() {
                                    let arrow_color = if current_index > visible_index { GREEN } else { BORDER };
                                    let (rect, _) = ui.allocate_exact_size(Vec2::new(arrow_width, 24.0), egui::Sense::hover());
                                    let y = rect.center().y;
                                    let start = egui::pos2(rect.left() + 2.0, y);
                                    let tip = egui::pos2(rect.right() - 4.0, y);
                                    ui.painter().line_segment([start, tip], Stroke::new(1.5_f32, arrow_color));
                                    ui.painter().line_segment([egui::pos2(tip.x - 6.0, y - 4.0), tip], Stroke::new(1.5_f32, arrow_color));
                                    ui.painter().line_segment([egui::pos2(tip.x - 6.0, y + 4.0), tip], Stroke::new(1.5_f32, arrow_color));
                                }
                            }
                        });
                        let divider_x = row_rect.left() + flow_width + nav_gap * 0.5;
                        row_ui.painter().line_segment(
                            [egui::pos2(divider_x, row_rect.center().y - 12.0),
                             egui::pos2(divider_x, row_rect.center().y + 12.0)],
                            Stroke::new(1.0_f32, Color32::from_rgb(24, 76, 106)),
                        );
                        row_ui.allocate_ui_with_layout(Vec2::new(controls_width, 40.0), Layout::right_to_left(Align::Center), |ui| {
                            let can_next = match self.wizard_step {
                                0 => self.can_advance_from_files(),
                                1 => self.can_advance_from_options(),
                                _ => false,
                            };
                            let current_index = visible_steps.iter().position(|step_id| *step_id == self.wizard_step).unwrap_or(0);
                            let back_enabled = current_index > 0 && !self.running;
                            let next_enabled = current_index + 1 < visible_steps.len() && can_next && !self.running;
                            if square_nav_button(ui, next_enabled, true, "Next step") {
                                if let Some(next_step) = visible_steps.get(current_index + 1) {
                                    self.wizard_step = *next_step;
                                }
                            }
                            ui.add_space(14.0);
                            if square_nav_button(ui, back_enabled, false, "Previous step") {
                                if current_index > 0 {
                                    self.wizard_step = visible_steps[current_index - 1];
                                }
                            }
                        });
                    });
                });
            ui.add_space(8.0);
            egui::ScrollArea::vertical()
                .id_salt(("main-content-scroll-v3", self.selected_tool, self.wizard_step))
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
            if self.dialog_open {
                ui.add_space(5.0);
                ui.label(RichText::new("Waiting for the system dialog…").size(11.0).color(MUTED));
            }
            if dragging_external_files && !self.running {
                ui.add_space(5.0);
                ui.label(RichText::new("Drop files to add them to the list").strong().color(CYAN));
            }
            ui.add_space(8.0);

            egui::Frame::none()
                .fill(PANEL)
                .stroke(Stroke::new(1.0_f32, Color32::from_rgb(24, 76, 106)))
                .rounding(7.0)
                .inner_margin(egui::Margin::same(15.0))
                .show(ui, |ui| {
                // Keep the configuration card aligned with the full content panel rather than
                // sizing it to whichever control happens to be the narrowest.
                ui.set_width(ui.available_width());
                match self.wizard_step {
                    0 => {
                        if self.selected_tool == ToolId::GenerateQr {
                            section_header(ui, "01", "Generate a QR code", "Enter the input on the next step");
                            ui.add_space(12.0);
                            ui.label(RichText::new("This tool creates a PNG from text or a URL and does not require input files.").size(13.0).color(MUTED));
                            ui.add_space(8.0);
                            if ui.button("Go to options →").clicked() { self.wizard_step = 1; }
                        } else {
                        section_header(ui, "01", "Select files", "Select multiple files or drag and drop them here");
                        ui.add_space(14.0);
                        ui.horizontal_wrapped(|ui| {
                            if ui.add_enabled(!self.running && !self.dialog_open, egui::Button::new(RichText::new(format!("{}  Choose files", glyph_text(self.icons_loaded, "󰈔"))).font(icon_font(14.0)).strong()).fill(ACCENT).min_size(Vec2::new(160.0, 40.0))).clicked() { self.choose_files(); }
                            if ui.add_enabled(!self.running && !self.files.is_empty(), egui::Button::new("Clear list")).clicked() { self.files.clear(); self.images_order_manually_edited = false; self.secondary_file = None; self.selection_notice = None; self.dragging_file = None; self.drag_insert_index = None; self.drag_card_size = None; }
                        });
                        ui.add_space(12.0);
                        // Persistent drop target: keep it visible even after files have been added.
                        let drop = egui::Frame::none().fill(if dragging_external_files { ACTIVE_BG } else { INPUT }).stroke(Stroke::new(1.0_f32, if dragging_external_files { CYAN } else { BORDER })).rounding(8.0).inner_margin(egui::Margin::same(16.0)).show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.set_min_height(if self.files.is_empty() { 142.0 } else { 76.0 });
                            ui.vertical_centered(|ui| {
                                ui.add_space(if self.files.is_empty() { 10.0 } else { 0.0 });
                                ui.label(RichText::new(glyph_text(self.icons_loaded, "󰇘")).font(icon_font(if self.files.is_empty() { 28.0 } else { 20.0 })).color(CYAN));
                                ui.label(RichText::new(if dragging_external_files { "Drop files to add them" } else { "Drag files here to add them" }).size(if self.files.is_empty() { 15.0 } else { 13.0 }).strong());
                                if self.files.is_empty() { ui.label(RichText::new("or click “Choose files” above").size(12.0).color(MUTED)); }
                            });
                        });
                        let _ = drop;
                        ui.add_space(8.0);
                        if let Some(notice) = &self.selection_notice {
                            ui.label(RichText::new(notice).size(11.5).color(CYAN));
                        }
                        ui.add_space(8.0);
                        if !self.files.is_empty() {
                            let mut remove_index = None;
                            let mut reorder_request: Option<(usize, usize)> = None;
                            if self.selected_tool == ToolId::ImagesToPdf {
                                ui.label(RichText::new("Images · drag a card to set the export order").size(12.0).color(MUTED));
                                ui.add_space(10.0);
                                let available = ui.available_width().max(190.0);
                                let cols = if available >= 2200.0 { 5usize }
                                    else if available >= 1400.0 { 4usize }
                                    else if available >= 1040.0 { 3usize }
                                    else if available >= 420.0 { 2usize }
                                    else { 1usize };
                                let gap = 10.0;
                                let card_width = ((available - gap * (cols.saturating_sub(1) as f32)) / cols as f32).clamp(190.0, 480.0);
                                let inner_width = (card_width - 22.0).max(168.0);
                                let preview_height = (inner_width * 0.78).clamp(160.0, 270.0);
                                // Keep source data unchanged while dragging; render a projected order
                                // with a real placeholder slot. The card body is draggable except for
                                // the separate functional-control row.
                                let active_drag_path = self.dragging_file.clone()
                                    .filter(|path| self.files.iter().any(|item| item == path));
                                let remaining_files: Vec<PathBuf> = self.files.iter()
                                    .filter(|path| active_drag_path.as_ref() != Some(*path))
                                    .cloned()
                                    .collect();
                                let default_insert_index = active_drag_path.as_ref()
                                    .and_then(|path| self.files.iter().position(|item| item == path))
                                    .unwrap_or(remaining_files.len())
                                    .min(remaining_files.len());
                                let insert_index = if active_drag_path.is_some() {
                                    self.drag_insert_index.unwrap_or(default_insert_index).min(remaining_files.len())
                                } else {
                                    0
                                };
                                let mut layout_items: Vec<Option<PathBuf>> = Vec::with_capacity(self.files.len());
                                if active_drag_path.is_some() {
                                    for slot in 0..=remaining_files.len() {
                                        if slot == insert_index {
                                            layout_items.push(None);
                                        }
                                        if let Some(path) = remaining_files.get(slot) {
                                            layout_items.push(Some(path.clone()));
                                        }
                                    }
                                } else {
                                    layout_items.extend(self.files.iter().cloned().map(Some));
                                }

                                // Geometry collected from the actual layout is used for hit-testing.
                                // Unlike egui's floating dnd_drag_source response, these rects always
                                // belong to the visible cards in the grid.
                                let mut rendered_cards: Vec<(PathBuf, egui::Rect)> = Vec::new();
                                let mut insertion_slot_rect: Option<(usize, egui::Rect)> = None;
                                let mut drag_started: Option<PathBuf> = None;
                                {
                                    let mut index = 0usize;
                                    while index < layout_items.len() {
                                        ui.horizontal_top(|ui| {
                                            for _ in 0..cols {
                                                if index >= layout_items.len() { break; }
                                                let visual_index = index;
                                                match layout_items[index].clone() {
                                                    None => {
                                                        if active_drag_path.is_some() {
                                                            let outer_size = self.drag_card_size.unwrap_or(Vec2::new(card_width, preview_height + 140.0));
                                                            let (_, slot_rect) = ui.allocate_space(outer_size);
                                                            ui.painter().rect_filled(
                                                                slot_rect.shrink(1.0),
                                                                12.0,
                                                                CARD,
                                                            );
                                                            ui.painter().rect_stroke(
                                                                slot_rect.shrink(1.0),
                                                                12.0,
                                                                Stroke::new(1.6_f32, ACCENT),
                                                            );
                                                            ui.painter().text(
                                                                slot_rect.center(),
                                                                egui::Align2::CENTER_CENTER,
                                                                "Drop here",
                                                                FontId::proportional(14.0),
                                                                CYAN,
                                                            );
                                                            insertion_slot_rect = Some((insert_index, slot_rect));
                                                        }
                                                    }
                                                    Some(path) => {
                                                        let current = self.files.iter().position(|item| item == &path).unwrap_or(visual_index);
                                                        let card_frame = egui::Frame::none()
                                                            .fill(Color32::from_rgb(8, 24, 39))
                                                            .stroke(Stroke::new(1.0_f32, Color32::from_rgb(24, 76, 106)))
                                                            .rounding(6.0)
                                                            .inner_margin(egui::Margin::same(10.0));
                                                        let mut controls_rect: Option<egui::Rect> = None;
                                                        let card_response = card_frame.show(ui, |ui| {
                                                            ui.set_width(inner_width);
                                                            ui.vertical_centered(|ui| {
                                                                egui::Frame::none()
                                                                    .fill(PREVIEW)
                                                                    .rounding(8.0)
                                                                    .inner_margin(egui::Margin::same(4.0))
                                                                    .show(ui, |ui| {
                                                                        ui.allocate_ui_with_layout(
                                                                            Vec2::new(inner_width - 8.0, preview_height),
                                                                            Layout::centered_and_justified(egui::Direction::TopDown),
                                                                            |ui| {
                                                                                if let Some(texture) = self.thumbnails.get(&path) {
                                                                                    ui.add(egui::Image::new(texture).max_size(Vec2::new(inner_width - 16.0, preview_height - 8.0)).fit_to_fraction(Vec2::splat(1.0)));
                                                                                } else if self.thumbnail_pending.contains(&path) {
                                                                                    ui.spinner();
                                                                                    ui.label(RichText::new("Loading preview…").size(12.0).color(MUTED));
                                                                                } else if self.thumbnail_errors.contains(&path) {
                                                                                    ui.label(RichText::new("Preview unavailable").size(12.0).color(MUTED));
                                                                                } else {
                                                                                    ui.spinner();
                                                                                }
                                                                            },
                                                                        );
                                                                    });
                                                                ui.add_space(8.0);
                                                                ui.horizontal(|ui| {
                                                                    // Decorative grip remains a hover target, while the full non-button
                                                                    // card body receives the drag interaction after layout is complete.
                                                                    let handle_sense = egui::Sense::hover();
                                                                    let (handle_rect, handle_response) = ui.allocate_exact_size(Vec2::new(34.0, 34.0), handle_sense);
                                                                    let handle_fill = if handle_response.hovered() { HOVER_BG } else { DISABLED_BG };
                                                                    ui.painter().rect_filled(handle_rect, 6.0, handle_fill);
                                                                    // Six-dot grip, drawn directly so it works with any configured font.
                                                                    for row in 0..3 {
                                                                        for col in 0..2 {
                                                                            ui.painter().circle_filled(
                                                                                egui::pos2(handle_rect.center().x + (col as f32 - 0.5) * 6.0, handle_rect.center().y + (row as f32 - 1.0) * 6.0),
                                                                                1.5,
                                                                                if handle_response.hovered() { CYAN } else { MUTED },
                                                                            );
                                                                        }
                                                                    }
                                                                    let _ = handle_response.on_hover_text("Drag the card from anywhere except its buttons");
                                                                    ui.vertical(|ui| {
                                                                        ui.label(RichText::new(format!("Page {}", visual_index + 1)).strong().size(14.0));
                                                                        ui.add(egui::Label::new(RichText::new(path.file_name().and_then(|s| s.to_str()).unwrap_or("Image")).size(12.0).color(MUTED)).truncate())
                                                                            .on_hover_text(path.display().to_string());
                                                                    });
                                                                });
                                                                ui.add_space(6.0);
                                                                let controls_row = ui.horizontal(|ui| {
                                                                    if reorder_arrow_button(ui, current > 0 && !self.running && self.dragging_file.is_none(), true, "Move page up") {
                                                                        reorder_request = Some((current, current.saturating_sub(1)));
                                                                    }
                                                                    if ui.add_enabled(!self.running && self.dragging_file.is_none(), egui::Button::new("Remove").min_size(Vec2::new((inner_width - 104.0).max(64.0), 34.0))).clicked() { remove_index = Some(current); }
                                                                    if reorder_arrow_button(ui, current + 1 < self.files.len() && !self.running && self.dragging_file.is_none(), false, "Move page down") {
                                                                        reorder_request = Some((current, current + 2));
                                                                    }
                                                                });
                                                                controls_rect = Some(controls_row.response.rect);
                                                            });
                                                        });
                                                        let card_rect = card_response.response.rect;
                                                        // Make nearly the entire card draggable, excluding the functional
                                                        // button row. This avoids a global overlay over the buttons while
                                                        // letting image, filename, page number, grip, and blank card space
                                                        // all act as the drag source.
                                                        let drag_bottom = controls_rect
                                                            .map(|rect| rect.min.y - 2.0)
                                                            .unwrap_or(card_rect.max.y - 42.0)
                                                            .clamp(card_rect.min.y, card_rect.max.y);
                                                        let drag_rect = egui::Rect::from_min_max(
                                                            card_rect.min,
                                                            egui::pos2(card_rect.max.x, drag_bottom),
                                                        );
                                                        let drag_sense = if !self.running && self.dragging_file.is_none() {
                                                            egui::Sense::click_and_drag()
                                                        } else {
                                                            egui::Sense::hover()
                                                        };
                                                        let drag_response = ui.interact(
                                                            drag_rect,
                                                            ui.id().with(("image-page-drag-zone", path.clone())),
                                                            drag_sense,
                                                        );
                                                        if drag_response.drag_started() && drag_started.is_none() {
                                                            drag_started = Some(path.clone());
                                                        }
                                                        rendered_cards.push((path.clone(), card_rect));
                                                    }
                                                }
                                                index += 1;
                                            }
                                        });
                                        ui.add_space(10.0);
                                    }
                                }

                                // Start the custom drag only after the layout pass, so all widgets in this
                                // frame use one consistent order and one consistent set of hit rectangles.
                                if active_drag_path.is_none() {
                                    if let Some(path) = drag_started {
                                        if let Some((_, rect)) = rendered_cards.iter().find(|(item, _)| item == &path) {
                                            self.drag_card_size = Some(rect.size());
                                        }
                                        let from = self.files.iter().position(|item| item == &path).unwrap_or(0);
                                        self.drag_insert_index = Some(from.min(self.files.len().saturating_sub(1)));
                                        self.dragging_file = Some(path);
                                        ctx.request_repaint();
                                    }
                                }

                                // Pick the insertion slot from card rectangles, not egui's drag-source
                                // responses. The preview is paint-only and therefore cannot block this test.
                                if active_drag_path.is_some() {
                                    if let (Some(pointer), true) = (
                                        ui.input(|i| i.pointer.interact_pos()),
                                        ui.input(|i| i.pointer.primary_down()),
                                    ) {
                                        let mut next_insert = None;
                                        if let Some((slot_index, slot_rect)) = insertion_slot_rect {
                                            if slot_rect.contains(pointer) {
                                                next_insert = Some(slot_index);
                                            }
                                        }
                                        if next_insert.is_none() {
                                            if let Some((target_path, target_rect)) = rendered_cards.iter().find(|(_, rect)| rect.contains(pointer)) {
                                                if let Some(target_position) = remaining_files.iter().position(|item| item == target_path) {
                                                    let after = if cols == 1 {
                                                        pointer.y >= target_rect.center().y
                                                    } else {
                                                        pointer.x >= target_rect.center().x
                                                    };
                                                    next_insert = Some((target_position + usize::from(after)).min(remaining_files.len()));
                                                }
                                            }
                                        }
                                        if let Some(next_insert) = next_insert {
                                            if self.drag_insert_index != Some(next_insert) {
                                                self.drag_insert_index = Some(next_insert);
                                                ctx.request_repaint();
                                            }
                                        }
                                    }
                                }

                                // Draw a compact, non-interactive preview. Painting cannot intercept pointer hits.
                                if let (Some(path), Some(pointer)) = (
                                    active_drag_path.as_ref(),
                                    ctx.input(|i| i.pointer.interact_pos()),
                                ) {
                                    let outer_size = self.drag_card_size.unwrap_or(Vec2::new(card_width, preview_height + 140.0));
                                    let preview_scale = 0.58;
                                    let preview_size = outer_size * preview_scale;
                                    let preview_rect = egui::Rect::from_min_size(pointer + Vec2::new(14.0, 14.0), preview_size);
                                    let painter = ctx.layer_painter(egui::LayerId::new(
                                        egui::Order::Tooltip,
                                        egui::Id::new("forgebox-image-page-drag-preview"),
                                    ));
                                    painter.rect_filled(preview_rect, 12.0, Color32::from_rgba_unmultiplied(8, 24, 39, 242));
                                    painter.rect_stroke(preview_rect, 12.0, Stroke::new(1.6_f32, ACCENT));
                                    let thumb_rect = egui::Rect::from_min_size(
                                        preview_rect.min + Vec2::new(9.0, 9.0),
                                        Vec2::new((preview_rect.width() - 18.0).max(1.0), (preview_height * preview_scale).min(preview_rect.height() * 0.66).max(1.0)),
                                    );
                                    painter.rect_filled(thumb_rect, 8.0, PREVIEW);
                                    if let Some(texture) = self.thumbnails.get(path) {
                                        let texture_size = texture.size_vec2();
                                        if texture_size.x > 0.0 && texture_size.y > 0.0 {
                                            let scale = ((thumb_rect.width() - 12.0).max(1.0) / texture_size.x)
                                                .min((thumb_rect.height() - 12.0).max(1.0) / texture_size.y);
                                            let image_size = texture_size * scale;
                                            let image_rect = egui::Rect::from_center_size(thumb_rect.center(), image_size);
                                            painter.image(
                                                texture.id(),
                                                image_rect,
                                                egui::Rect::from_min_max(egui::Pos2::ZERO, egui::pos2(1.0, 1.0)),
                                                Color32::from_white_alpha(235),
                                            );
                                        }
                                    }
                                    let dragged_page = self.files.iter().position(|item| item == path).unwrap_or(0);
                                    painter.text(
                                        egui::pos2(preview_rect.center().x, thumb_rect.bottom() + 17.0),
                                        egui::Align2::CENTER_CENTER,
                                        format!("Page {}", dragged_page + 1),
                                        FontId::proportional(13.0),
                                        TEXT,
                                    );
                                    let raw_name = path.file_name().and_then(|s| s.to_str()).unwrap_or("Image");
                                    let file_name = if raw_name.chars().count() > 32 {
                                        format!("{}…", raw_name.chars().take(31).collect::<String>())
                                    } else {
                                        raw_name.to_owned()
                                    };
                                    painter.text(
                                        egui::pos2(preview_rect.center().x, thumb_rect.bottom() + 36.0),
                                        egui::Align2::CENTER_CENTER,
                                        file_name,
                                        FontId::proportional(11.5),
                                        MUTED,
                                    );
                                }

                                // Commit only when the pointer is released. During the drag, the cards
                                // above are a projected ordering; the actual paths remain untouched.
                                if self.dragging_file.is_some() {
                                    let cancel_drag = ui.input(|i| i.key_pressed(egui::Key::Escape));
                                    let pointer_released = !ui.input(|i| i.pointer.primary_down());
                                    if cancel_drag || pointer_released {
                                        if !cancel_drag {
                                            if let Some(dragged_path) = self.dragging_file.clone() {
                                                if let Some(from) = self.files.iter().position(|path| path == &dragged_path) {
                                                    let target = self.drag_insert_index.unwrap_or(from).min(self.files.len().saturating_sub(1));
                                                    reorder_item_to_index(&mut self.files, from, target);
                                                    if self.selected_tool == ToolId::ImagesToPdf {
                                                        self.images_order_manually_edited = true;
                                                    }
                                                }
                                            }
                                        }
                                        self.dragging_file = None;
                                        self.drag_insert_index = None;
                                        self.drag_card_size = None;
                                        ctx.request_repaint();
                                    }
                                }
                            } else {
                                // Keep one vertical scroller for the whole page; nested lists steal wheel events.
                                for (index, path) in self.files.iter().enumerate() {
                                        egui::Frame::none().fill(Color32::from_rgb(8, 24, 39)).rounding(8.0).inner_margin(egui::Margin::symmetric(11.0, 8.0)).show(ui, |ui| {
                                            ui.horizontal(|ui| {
                                                ui.label(RichText::new(glyph_text(self.icons_loaded, file_glyph(path))).font(icon_font(17.0)).color(CYAN));
                                                ui.vertical(|ui| {
                                                    ui.add(egui::Label::new(RichText::new(path.file_name().and_then(|s| s.to_str()).unwrap_or("File")).size(13.0).strong()).truncate())
                                                        .on_hover_text(path.file_name().map(|name| name.to_string_lossy().into_owned()).unwrap_or_default());
                                                    ui.add(egui::Label::new(RichText::new(path.parent().unwrap_or(path).display().to_string()).size(10.5).color(MUTED)).truncate())
                                                        .on_hover_text(path.display().to_string());
                                                });
                                                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                                    if ui.add_enabled(!self.running, egui::Button::new("×")).on_hover_text("Remove file from list").clicked() { remove_index = Some(index); }
                                                    if self.selected_tool == ToolId::PdfMerge {
                                                        if reorder_arrow_button(ui, index + 1 < self.files.len() && !self.running, false, "Move PDF down") { reorder_request = Some((index, index + 2)); }
                                                        if reorder_arrow_button(ui, index > 0 && !self.running, true, "Move PDF up") { reorder_request = Some((index, index - 1)); }
                                                    }
                                                });
                                            });
                                        });
                                        ui.add_space(5.0);
                                }
                            }
                            if let Some((from, insertion_index)) = reorder_request {
                                if !self.running && from < self.files.len() {
                                    reorder_item(&mut self.files, from, insertion_index);
                                    if self.selected_tool == ToolId::ImagesToPdf {
                                        self.images_order_manually_edited = true;
                                    }
                                }
                            }
                            if let Some(index) = remove_index {
                                if index < self.files.len() && !self.running {
                                    self.files.remove(index);
                                    if self.selected_tool == ToolId::ImagesToPdf && self.files.is_empty() {
                                        self.images_order_manually_edited = false;
                                    }
                                    if self.selected_tool == ToolId::VideoSticker {
                                        self.video_sticker.set_input(self.files.first().cloned());
                                    }
                                }
                            }
                            ui.add_space(5.0);
                            ui.label(RichText::new(format!("Files selected: {}", self.files.len())).size(12.0).color(MUTED));
                            if self.selected_tool == ToolId::PdfWatermark {
                                ui.add_space(10.0);
                                ui.horizontal(|ui| {
                                    ui.label("Watermark PDF:");
                                    if ui.add_enabled(!self.dialog_open && !self.running, egui::Button::new("Browse…")).clicked() { self.choose_secondary_file(); }
                                });
                                if let Some(path) = &self.secondary_file { ui.label(RichText::new(path.display().to_string()).size(11.0).color(CYAN)); }
                            }
                        }
                        }
                    }
                    1 => {
                        if self.selected_tool == ToolId::VideoSticker {
                            section_header(ui, "02", "Edit video sticker", "");
                        } else {
                            section_header(ui, "02", "Configure task", "Only options relevant to the selected tool");
                        }
                        ui.add_space(8.0);
                        ui.add_enabled_ui(!self.running, |ui| parameter_ui(ui, self));
                        ui.add_space(8.0);
                        if self.running { ui.label(RichText::new("Settings are locked while processing.").size(11.0).color(MUTED)); }
                    }
                    _ => {
                        let save_step_number = visible_steps.iter().position(|step_id| *step_id == 2)
                            .map(|visible_index| visible_index + 1)
                            .unwrap_or(visible_steps.len());
                        section_header(ui, &format!("{save_step_number:02}"), "Save output", "Choose an output folder, then start processing");
                        ui.add_space(8.0);
                        ui.label(RichText::new("Output folder").strong().size(13.0));
                        ui.add_space(7.0);
                        egui::Frame::none()
                            .fill(INPUT)
                            .stroke(Stroke::new(1.0_f32, BORDER))
                            .rounding(6.0)
                            .inner_margin(egui::Margin::symmetric(10.0, 8.0))
                            .show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    ui.label(RichText::new(glyph_text(self.icons_loaded, "󰉋")).font(icon_font(17.0)).color(CYAN));
                                    ui.add(egui::Label::new(RichText::new(self.output_dir.display().to_string()).size(13.0)).truncate());
                                });
                            });
                        ui.add_space(8.0);
                        if ui.add_enabled(!self.dialog_open && !self.running, egui::Button::new("Choose folder…").min_size(Vec2::new(150.0, 36.0))).clicked() {
                            self.choose_output_folder();
                        }
                        ui.add_space(10.0);
                        let can_change_queue_mode = !self.running
                            && !self.queue.iter().any(|entry| entry.status == QueueStatus::Pending);
                        let mut queue_mode_changed = false;
                        ui.horizontal(|ui| {
                            let response = ui.add_enabled(
                                can_change_queue_mode,
                                egui::Checkbox::new(&mut self.queue_mode, "Queue multiple tasks"),
                            );
                            queue_mode_changed = response.changed();
                            response.on_hover_text("Off: run this conversion immediately. On: stage several tasks, then run them together.");
                        });
                        if queue_mode_changed {
                            self.queue.clear();
                            self.queue_run_indices.clear();
                        }
                        ui.label(RichText::new(if self.queue_mode {
                            "Add tasks to the queue, then run them in the order shown below."
                        } else {
                            "The selected files will be converted immediately."
                        }).size(11.0).color(MUTED));
                        ui.add_space(6.0);
                        let can_run = self.can_run();
                        let completed_successfully = !self.running
                            && !self.queue_mode
                            && self.logs.iter().any(|(ok, message)| *ok && message.starts_with("Done:"));
                        let action_label = if self.queue_mode {
                            "Add to queue"
                        } else if self.logs.iter().any(|(ok, _)| !ok) {
                            "Try again"
                        } else {
                            "Convert now"
                        };
                        let action_glyph = if self.queue_mode { "󰐕" } else { "󰄬" };
                        // On success, the completion card replaces the primary action.
                        // A single "Convert again" action lives inside that card.
                        if !self.running && !completed_successfully
                            && ui.add_enabled(can_run, egui::Button::new(RichText::new(format!("{}  {action_label}", glyph_text(self.icons_loaded, action_glyph))).font(icon_font(16.0)).strong()).fill(if can_run { ACCENT } else { Color32::from_rgb(15, 35, 52) }).min_size(Vec2::new(ui.available_width(), 44.0))).clicked()
                        {
                            self.start_job();
                        }
                        if !self.running && !can_run {
                            let reason = match self.selected_tool {
                                ToolId::GenerateQr => "Enter text or a URL in the Options step first.",
                                ToolId::PdfMerge if self.files.len() < 2 => "Select at least two PDF files to merge.",
                                ToolId::PdfWatermark if self.secondary_file.is_none() => "Select the watermark PDF in the first step.",
                                _ => "Add at least one input file in the first step.",
                            };
                            ui.add_space(4.0);
                            ui.label(RichText::new(reason).size(11.5).color(MUTED));
                        }

                        // One live status area for running, success or error; never duplicate status below the card.
                        if self.running || !self.logs.is_empty() {
                            ui.add_space(12.0);
                            let has_error = self.logs.iter().any(|(ok, message)| !ok && !message.starts_with("Open folder:"));
                            let folder_open_error = self.logs.iter().find(|(ok, message)| !*ok && message.starts_with("Open folder:")).map(|(_, message)| message.clone());
                            let has_warning = self.logs.iter().any(|(ok, message)| *ok && message.starts_with("Warning:"));
                            let success_count = self.logs.iter().filter(|(ok, message)| *ok && message.starts_with("Done:")).count();
                            let (status_fill, status_edge) = if self.running {
                                (STATUS_RUNNING, STATUS_RUNNING_BORDER)
                            } else if self.completed_cancelled {
                                (STATUS_WARNING, STATUS_WARNING_BORDER)
                            } else if has_error {
                                (STATUS_ERROR, STATUS_ERROR_BORDER)
                            } else if has_warning {
                                (STATUS_WARNING, STATUS_WARNING_BORDER)
                            } else {
                                (STATUS_SUCCESS, STATUS_SUCCESS_BORDER)
                            };
                            egui::Frame::none()
                                .fill(status_fill)
                                .stroke(Stroke::new(1.0_f32, status_edge))
                                .rounding(10.0)
                                .inner_margin(egui::Margin::symmetric(12.0, 10.0))
                                .show(ui, |ui| {
                                    ui.set_width(ui.available_width());
                                    ui.horizontal(|ui| {
                                        if self.running {
                                            ui.spinner();
                                            ui.vertical(|ui| {
                                                ui.label(RichText::new(format!("Processing: {}", self.active_task_name)).strong().color(CYAN));
                                                let detail = if self.cancel_requested {
                                                    "Waiting for the active process to stop…".to_owned()
                                                } else if self.execution_status.is_empty() {
                                                    "ForgeBox will show the result here when the task finishes.".to_owned()
                                                } else {
                                                    self.execution_status.clone()
                                                };
                                                if self.active_queue_mode {
                                                    ui.label(RichText::new(format!("Task {} of {} · {} finished", self.active_queue_index + 1, self.queue_total, self.queue_finished)).size(11.0).color(MUTED));
                                                    let progress = if self.queue_total == 0 { 0.0 } else { self.queue_finished as f32 / self.queue_total as f32 };
                                                    ui.add(egui::ProgressBar::new(progress.clamp(0.0, 1.0)).desired_width(210.0).desired_height(6.0));
                                                }
                                                ui.label(RichText::new(detail).size(11.5).color(MUTED));
                                            });
                                            ui.add_space(8.0);
                                            ui.add_enabled_ui(!self.cancel_requested, |ui| {
                                                if ui.button(if self.cancel_requested {
                                                    "Stopping…"
                                                } else if self.active_queue_mode {
                                                    "Stop queue"
                                                } else {
                                                    "Cancel conversion"
                                                }).clicked() {
                                                    self.cancel_job();
                                                }
                                            });
                                        } else if self.completed_cancelled {
                                            let (icon_rect, _) = ui.allocate_exact_size(Vec2::new(18.0, 22.0), egui::Sense::hover());
                                            ui.painter().text(icon_rect.center(), egui::Align2::CENTER_CENTER, "!", FontId::proportional(18.0), WARNING);
                                            ui.vertical(|ui| {
                                                ui.label(RichText::new(if self.active_queue_mode { "Queue stopped" } else { "Conversion cancelled" }).strong().color(WARNING));
                                                ui.label(RichText::new("The active process was stopped and remaining tasks were cancelled. Completed files remain available.").size(11.5).color(MUTED));
                                            });
                                        } else if has_error {
                                            ui.label(RichText::new("✕").size(18.0).strong().color(RED));
                                            ui.vertical(|ui| {
                                                ui.label(RichText::new(if self.active_queue_mode { "Queue finished with errors" } else { "Conversion failed" }).strong().color(RED));
                                                for (_, message) in self.logs.iter().filter(|(ok, _)| !*ok) {
                                                    ui.add(egui::Label::new(RichText::new(message).size(12.0).color(TEXT).strong()).wrap());
                                                }
                                            });
                                        } else {
                                            if has_warning {
                                                let (icon_rect, _) = ui.allocate_exact_size(Vec2::new(18.0, 22.0), egui::Sense::hover());
                                                ui.painter().text(icon_rect.center(), egui::Align2::CENTER_CENTER, "!", FontId::proportional(18.0), WARNING);
                                            } else {
                                                let (check_rect, _) = ui.allocate_exact_size(Vec2::new(18.0, 22.0), egui::Sense::hover());
                                                paint_check_mark(ui.painter(), check_rect.center(), 2.0, GREEN);
                                            }
                                            ui.vertical(|ui| {
                                                let summary = if has_warning {
                                                    if self.active_queue_mode {
                                                        format!("Queue completed with warnings · {success_count} task(s)")
                                                    } else {
                                                        "Conversion completed with warnings".to_owned()
                                                    }
                                                } else if success_count > 0 {
                                                    if self.active_queue_mode {
                                                        format!("Queue completed · {success_count} task(s)")
                                                    } else {
                                                        "Conversion completed".to_owned()
                                                    }
                                                } else {
                                                    self.logs.first().map(|(_, message)| message.clone()).unwrap_or_else(|| "Task completed".into())
                                                };
                                                ui.label(RichText::new(summary).strong().color(if has_warning { WARNING } else { GREEN }));
                                                if let Some((_, message)) = self.logs.iter().find(|(ok, message)| *ok && message.starts_with("Done:")) {
                                                    ui.add(egui::Label::new(RichText::new(message.trim_start_matches("Done:").trim()).size(11.5).color(MUTED)).truncate())
                                                        .on_hover_text(message.trim_start_matches("Done:").trim());
                                                }
                                                for (_, warning) in self.logs.iter().filter(|(ok, message)| *ok && message.starts_with("Warning:")) {
                                                    ui.add(egui::Label::new(RichText::new(warning).size(11.5).color(WARNING)).wrap());
                                                }
                                                if let Some(error) = folder_open_error.as_ref() {
                                                    ui.add(egui::Label::new(RichText::new(error).size(11.5).color(RED)).wrap());
                                                }
                                            });

                                        }
                                        if !self.running {
                                            if completed_successfully && ui.button("Convert again").clicked() {
                                                self.start_job();
                                            }
                                            if let Some(output_dir) = self.last_output_dir.clone() {
                                                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                                    if ui.button("Open folder").clicked() {
                                                        self.logs.retain(|(_, message)| !message.starts_with("Open folder:"));
                                                        #[cfg(target_os = "linux")]
                                                        {
                                                            let directory = if output_dir.is_dir() {
                                                                Some(output_dir.clone())
                                                            } else {
                                                                output_dir.parent().filter(|path| path.is_dir()).map(PathBuf::from)
                                                            };
                                                            if let Some(directory) = directory {
                                                                let status_tx = self.status_tx.clone();
                                                                std::thread::spawn(move || {
                                                                    if let Err(error) = super::super::open_folder::open_folder(&directory) {
                                                                        let _ = status_tx.send(format!("OPEN_FOLDER_ERROR:{error}"));
                                                                    }
                                                                });
                                                            }
                                                        }
                                                        #[cfg(target_os = "macos")]
                                                        { let _ = std::process::Command::new("open").arg(&output_dir).spawn(); }
                                                    }
                                                });
                                            }
                                        }
                                    });
                                });
                        }
                    }
                }
                // Keep the queue visible while preparing the next task, including
                // immediately after Add to queue resets the editor to the Files step.
                self.render_queue(ui);
            });
            });
        });
    }

    fn render_studio_workspace(
        &mut self,
        ui: &mut egui::Ui,
        dragging_external_files: bool,
    ) {
        let is_qr = self.selected_tool == ToolId::GenerateQr;
        render_studio_stepper(
            ui,
            if is_qr { ["CONTENT", "DESIGN", "EXPORT"] } else { ["CLIP", "FRAME", "EXPORT"] },
        );
        ui.add_space(14.0);

        egui::ScrollArea::vertical()
            .id_salt(("forgebox-studio-scroll", self.selected_tool))
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                if dragging_external_files && !self.running {
                    ui.label(RichText::new("Drop files to add them").strong().color(CYAN));
                    ui.add_space(7.0);
                }

                if self.selected_tool == ToolId::GenerateQr {
                    let actions = self.qr_editor.render(
                        ui,
                        self.dialog_open,
                        self.running,
                        self.queue_mode,
                        &self.output_dir,
                    );
                    if actions.choose_logo { self.choose_qr_logo(); }
                    if actions.choose_output_folder { self.choose_output_folder(); }
                    if actions.export { self.start_job(); }
                } else {
                    let actions = self.video_sticker.render_studio(
                        ui,
                        self.dialog_open,
                        self.running,
                        self.queue_mode,
                        &self.output_dir,
                    );
                    if actions.choose_video { self.choose_files(); }
                    if actions.choose_output_folder { self.choose_output_folder(); }
                    if actions.export { self.start_job(); }
                }
            });

        self.render_studio_status(ui);
        self.render_queue(ui);
    }

    fn render_studio_status(&mut self, ui: &mut egui::Ui) {
        if self.running {
            ui.add_space(12.0);
            egui::Frame::none()
                .fill(STATUS_RUNNING)
                .stroke(Stroke::new(1.0_f32, STATUS_RUNNING_BORDER))
                .rounding(8.0)
                .inner_margin(egui::Margin::symmetric(12.0, 10.0))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.spinner();
                        ui.vertical(|ui| {
                            ui.label(RichText::new(format!("Processing: {}", self.active_task_name)).strong().color(CYAN));
                            ui.label(RichText::new(if self.cancel_requested {
                                "Waiting for the active process to stop…"
                            } else if self.execution_status.is_empty() {
                                "Preparing output…"
                            } else {
                                self.execution_status.as_str()
                            }).size(11.0).color(MUTED));
                        });
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if ui.add_enabled(!self.cancel_requested, egui::Button::new("Cancel")).clicked() {
                                self.cancel_job();
                            }
                        });
                    });
                });
            return;
        }
        if self.logs.is_empty() { return; }

        let has_error = self.logs.iter().any(|(ok, message)| !ok && !message.starts_with("Open folder:"));
        let has_warning = self.logs.iter().any(|(ok, message)| *ok && message.starts_with("Warning:"));
        let has_success = self.logs.iter().any(|(ok, message)| *ok && message.starts_with("Done:"));
        let (fill, edge, tint, heading) = if self.completed_cancelled {
            (STATUS_WARNING, STATUS_WARNING_BORDER, WARNING, "Export cancelled")
        } else if has_error {
            (STATUS_ERROR, STATUS_ERROR_BORDER, RED, "Export failed")
        } else if has_warning {
            (STATUS_WARNING, STATUS_WARNING_BORDER, WARNING, "Export completed with warnings")
        } else if has_success {
            (STATUS_SUCCESS, STATUS_SUCCESS_BORDER, GREEN, "Export completed")
        } else {
            return;
        };

        ui.add_space(12.0);
        egui::Frame::none()
            .fill(fill)
            .stroke(Stroke::new(1.0_f32, edge))
            .rounding(8.0)
            .inner_margin(egui::Margin::symmetric(12.0, 10.0))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        ui.label(RichText::new(heading).strong().color(tint));
                        for (_, message) in self.logs.iter().filter(|(ok, message)| !*ok || message.starts_with("Done:") || message.starts_with("Warning:")) {
                            ui.add(egui::Label::new(RichText::new(message).size(11.0).color(TEXT_SECONDARY)).wrap());
                        }
                    });
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if let Some(output_dir) = self.last_output_dir.clone() {
                            if ui.button("Open folder").clicked() {
                                #[cfg(target_os = "linux")]
                                {
                                    let directory = if output_dir.is_dir() {
                                        Some(output_dir.clone())
                                    } else {
                                        output_dir.parent().filter(|path| path.is_dir()).map(PathBuf::from)
                                    };
                                    if let Some(directory) = directory {
                                        std::thread::spawn(move || {
                                            let _ = super::super::open_folder::open_folder(&directory);
                                        });
                                    }
                                }
                                #[cfg(target_os = "macos")]
                                { let _ = std::process::Command::new("open").arg(&output_dir).spawn(); }
                            }
                        }
                    });
                });
            });
    }
}

fn render_studio_stepper(ui: &mut egui::Ui, labels: [&str; 3]) {
    egui::Frame::none()
        .fill(PANEL)
        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(24, 76, 106)))
        .rounding(7.0)
        .inner_margin(egui::Margin::symmetric(12.0, 8.0))
        .show(ui, |ui| {
            let width = ui.available_width();
            let step_width = (width - 72.0).max(0.0) / 3.0;
            ui.allocate_ui_with_layout(
                Vec2::new(width, 38.0),
                Layout::left_to_right(Align::Center),
                |ui| {
                    for (index, label) in labels.iter().enumerate() {
                        ui.add_sized(
                            [step_width, 34.0],
                            egui::Button::new(
                                RichText::new(format!("{}  {}", index + 1, label))
                                    .font(FontId::monospace(11.0))
                                    .strong()
                                    .color(if index == 0 { CYAN } else { MUTED }),
                            )
                            .fill(if index == 0 { ACTIVE_BG } else { Color32::TRANSPARENT })
                            .stroke(Stroke::NONE),
                        );
                        if index < 2 {
                            let (rect, _) = ui.allocate_exact_size(Vec2::new(36.0, 24.0), egui::Sense::hover());
                            let y = rect.center().y;
                            let start = egui::pos2(rect.left() + 2.0, y);
                            let tip = egui::pos2(rect.right() - 5.0, y);
                            ui.painter().line_segment([start, tip], Stroke::new(1.3_f32, BORDER));
                            ui.painter().line_segment([egui::pos2(tip.x - 5.0, y - 3.0), tip], Stroke::new(1.3_f32, BORDER));
                            ui.painter().line_segment([egui::pos2(tip.x - 5.0, y + 3.0), tip], Stroke::new(1.3_f32, BORDER));
                        }
                    }
                },
            );
        });
}

