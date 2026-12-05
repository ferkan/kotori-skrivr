//! Status bar rendering for the Ferrite application.
//!
//! This module renders the bottom status bar with file path, encoding selector,
//! line/column info, word count, CSV controls, and toast messages.

use super::FerriteApp;
use crate::config::ViewMode;
use crate::markdown::{
    delimiter_display_name, delimiter_symbol, get_tabular_file_type, DELIMITERS,
};
use crate::theme::accent;
use crate::ui::phosphor_icons::{phosphor_rich_text, CHECK, FILE_TEXT, FOLDER, QUESTION};
use eframe::egui;
use log::{debug, warn};
use rust_i18n::t;

impl FerriteApp {
    /// Render the bottom status bar panel.
    ///
    /// Returns (toggle_rainbow_columns, pending_encoding_change).
    pub(crate) fn render_status_bar(
        &mut self,
        ui: &mut egui::Ui,
        is_dark: bool,
    ) -> (bool, Option<&'static str>) {
        let ctx = ui.ctx().clone();
        let mut toggle_rainbow_columns = false;
        let mut pending_encoding_change: Option<&'static str> = None;

        egui::Panel::bottom("status_bar").show_inside(ui, |ui| {
            ui.horizontal(|ui| {
                let ferrite_accent = self.state.settings.ferrite_accent_rgb();
                let status_accent = if is_dark {
                    accent::lerp_color(ferrite_accent, egui::Color32::WHITE, 0.26)
                } else {
                    accent::lerp_color(ferrite_accent, egui::Color32::BLACK, 0.38)
                };

                // The right cluster (counts, encoding, branch, help) is laid out
                // right-to-left from the window edge, independently of what the
                // left cluster already used. Confine the left cluster to the room
                // the right one left last frame, and truncate its text, so a long
                // path or toast elides instead of drawing over the counts. Same
                // technique as `egui::Sides`, which can't be used directly because
                // both clusters borrow `self` mutably.
                let right_width_id = ui.id().with("status_bar_right_width");
                let right_width: f32 = ui.data(|d| d.get_temp(right_width_id)).unwrap_or(0.0);
                let row = ui.available_rect_before_wrap();
                let left_max_x = (row.max.x - right_width - ui.spacing().item_spacing.x).max(row.min.x);
                let left_rect = egui::Rect::from_min_max(row.min, egui::pos2(left_max_x, row.max.y));
                ui.scope_builder(
                    egui::UiBuilder::new()
                        .max_rect(left_rect)
                        .layout(egui::Layout::left_to_right(egui::Align::Center)),
                    |ui| {
                        ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Truncate);

                    // Left side: File path (clickable for recent files popup)
                    let path_display = if let Some(tab) = self.state.active_tab() {
                        if tab.is_special() {
                            // Settings / Welcome: not an untitled document.
                            String::new()
                        } else {
                            tab.path
                                .as_ref()
                                .map(|p| home_relative(p))
                                .unwrap_or_else(|| t!("status.untitled").to_string())
                        }
                    } else {
                        t!("status.no_file").to_string()
                    };

                    // Make the file path a clickable button that opens the recent items popup
                    let has_recent_files = !self.state.settings.recent_files.is_empty();
                    let has_recent_folders = !self.state.settings.recent_workspaces.is_empty();
                    let has_recent_items = has_recent_files || has_recent_folders;
                    let popup_id = ui.make_persistent_id("recent_items_popup");

                    let button_response = ui.add(egui::Button::new(&path_display).frame(false).sense(
                        if has_recent_items {
                            egui::Sense::click()
                        } else {
                            egui::Sense::hover()
                        },
                    ));

                    if has_recent_items {
                        button_response
                            .clone()
                            .on_hover_text(t!("tooltip.recent_items").to_string());
                    }

                    // Toggle popup on click (Popup::open_bool keeps it alive each frame while open).
                    if button_response.clicked() && has_recent_items {
                        self.state.ui.show_recent_files_popup = !self.state.ui.show_recent_files_popup;
                    }

                    // Show recent items popup (files and folders)
                    if self.state.ui.show_recent_files_popup && has_recent_items {
                        // Collect recent items before creating the popup to avoid borrow issues
                        let recent_files: Vec<_> = self
                            .state
                            .settings
                            .recent_files
                            .iter()
                            .take(10)
                            .cloned()
                            .collect();
                        let recent_folders: Vec<_> = self
                            .state
                            .settings
                            .recent_workspaces
                            .iter()
                            .take(5)
                            .cloned()
                            .collect();

                        // Position popup above the button so it doesn't cover the filename
                        // Calculate position: start from left edge, place above with some margin
                        let popup_pos = egui::pos2(
                            button_response.rect.left(),
                            button_response.rect.top() - 8.0, // Small gap above button
                        );
                        // egui 0.34: Popup API replaces Area + manual click-outside (CloseOnClickOutside).
                        let popup_response = egui::Popup::new(
                            popup_id,
                            ctx.clone(),
                            egui::PopupAnchor::Position(popup_pos),
                            button_response.layer_id,
                        )
                        .open_bool(&mut self.state.ui.show_recent_files_popup)
                        .align(egui::emath::RectAlign::BOTTOM_START)
                        .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
                        .show(|ui| {
                            egui::Frame::popup(ui.style())
                                .show(ui, |ui| {
                                    // Use two-column layout if we have both files and folders
                                    let show_both_columns =
                                        !recent_files.is_empty() && !recent_folders.is_empty();

                                    // Action to perform after popup closes
                                    // (PathBuf, is_file, with_focus)
                                    let mut action: Option<(std::path::PathBuf, bool, bool)> = None;

                                    // Theme-aware colors
                                    let name_color = if is_dark {
                                        egui::Color32::from_rgb(220, 220, 220)
                                    } else {
                                        egui::Color32::from_rgb(30, 30, 30)
                                    };
                                    let secondary_color = if is_dark {
                                        egui::Color32::from_rgb(160, 160, 160)
                                    } else {
                                        egui::Color32::from_rgb(80, 80, 80)
                                    };
                                    let folder_icon_color = if is_dark {
                                        egui::Color32::from_rgb(255, 200, 100) // Yellow/gold for folders
                                    } else {
                                        egui::Color32::from_rgb(180, 140, 50)
                                    };

                                    if show_both_columns {
                                        // Stacked vertical layout: Files section, then Folders section
                                        ui.set_min_width(300.0);

                                        // Recent Files section
                                        ui.label(
                                            egui::RichText::new(t!("menu.file.recent").to_string())
                                                .font(crate::fonts::chrome_bold_font(crate::theme::typescale::chrome::BODY)),
                                        );
                                        ui.separator();

                                        for path in &recent_files {
                                            let file_name = path
                                                .file_name()
                                                .and_then(|n| n.to_str())
                                                .unwrap_or("Unknown");
                                            let parent_dir =
                                                path.parent().and_then(|p| p.to_str()).unwrap_or("");

                                            let item_response = ui.add(
                                                egui::Button::new(
                                                    egui::RichText::new(file_name)
                                                        .font(crate::fonts::chrome_bold_font(crate::theme::typescale::chrome::BODY))
                                                        .color(name_color),
                                                )
                                                .frame(false)
                                                .min_size(egui::vec2(280.0, 0.0)),
                                            );
                                            item_response.clone().on_hover_text(
                                                t!(
                                                    "status.file_tooltip",
                                                    path = path.display().to_string()
                                                )
                                                .to_string(),
                                            );

                                            if !parent_dir.is_empty() {
                                                ui.label(
                                                    egui::RichText::new(parent_dir)
                                                        .small()
                                                        .color(secondary_color),
                                                );
                                            }
                                            ui.add_space(2.0);

                                            if item_response.clicked() {
                                                let shift_held = ui.input(|i| i.modifiers.shift);
                                                action = Some((path.clone(), true, !shift_held));
                                            }
                                        }

                                        // Separator between sections
                                        ui.add_space(8.0);

                                        // Recent Folders section
                                        ui.horizontal(|ui| {
                                            ui.label(phosphor_rich_text(FOLDER, 12.0).font(crate::fonts::chrome_bold_font(crate::theme::typescale::chrome::BODY)));
                                            ui.label(
                                                egui::RichText::new(
                                                    t!("workspace.recent_folders").to_string(),
                                                )
                                                .font(crate::fonts::chrome_bold_font(crate::theme::typescale::chrome::BODY)),
                                            );
                                        });
                                        ui.separator();

                                        for path in &recent_folders {
                                            let folder_name = path
                                                .file_name()
                                                .and_then(|n| n.to_str())
                                                .unwrap_or("Unknown");
                                            let parent_dir =
                                                path.parent().and_then(|p| p.to_str()).unwrap_or("");

                                            let item_response = ui
                                                .horizontal(|ui| {
                                                    ui.label(
                                                        phosphor_rich_text(FOLDER, 12.0)
                                                            .color(folder_icon_color),
                                                    );
                                                    ui.add(
                                                        egui::Button::new(
                                                            egui::RichText::new(folder_name)
                                                                .font(crate::fonts::chrome_bold_font(crate::theme::typescale::chrome::BODY))
                                                                .color(folder_icon_color),
                                                        )
                                                        .frame(false)
                                                        .min_size(egui::vec2(250.0, 0.0)),
                                                    )
                                                })
                                                .inner;
                                            item_response.clone().on_hover_text(
                                                t!(
                                                    "status.folder_tooltip",
                                                    path = path.display().to_string()
                                                )
                                                .to_string(),
                                            );

                                            if !parent_dir.is_empty() {
                                                ui.label(
                                                    egui::RichText::new(parent_dir)
                                                        .small()
                                                        .color(secondary_color),
                                                );
                                            }
                                            ui.add_space(2.0);

                                            if item_response.clicked() {
                                                action = Some((path.clone(), false, true));
                                            }
                                        }
                                    } else if !recent_files.is_empty() {
                                        // Only files
                                        ui.set_min_width(300.0);
                                        ui.horizontal(|ui| {
                                            ui.label(phosphor_rich_text(FILE_TEXT, 12.0).font(crate::fonts::chrome_bold_font(crate::theme::typescale::chrome::BODY)));
                                            ui.label(
                                                egui::RichText::new(
                                                    t!("status.recent_files_heading").to_string(),
                                                )
                                                .font(crate::fonts::chrome_bold_font(crate::theme::typescale::chrome::BODY)),
                                            );
                                        });
                                        ui.separator();

                                        for path in &recent_files {
                                            let file_name = path
                                                .file_name()
                                                .and_then(|n| n.to_str())
                                                .unwrap_or("Unknown");
                                            let parent_dir =
                                                path.parent().and_then(|p| p.to_str()).unwrap_or("");

                                            let item_response = ui.add(
                                                egui::Button::new(
                                                    egui::RichText::new(file_name)
                                                        .font(crate::fonts::chrome_bold_font(crate::theme::typescale::chrome::BODY))
                                                        .color(name_color),
                                                )
                                                .frame(false)
                                                .min_size(egui::vec2(ui.available_width(), 0.0)),
                                            );
                                            item_response.clone().on_hover_text(
                                                t!(
                                                    "status.file_tooltip",
                                                    path = path.display().to_string()
                                                )
                                                .to_string(),
                                            );

                                            if !parent_dir.is_empty() {
                                                ui.label(
                                                    egui::RichText::new(parent_dir)
                                                        .small()
                                                        .color(secondary_color),
                                                );
                                            }
                                            ui.add_space(4.0);

                                            if item_response.clicked() {
                                                let shift_held = ui.input(|i| i.modifiers.shift);
                                                action = Some((path.clone(), true, !shift_held));
                                            }
                                        }
                                    } else {
                                        // Only folders
                                        ui.set_min_width(300.0);
                                        ui.horizontal(|ui| {
                                            ui.label(phosphor_rich_text(FOLDER, 12.0).font(crate::fonts::chrome_bold_font(crate::theme::typescale::chrome::BODY)));
                                            ui.label(
                                                egui::RichText::new(
                                                    t!("status.recent_folders_heading").to_string(),
                                                )
                                                .font(crate::fonts::chrome_bold_font(crate::theme::typescale::chrome::BODY)),
                                            );
                                        });
                                        ui.separator();

                                        for path in &recent_folders {
                                            let folder_name = path
                                                .file_name()
                                                .and_then(|n| n.to_str())
                                                .unwrap_or("Unknown");
                                            let parent_dir =
                                                path.parent().and_then(|p| p.to_str()).unwrap_or("");

                                            let item_response = ui
                                                .horizontal(|ui| {
                                                    ui.label(
                                                        phosphor_rich_text(FOLDER, 12.0)
                                                            .color(folder_icon_color),
                                                    );
                                                    ui.add(
                                                        egui::Button::new(
                                                            egui::RichText::new(folder_name)
                                                                .font(crate::fonts::chrome_bold_font(crate::theme::typescale::chrome::BODY))
                                                                .color(folder_icon_color),
                                                        )
                                                        .frame(false)
                                                        .min_size(egui::vec2(250.0, 0.0)),
                                                    )
                                                })
                                                .inner;
                                            item_response.clone().on_hover_text(
                                                t!(
                                                    "status.folder_tooltip",
                                                    path = path.display().to_string()
                                                )
                                                .to_string(),
                                            );

                                            if !parent_dir.is_empty() {
                                                ui.label(
                                                    egui::RichText::new(parent_dir)
                                                        .small()
                                                        .color(secondary_color),
                                                );
                                            }
                                            ui.add_space(4.0);

                                            if item_response.clicked() {
                                                action = Some((path.clone(), false, true));
                                            }
                                        }
                                    }

                                    action
                                })
                                .inner
                        });

                        // Handle action after UI is done
                        if let Some(popup_inner) = popup_response {
                            if let Some((path, is_file, focus)) = popup_inner.inner {
                                if is_file {
                                    // Only close popup on normal click (focus=true)
                                    // Keep open on shift+click to allow opening multiple files
                                    if focus {
                                        self.state.ui.show_recent_files_popup = false;
                                    }
                                    let time = self.get_app_time();
                                    match self.open_file_smart(path.clone(), focus, Some(time)) {
                                        Ok(_) => {
                                            self.pending_cjk_check = true;
                                            if focus {
                                                debug!(
                                                    "Opened recent file with focus: {}",
                                                    path.display()
                                                );
                                            } else {
                                                let time = self.get_app_time();
                                                self.state.show_toast(
                                                    t!(
                                                        "notification.opened_background",
                                                        name = path
                                                            .file_name()
                                                            .and_then(|n| n.to_str())
                                                            .unwrap_or("file")
                                                    )
                                                    .to_string(),
                                                    time,
                                                    2.0,
                                                );
                                            }
                                        }
                                        Err(e) => {
                                            warn!("Failed to open recent file: {}", e);
                                            self.state.show_error(
                                                t!("error.open_file_failed", error = e.to_string())
                                                    .to_string(),
                                            );
                                        }
                                    }
                                } else {
                                    // Open folder as workspace
                                    self.state.ui.show_recent_files_popup = false;
                                    match self.state.open_workspace(path.clone()) {
                                        Ok(_) => {
                                            let time = self.get_app_time();
                                            let folder_name = path
                                                .file_name()
                                                .and_then(|n| n.to_str())
                                                .unwrap_or("folder");
                                            self.state.show_toast(
                                                t!("notification.opened_workspace", name = folder_name)
                                                    .to_string(),
                                                time,
                                                2.5,
                                            );
                                            debug!("Opened recent workspace: {}", path.display());
                                        }
                                        Err(e) => {
                                            warn!("Failed to open recent workspace: {}", e);
                                            self.state.show_error(
                                                t!(
                                                    "error.open_workspace_failed",
                                                    error = e.to_string()
                                                )
                                                .to_string(),
                                            );
                                        }
                                    }
                                }
                            }
                        }
                    }

                    // LSP status (compact; hover for per-server detail),
                    // only while a language server is running.
                    if let Some((lsp_summary, lsp_detail)) = self.lsp_status_bar_text() {
                        ui.separator();
                        ui.label(
                            egui::RichText::new(lsp_summary)
                                .small()
                                .color(status_accent),
                        )
                        .on_hover_text(lsp_detail);
                    }

                    // Diagnostic counts (errors/warnings across all files)
                    let (err_count, warn_count) = self.state.diagnostics.counts();
                    if err_count > 0 || warn_count > 0 {
                        let err_color = if is_dark {
                            egui::Color32::from_rgb(255, 100, 100)
                        } else {
                            egui::Color32::from_rgb(200, 40, 40)
                        };
                        let warn_color = if is_dark {
                            egui::Color32::from_rgb(255, 200, 80)
                        } else {
                            egui::Color32::from_rgb(180, 130, 0)
                        };
                        let mut parts = Vec::new();
                        if err_count > 0 {
                            parts.push(format!("{} err", err_count));
                        }
                        if warn_count > 0 {
                            parts.push(format!("{} warn", warn_count));
                        }
                        let primary_color = if err_count > 0 { err_color } else { warn_color };
                        ui.label(
                            egui::RichText::new(parts.join(" "))
                                .small()
                                .color(primary_color),
                        );
                    }

                    if !path_display.is_empty() {
                        ui.separator();
                    }

                    // Center: Toast message (temporary notifications) - shown inline, not expanding
                    if let Some(toast) = &self.state.ui.toast_message {
                        ui.horizontal(|ui| {
                            ui.label(phosphor_rich_text(CHECK, 12.0).italics().color(if is_dark {
                                egui::Color32::from_rgb(120, 200, 120)
                            } else {
                                egui::Color32::from_rgb(40, 140, 40)
                            }));
                            ui.label(egui::RichText::new(toast).italics().color(if is_dark {
                                egui::Color32::from_rgb(120, 200, 120)
                            } else {
                                egui::Color32::from_rgb(40, 140, 40)
                            }));
                        });
                        ui.separator();
                    }
                    },
                );

                // Pre-compute cached text stats via &mut borrow before entering immutable tab borrow
                let cached_stats = self.state.active_tab_mut().map(|tab| tab.text_stats());

                let right_response = ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let help_response = ui
                        .add(egui::Button::new(phosphor_rich_text(QUESTION, 14.0)).frame(false))
                        .on_hover_text(t!("tooltip.about_help", key = self.state.settings.keyboard_shortcuts.get(crate::config::ShortcutCommand::OpenAbout).display_string()).to_string());
                    if help_response.clicked() {
                        self.state.toggle_about();
                    }

                    // Git branch display (if in a git repository)
                    if let Some(branch) = self.state.git_service.current_branch() {
                        ui.separator();

                        ui.label(
                            egui::RichText::new(format!("⎇ {}", branch))
                                .color(status_accent)
                                .size(12.0),
                        )
                        .on_hover_text(t!("tooltip.git_branch").to_string());
                    }

                    // Vim mode indicator (shown before tab-specific items)
                    if let Some(vim_label) = self.state.ui.vim_mode_indicator {
                        ui.separator();
                        let vim_color = if is_dark {
                            match vim_label {
                                "INSERT" => egui::Color32::from_rgb(130, 200, 130),
                                "VISUAL" | "V-LINE" => egui::Color32::from_rgb(200, 160, 100),
                                _ => egui::Color32::from_rgb(130, 180, 240),
                            }
                        } else {
                            match vim_label {
                                "INSERT" => egui::Color32::from_rgb(40, 120, 40),
                                "VISUAL" | "V-LINE" => egui::Color32::from_rgb(150, 100, 30),
                                _ => egui::Color32::from_rgb(50, 100, 170),
                            }
                        };
                        ui.label(
                            egui::RichText::new(format!("[{}]", vim_label))
                                .color(vim_color)
                                .font(crate::fonts::chrome_bold_font(12.0)),
                        )
                        .on_hover_text(t!("status.vim_mode").to_string());
                    }

                    // Document details only for documents: Settings and
                    // Welcome have no caret, counts or encoding.
                    if let Some(tab) = self.state.active_tab().filter(|t| !t.is_special()) {
                        ui.separator();

                        // Cursor position. Rendered has no caret, so a
                        // fixed "Ln 1, Col 1" there would be misleading.
                        if tab.view_mode != ViewMode::Rendered {
                            let (line, col) = tab.cursor_position;
                            ui.label(
                                t!("status.line_col", line = line + 1, col = col + 1).to_string(),
                            );
                        }

                        // Delimiter picker for CSV/TSV files in rendered or split mode
                        if tab.view_mode == ViewMode::Rendered || tab.view_mode == ViewMode::Split {
                            if let Some(tabular_type) =
                                tab.path.as_ref().and_then(|p| get_tabular_file_type(p))
                            {
                                ui.separator();

                                let tab_id = tab.id;

                                // Capture all state values upfront to avoid borrow conflicts with popups
                                let (
                                    current_delimiter,
                                    is_overridden,
                                    has_headers,
                                    header_overridden,
                                ) = {
                                    let csv_state =
                                        self.csv_viewer_states.entry(tab_id).or_default();
                                    (
                                        csv_state
                                            .effective_delimiter()
                                            .unwrap_or(tabular_type.delimiter()),
                                        csv_state.has_delimiter_override(),
                                        csv_state.has_headers(),
                                        csv_state.has_header_override(),
                                    )
                                };

                                // Delimiter indicator with dropdown
                                let delimiter_label = format!(
                                    "Delim: {}{}",
                                    delimiter_symbol(current_delimiter),
                                    if is_overridden { " *" } else { "" }
                                );

                                let popup_id = ui.make_persistent_id("delimiter_picker_popup");
                                let button_response = ui.add(
                                    egui::Button::new(&delimiter_label)
                                        .frame(false)
                                        .sense(egui::Sense::click()),
                                );

                                button_response.clone().on_hover_text(format!(
                                    "Delimiter: {}\n{}Click to change",
                                    delimiter_display_name(current_delimiter),
                                    if is_overridden {
                                        "Manually set. "
                                    } else {
                                        "Auto-detected. "
                                    }
                                ));

                                // Delimiter picker popup (egui 0.34 Popup API)
                                egui::Popup::from_toggle_button_response(&button_response)
                                    .id(popup_id)
                                    .close_behavior(egui::PopupCloseBehavior::CloseOnClick)
                                    .show(|ui| {
                                        ui.set_min_width(120.0);
                                        ui.label(
                                            egui::RichText::new(
                                                t!("csv.select_delimiter").to_string(),
                                            )
                                            .font(crate::fonts::chrome_bold_font(crate::theme::typescale::chrome::BODY)),
                                        );
                                        ui.separator();

                                        // Auto-detect option
                                        let auto_selected = !is_overridden;
                                        if ui
                                            .selectable_label(
                                                auto_selected,
                                                t!("csv.delimiter_auto").to_string(),
                                            )
                                            .clicked()
                                        {
                                            if let Some(state) =
                                                self.csv_viewer_states.get_mut(&tab_id)
                                            {
                                                state.clear_delimiter_override();
                                            }
                                        }

                                        ui.separator();

                                        // Manual delimiter options
                                        for &delim in DELIMITERS {
                                            let selected =
                                                is_overridden && current_delimiter == delim;
                                            let label = format!(
                                                "{} {}",
                                                delimiter_symbol(delim),
                                                delimiter_display_name(delim)
                                            );
                                            if ui.selectable_label(selected, label).clicked() {
                                                if let Some(state) =
                                                    self.csv_viewer_states.get_mut(&tab_id)
                                                {
                                                    state.set_delimiter(delim);
                                                }
                                            }
                                        }
                                    });

                                ui.separator();

                                // Header row toggle
                                let header_label = format!(
                                    "Headers: {}{}",
                                    if has_headers { "Yes" } else { "No" },
                                    if header_overridden { " *" } else { "" }
                                );

                                let header_popup_id = ui.make_persistent_id("header_picker_popup");
                                let header_button_response = ui.add(
                                    egui::Button::new(&header_label)
                                        .frame(false)
                                        .sense(egui::Sense::click()),
                                );

                                header_button_response.clone().on_hover_text(format!(
                                    "First row as headers: {}\n{}Click to change",
                                    if has_headers { "Yes" } else { "No" },
                                    if header_overridden {
                                        "Manually set. "
                                    } else {
                                        "Auto-detected. "
                                    }
                                ));

                                // Header picker popup (egui 0.34 Popup API)
                                egui::Popup::from_toggle_button_response(&header_button_response)
                                    .id(header_popup_id)
                                    .close_behavior(egui::PopupCloseBehavior::CloseOnClick)
                                    .show(|ui| {
                                        ui.set_min_width(120.0);
                                        ui.label(
                                            egui::RichText::new(t!("csv.header_row").to_string())
                                                .font(crate::fonts::chrome_bold_font(crate::theme::typescale::chrome::BODY)),
                                        );
                                        ui.separator();

                                        // Auto-detect option
                                        let auto_selected = !header_overridden;
                                        if ui
                                            .selectable_label(
                                                auto_selected,
                                                t!("csv.delimiter_auto").to_string(),
                                            )
                                            .clicked()
                                        {
                                            if let Some(state) =
                                                self.csv_viewer_states.get_mut(&tab_id)
                                            {
                                                state.clear_header_override();
                                            }
                                        }

                                        ui.separator();

                                        // Manual options
                                        if ui
                                            .selectable_label(
                                                header_overridden && has_headers,
                                                t!("csv.has_headers_yes").to_string(),
                                            )
                                            .clicked()
                                        {
                                            if let Some(state) =
                                                self.csv_viewer_states.get_mut(&tab_id)
                                            {
                                                state.set_header_override(true);
                                            }
                                        }

                                        if ui
                                            .selectable_label(
                                                header_overridden && !has_headers,
                                                t!("csv.has_headers_no").to_string(),
                                            )
                                            .clicked()
                                        {
                                            if let Some(state) =
                                                self.csv_viewer_states.get_mut(&tab_id)
                                            {
                                                state.set_header_override(false);
                                            }
                                        }
                                    });

                                ui.separator();

                                // Rainbow columns toggle
                                // (capture values and defer mutation to avoid borrow conflict)
                                let rainbow_enabled = self.state.settings.csv_rainbow_columns;
                                let rainbow_label =
                                    format!("Colors: {}", if rainbow_enabled { "🌈" } else { "○" });

                                let rainbow_button_response = ui.add(
                                    egui::Button::new(&rainbow_label)
                                        .frame(false)
                                        .sense(egui::Sense::click()),
                                );

                                rainbow_button_response.clone().on_hover_text(format!(
                                    "Rainbow column coloring: {}\nClick to toggle",
                                    if rainbow_enabled { "On" } else { "Off" }
                                ));

                                if rainbow_button_response.clicked() {
                                    toggle_rainbow_columns = true;
                                }
                            }
                        }

                        // Encoding display and picker. UTF-8 is the norm and
                        // says nothing, so it only shows for other encodings.
                        let is_utf8 = tab.current_encoding.eq_ignore_ascii_case("utf-8")
                            || tab.current_encoding.eq_ignore_ascii_case("utf8");
                        if !is_utf8 {
                            ui.separator();
                            let encoding_display = tab.encoding_display_name();
                            let encoding_popup_id = ui.make_persistent_id("encoding_picker_popup");
                            let encoding_button_response = ui.add(
                                egui::Button::new(&encoding_display)
                                    .frame(false)
                                    .sense(egui::Sense::click()),
                            );

                            encoding_button_response.clone().on_hover_text(format!(
                                "File encoding: {}\n{}Click to change",
                                encoding_display,
                                if tab.detected_encoding.is_some() {
                                    "Detected. "
                                } else {
                                    "Default. "
                                }
                            ));

                            // Encoding picker popup (egui 0.34 Popup API)
                            egui::Popup::from_toggle_button_response(&encoding_button_response)
                                .id(encoding_popup_id)
                                .close_behavior(egui::PopupCloseBehavior::CloseOnClick)
                                .show(|ui| {
                                    ui.set_min_width(150.0);
                                    ui.label(
                                        egui::RichText::new(t!("status.encoding_heading").to_string())
                                            .font(crate::fonts::chrome_bold_font(crate::theme::typescale::chrome::BODY)),
                                    );
                                    ui.separator();

                                    // Show common encodings
                                    for &enc in crate::state::Tab::COMMON_ENCODINGS {
                                        let selected = tab.current_encoding.eq_ignore_ascii_case(enc);
                                        let label = enc.to_uppercase();
                                        if ui.selectable_label(selected, label).clicked() {
                                            pending_encoding_change = Some(enc);
                                        }
                                    }
                                });
                        }

                        ui.separator();

                        // One count at a time; a click cycles through them.
                        if let Some(stats) = cached_stats {
                            let mode_id = egui::Id::new("status_count_mode");
                            let mode: u8 = ui.data_mut(|d| d.get_persisted(mode_id)).unwrap_or(0);
                            let text = match mode {
                                1 => t!("status.count_chars", count = stats.characters),
                                2 => t!("status.count_lines", count = stats.lines),
                                3 => t!("status.reading_time", minutes = stats.reading_minutes()),
                                _ if stats.words == 1 => t!("status.count_word"),
                                _ => t!("status.count_words", count = stats.words),
                            };
                            let response = ui
                                .add(egui::Button::new(text.to_string()).frame(false))
                                .on_hover_text(t!("status.count_cycle_tooltip").to_string());
                            if response.clicked() {
                                ui.data_mut(|d| d.insert_persisted(mode_id, (mode + 1) % 4));
                            }
                        }
                    }
                }).response;
                ui.data_mut(|d| d.insert_temp(right_width_id, right_response.rect.width()));
            });
        });

        // Apply deferred encoding change (outside tab borrow scope)
        if let Some(new_encoding) = pending_encoding_change {
            if let Some(tab) = self.state.active_tab_mut() {
                if let Err(e) = tab.set_encoding(new_encoding) {
                    warn!("Failed to change encoding: {}", e);
                    let time = self.get_app_time();
                    self.state.show_toast(
                        t!("error.encoding_failed", error = e.to_string()).to_string(),
                        time,
                        3.0,
                    );
                } else {
                    let time = self.get_app_time();
                    self.state.show_toast(
                        t!(
                            "notification.encoding_changed",
                            encoding = new_encoding.to_uppercase()
                        )
                        .to_string(),
                        time,
                        2.0,
                    );
                }
            }
        }

        (toggle_rainbow_columns, pending_encoding_change)
    }
}

/// Shows a path with the home folder abbreviated to `~`, as Finder and the
/// shell do, so the status bar spends its width on the part that differs.
fn home_relative(path: &std::path::Path) -> String {
    match dirs::home_dir().and_then(|home| path.strip_prefix(home).ok().map(|rest| rest.to_path_buf())) {
        Some(rest) => format!("~/{}", rest.display()),
        None => path.display().to_string(),
    }
}
