#![cfg_attr(all(target_os = "windows", not(debug_assertions)), windows_subsystem = "windows")]

use eframe::egui;
use rustnote::{document::Document, search::{matches, replace_with_options, SearchOptions}};

#[derive(PartialEq, Clone, Copy)]
enum Theme { Dark, Light }

struct RustNote {
    tabs: Vec<Document>,
    active: usize,
    theme: Theme,
    search_open: bool,
    query: String,
    replacement: String,
    info: String,
    line_numbers: bool,
    font_size: f32,
    pending_close: Option<usize>,
    exit_confirmed: bool,
    search_options: SearchOptions,
    match_index: Option<usize>,
    select_match: bool,
    word_wrap: bool,
    cursor: usize,
    editor_buffer: String,
    buffer_key: Option<(usize, u64)>,
    search_key: Option<(usize, u64, String, SearchOptions, bool)>,
    search_ranges: Vec<std::ops::Range<usize>>,
    layout_cache: Option<(String, String, SearchOptions, Vec<std::ops::Range<usize>>)>,
    applied_theme: Option<Theme>,
    virtual_first: usize,
    virtual_tab: Option<usize>,
    virtual_preview: bool,
    global_selection: rustnote::viewport::GlobalSelection,
    large_search: Vec<std::ops::Range<usize>>,
}

impl Default for RustNote {
    fn default() -> Self {
        Self {
            tabs: vec![Document::blank()], active: 0, theme: Theme::Dark,
            search_open: false, query: String::new(), replacement: String::new(),
            info: "Ready".into(), line_numbers: true, font_size: 14.0, pending_close: None, exit_confirmed: false, search_options: SearchOptions::default(), match_index: None, select_match: false, word_wrap: false, cursor: 0, editor_buffer: String::new(), buffer_key: None, search_key: None, search_ranges: Vec::new(), layout_cache: None, applied_theme: None, virtual_first: 0, virtual_tab: None, virtual_preview: true, global_selection: Default::default(), large_search: Vec::new(),
        }
    }
}

impl RustNote {
    fn virtual_editor(&mut self, ui: &mut egui::Ui) {
        if self.virtual_tab != Some(self.active) {
            self.virtual_first = 0;
            self.global_selection = Default::default();
            self.virtual_preview = true;
            self.virtual_tab = Some(self.active);
        }
        let total = self.active_doc().line_count();
        if self.select_match {
            self.select_match = false;
            if let Some(range) = self.match_index.and_then(|i| self.large_search.get(i)).cloned() {
                self.virtual_first = self.active_doc().text.char_to_line(range.start);
                self.cursor = range.start;
                self.global_selection.anchor = range.start;
                self.global_selection.cursor = range.end;
                self.virtual_preview = false;
            }
        }
        let font = egui::FontId::monospace(self.font_size);
        let row_height = ui.fonts_mut(|fonts| fonts.row_height(&font));
        let mut edit = None;
        let mut cursor = None;
        let mut split = None;
        let mut join = None;
        let mut paste = None;
        let mut extend = None;
        let active_line = self.active_doc().text.char_to_line(self.cursor.min(self.active_doc().text.len_chars()));
        let mut scroll = egui::ScrollArea::both().id_salt(("virtual_edit", self.active)).auto_shrink([false, false]);
        if !self.virtual_preview {
            scroll = scroll.vertical_scroll_offset(self.virtual_first as f32 * (row_height + ui.spacing().item_spacing.y));
            self.virtual_preview = true;
        }
        scroll.show_rows(ui, row_height, total, |ui, rows| {
            for line in rows {
                let rope = &self.active_doc().text;
                let start = rope.line_to_char(line);
                let slice = rope.line(line);
                let end = start + slice.len_chars();
                let mut value = slice.slice(..slice.len_chars().min(4096)).to_string();
                let suffix = if value.ends_with("\r\n") { "\r\n" } else if value.ends_with('\n') { "\n" } else { "" };
                value.truncate(value.len() - suffix.len());
                let truncated = slice.len_chars() > 4096;
                ui.horizontal(|ui| {
                    if self.line_numbers {
                        let selected = self.global_selection.range(rope);
                        if ui.selectable_label(selected.start < end && selected.end > start, format!("{:>8}", line + 1)).clicked() {
                            extend = Some((start, end, ui.input(|i| i.modifiers.shift)));
                        }
                    }
                    let id = ui.make_persistent_id(("virtual_line", self.active, line));
                    if !truncated && ui.memory(|m| m.has_focus(id)) {
                        let pos = self.cursor.saturating_sub(start);
                        let incoming = ui.input_mut(|i| {
                            let index = i.events.iter().position(|event| matches!(event, egui::Event::Paste(text) if text.contains(['\n', '\r'])));
                            index.and_then(|index| match i.events.remove(index) { egui::Event::Paste(text) => Some(text), _ => None })
                        });
                        if let Some(text) = incoming { paste = Some((self.global_selection.range(rope), text)); }
                        if self.global_selection.anchor == self.global_selection.cursor {
                            if pos == 0 && line > 0 && ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Backspace)) {
                                let previous = rope.line(line - 1);
                                let n = previous.len_chars();
                                let width = if n >= 2 && previous.char(n - 2) == '\r' && previous.char(n - 1) == '\n' { 2 } else { 1 };
                                join = Some(start.saturating_sub(width)..start);
                            } else if pos == value.chars().count() && !suffix.is_empty() && ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Delete)) {
                                join = Some(start + pos..end);
                            }
                        }
                    }
                    let output = egui::TextEdit::singleline(&mut value).id(id).font(font.clone())
                        .frame(egui::Frame::NONE).desired_width(ui.available_width().max(200.0))
                        .interactive(!truncated).show(ui);
                    if output.response.changed() {
                        edit = Some((start..end, format!("{value}{suffix}")));
                    }
                    if !truncated && (output.response.has_focus() || output.response.lost_focus()) && ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Enter)) {
                        if let Some(range) = output.cursor_range {
                            let pos: usize = range.primary.index.into();
                            split = Some(start + pos.min(value.chars().count()));
                        }
                    }
                    if output.response.has_focus() || (line == active_line && output.response.clicked()) {
                        if let Some(range) = output.cursor_range {
                            let primary: usize = range.primary.index.into();
                            let secondary: usize = range.secondary.index.into();
                            cursor = Some((start + primary, start + secondary));
                        }
                    }
                    if truncated { ui.label("Long line — use full editor"); }
                });
            }
        });
        if let Some((range, value)) = edit { self.active_doc_mut().replace_range(range, &value); }
        if let Some(range) = join {
            let pos = range.start;
            if self.active_doc_mut().replace_range(range, "") { cursor = Some((pos, pos)); }
        }
        if let Some(pos) = split {
            if self.active_doc_mut().replace_range(pos..pos, "\n") {
                cursor = Some((pos + 1, pos + 1));
            }
        }
        if let Some((range, text)) = paste {
            let pos = range.start + text.chars().count();
            if self.active_doc_mut().replace_range(range, &text) { cursor = Some((pos, pos)); }
        }
        if let Some((start, end, shift)) = extend {
            cursor = Some((end, if shift { self.global_selection.anchor } else { start }));
        }
        if let Some((primary, secondary)) = cursor {
            let len = self.active_doc().text.len_chars();
            self.cursor = primary.min(len);
            self.global_selection.cursor = self.cursor;
            self.global_selection.anchor = secondary.min(len);
        }
    }

    fn refresh_search(&mut self) {
        let key = (self.active, self.active_doc().revision, self.query.clone(), self.search_options, self.word_wrap);
        if self.search_key.as_ref() != Some(&key) {
            self.large_search.clear();
            if self.active_doc().text.len_bytes() >= 4 * 1024 * 1024 && !self.word_wrap {
                self.large_search = rustnote::search::rope_line_matches(&self.active_doc().text, &self.query, self.search_options);
                self.search_ranges.clear();
                self.search_key = Some(key);
                self.match_index = None;
                return;
            }
            self.search_ranges = if self.query.is_empty() { Vec::new() } else {
                matches(&self.active_doc().content(), &self.query, self.search_options)
            };
            self.search_key = Some(key);
            self.match_index = None;
        }
    }

    fn preferences_path() -> Option<std::path::PathBuf> {
        let base = std::env::var_os("APPDATA").or_else(|| std::env::var_os("XDG_CONFIG_HOME"))
            .map(std::path::PathBuf::from)
            .or_else(|| std::env::var_os("HOME").map(|h| std::path::PathBuf::from(h).join(".config")))?;
        Some(base.join("RustNote").join("preferences.txt"))
    }

    fn load_preferences(&mut self) {
        let Some(path) = Self::preferences_path() else { return; };
        let Ok(data) = std::fs::read_to_string(path) else { return; };
        for line in data.lines() {
            if let Some((key, value)) = line.split_once('=') {
                match key {
                    "theme" => self.theme = if value == "light" { Theme::Light } else { Theme::Dark },
                    "line_numbers" => self.line_numbers = value == "true",
                    "font_size" => if let Some(n) = value.parse::<f32>().ok().filter(|n| n.is_finite()) { self.font_size = n.clamp(10.0, 32.0); },
                    "match_case" => self.search_options.match_case = value == "true",
                    "whole_word" => self.search_options.whole_word = value == "true",
                    "word_wrap" => self.word_wrap = value == "true",
                    _ => {}
                }
            }
        }
    }

    fn persist_preferences(&self) -> std::io::Result<()> {
        let Some(path) = Self::preferences_path() else { return Ok(()); };
        if let Some(parent) = path.parent() { std::fs::create_dir_all(parent)?; }
        std::fs::write(path, format!("theme={}\nline_numbers={}\nfont_size={}\nmatch_case={}\nwhole_word={}\nword_wrap={}\n",
            if self.theme == Theme::Light { "light" } else { "dark" },
            self.line_numbers, self.font_size, self.search_options.match_case, self.search_options.whole_word, self.word_wrap))
    }

    fn new_tab(&mut self) {
        self.tabs.push(Document::blank());
        self.active = self.tabs.len() - 1;
    }

    fn active_doc(&self) -> &Document { &self.tabs[self.active] }
    fn active_doc_mut(&mut self) -> &mut Document { &mut self.tabs[self.active] }

    fn open_file(&mut self) {
        let Some(path) = rfd::FileDialog::new().pick_file() else { return; };
        match Document::open(&path) {
            Ok(doc) => { self.tabs.push(doc); self.active = self.tabs.len() - 1; self.info = format!("Opened {}", path.display()); }
            Err(error) => self.info = format!("Open failed: {error}"),
        }
    }

    fn save_file(&mut self, save_as: bool) {
        let path = if save_as || self.active_doc().path.is_none() {
            rfd::FileDialog::new()
                .add_filter("Text documents", &["txt"])
                .add_filter("All files", &["*"])
                .set_file_name(self.active_doc().path.as_ref().and_then(|p| p.file_name()).and_then(|n| n.to_str()).unwrap_or("Untitled.txt"))
                .save_file()
                .map(|mut path| { if path.extension().is_none() { path.set_extension("txt"); } path })
        } else {
            self.active_doc().path.clone()
        };
        let Some(path) = path else { return; };
        match self.active_doc_mut().save_as(path) {
            Ok(()) => self.info = "Saved".into(),
            Err(error) => self.info = format!("Save failed: {error}"),
        }
    }

    fn close_tab(&mut self, index: usize) {
        if self.tabs[index].dirty {
            self.pending_close = Some(index);
            return;
        }
        self.remove_tab(index);
    }

    fn remove_tab(&mut self, index: usize) {
        self.buffer_key = None;
        self.search_key = None;
        self.virtual_tab = None;
        self.tabs.remove(index);
        if index < self.active { self.active -= 1; }
        if self.tabs.is_empty() { self.tabs.push(Document::blank()); }
        self.active = self.active.min(self.tabs.len() - 1);
    }

    fn shortcuts(&mut self, ctx: &egui::Context) {
        let command = egui::Modifiers::COMMAND;
        if ctx.input_mut(|input| input.consume_key(command, egui::Key::N)) { self.new_tab(); }
        if ctx.input_mut(|input| input.consume_key(command, egui::Key::O)) { self.open_file(); }
        if ctx.input_mut(|input| input.consume_key(command, egui::Key::S)) { self.save_file(false); }
        if ctx.input_mut(|input| input.consume_key(command | egui::Modifiers::SHIFT, egui::Key::S)) { self.save_file(true); }
        if ctx.input_mut(|input| input.consume_key(command, egui::Key::F)) { self.search_open = true; }
        if ctx.input_mut(|input| input.consume_key(command, egui::Key::H)) { self.search_open = true; }
        if ctx.input_mut(|input| input.consume_key(command, egui::Key::Z)) { self.active_doc_mut().undo(); }
        if ctx.input_mut(|input| input.consume_key(command | egui::Modifiers::SHIFT, egui::Key::Z)) { self.active_doc_mut().redo(); }
        if ctx.input_mut(|input| input.consume_key(command, egui::Key::Y)) { self.active_doc_mut().redo(); }
    }
}

impl eframe::App for RustNote {
    fn ui(&mut self, root: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = root.ctx().clone();
        let previous_preferences = (self.theme, self.line_numbers, self.font_size, self.search_options, self.word_wrap);
        self.shortcuts(&ctx);
        if ctx.input(|i| i.viewport().close_requested()) && !self.exit_confirmed && self.tabs.iter().any(|d| d.dirty) {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            let result = rfd::MessageDialog::new()
                .set_title("Unsaved documents")
                .set_description("Discard all unsaved changes and exit RustNote?")
                .set_buttons(rfd::MessageButtons::YesNo)
                .show();
            if result == rfd::MessageDialogResult::Yes {
                self.exit_confirmed = true;
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
        }
        if let Some(index) = self.pending_close.take() {
            let result = rfd::MessageDialog::new()
                .set_title("Unsaved changes")
                .set_description(format!("Save changes to {} before closing?", self.tabs[index].title()))
                .set_buttons(rfd::MessageButtons::YesNoCancel)
                .show();
            match result {
                rfd::MessageDialogResult::Yes => {
                    self.active = index;
                    self.save_file(false);
                    if !self.tabs[index].dirty { self.remove_tab(index); }
                }
                rfd::MessageDialogResult::No => self.remove_tab(index),
                _ => {}
            }
        }
        if self.applied_theme != Some(self.theme) {
        match self.theme {
            Theme::Dark => {
                let mut visuals = egui::Visuals::dark();
                visuals.override_text_color = Some(egui::Color32::from_rgb(212, 212, 212));
                visuals.panel_fill = egui::Color32::from_rgb(30, 30, 30);
                ctx.set_visuals(visuals);
            },
            Theme::Light => ctx.set_visuals(egui::Visuals::light()),
        }
            self.applied_theme = Some(self.theme);
        }

        egui::Panel::top("menu").show(root, |ui| {
            egui::MenuBar::new().ui(ui, |ui| {
                ui.menu_button("File", |ui| {
                    if ui.button("New  Ctrl+N").clicked() { self.new_tab(); ui.close(); }
                    if ui.button("Open…  Ctrl+O").clicked() { self.open_file(); ui.close(); }
                    if ui.button("Save  Ctrl+S").clicked() { self.save_file(false); ui.close(); }
                    if ui.button("Save As…").clicked() { self.save_file(true); ui.close(); }
                    if ui.button("Close tab").clicked() { self.close_tab(self.active); ui.close(); }
                });
                ui.menu_button("Edit", |ui| {
                    if ui.button("Undo").clicked() { self.active_doc_mut().undo(); ui.close(); }
                    if ui.button("Redo").clicked() { self.active_doc_mut().redo(); ui.close(); }
                    if ui.button("Find / Replace  Ctrl+F").clicked() { self.search_open = true; ui.close(); }
                });
                ui.menu_button("View", |ui| {
                    ui.checkbox(&mut self.line_numbers, "Line numbers");
                    ui.checkbox(&mut self.word_wrap, "Word wrap");
                    ui.add(egui::Slider::new(&mut self.font_size, 10.0..=32.0).text("Font size"));
                    if ui.selectable_label(self.theme == Theme::Dark, "Dark theme").clicked() { self.theme = Theme::Dark; ui.close(); }
                    if ui.selectable_label(self.theme == Theme::Light, "Light theme").clicked() { self.theme = Theme::Light; ui.close(); }
                });
                ui.menu_button("Help", |ui| { ui.label("RustNote 0.1.0 • MIT License"); });
            });
        });

        egui::Panel::top("toolbar").show(root, |ui| {
            ui.horizontal(|ui| {
                if ui.button("New").clicked() { self.new_tab(); }
                if ui.button("Open…").clicked() { self.open_file(); }
                if ui.button("Save").clicked() { self.save_file(false); }
                ui.separator();
                if ui.button("Undo").clicked() { self.active_doc_mut().undo(); }
                if ui.button("Redo").clicked() { self.active_doc_mut().redo(); }
                ui.separator();
                if ui.button("Find").clicked() { self.search_open = !self.search_open; }
            });
        });

        egui::Panel::top("tabs").show(root, |ui| {
            ui.horizontal_wrapped(|ui| {
                let mut close = None;
                for (index, tab) in self.tabs.iter().enumerate() {
                    let title = format!("{}{}", tab.title(), if tab.dirty { " *" } else { "" });
                    ui.group(|ui| {
                        if ui.selectable_label(index == self.active, title).clicked() { self.active = index; }
                        if ui.small_button("x").on_hover_text("Close tab").clicked() { close = Some(index); }
                    });
                }
                if ui.button("+").clicked() { self.new_tab(); }
                if let Some(index) = close { self.close_tab(index); }
            });
        });

        egui::Panel::bottom("status").show(root, |ui| {
            ui.horizontal(|ui| {
                ui.label(&self.info);
                let rope = &self.active_doc().text;
                let pos = self.cursor.min(rope.len_chars());
                let line = rope.char_to_line(pos);
                ui.label(format!("Ln {}, Col {}", line + 1, pos - rope.line_to_char(line) + 1));
                ui.separator();
                ui.label(format!("{} lines  •  {} chars  •  UTF-8",
                    self.active_doc().line_count(), self.active_doc().char_count()));
            });
        });

        if self.search_open {
            egui::Panel::top("search").show(root, |ui| {
                ui.horizontal(|ui| {
                    ui.label("Find:");
                    if ui.text_edit_singleline(&mut self.query).changed() { self.match_index = None; }
                    ui.label("Replace:");
                    ui.text_edit_singleline(&mut self.replacement);
                    if ui.button("Replace all").clicked() {
                        let (updated, count) = replace_with_options(&self.active_doc().content(), &self.query, &self.replacement, self.search_options);
                        self.active_doc_mut().replace_content(&updated);
                        self.match_index = None;
                        self.info = format!("Replaced {count} occurrence(s)");
                    }
                    if ui.button("Close").clicked() { self.search_open = false; }
                });
                ui.horizontal(|ui| {
                    let changed = ui.checkbox(&mut self.search_options.match_case, "Match case").changed()
                        | ui.checkbox(&mut self.search_options.whole_word, "Whole word").changed();
                    if changed { self.match_index = None; }
                    self.refresh_search();
                    let count = if self.active_doc().text.len_bytes() >= 4 * 1024 * 1024 && !self.word_wrap { self.large_search.len() } else { self.search_ranges.len() };
                    self.match_index = self.match_index.filter(|&i| i < count);
                    if count > 0 {
                        if ui.button("Previous").clicked() {
                            self.match_index = Some(self.match_index.map_or(count - 1, |i| (i + count - 1) % count));
                            self.select_match = true;
                        }
                        if ui.button("Next").clicked() {
                            self.match_index = Some(self.match_index.map_or(0, |i| (i + 1) % count));
                            self.select_match = true;
                        }
                    }
                    ui.label(format!("{} / {} matches", self.match_index.map_or(0, |i| i + 1), count));
                });
            });
        }

        egui::CentralPanel::default().show(root, |ui| {
            if self.active_doc().text.len_bytes() >= 4 * 1024 * 1024 && !self.word_wrap {
                self.editor_buffer = String::new();
                self.buffer_key = None;
                self.layout_cache = None;
                self.virtual_editor(ui);
                return;
            }
            let key = (self.active, self.active_doc().revision);
            if self.buffer_key != Some(key) {
                self.editor_buffer = self.active_doc().content();
                self.buffer_key = Some(key);
            }
            let mut edited = std::mem::take(&mut self.editor_buffer);
            let query = if self.search_open { self.query.clone() } else { String::new() };
            let options = self.search_options;
            let font = egui::FontId::monospace(self.font_size);
            let wrap = self.word_wrap;
            let mut local_cache = if query.is_empty() { self.layout_cache = None; None } else { self.layout_cache.take() };
            let layout_cache = &mut local_cache;
            let mut layouter = |ui: &egui::Ui, text: &dyn egui::TextBuffer, width: f32| {
                let mut job = egui::text::LayoutJob::default();
                job.wrap.max_width = if wrap { width } else { f32::INFINITY };
                let normal = egui::TextFormat { font_id: font.clone(), color: if ui.visuals().dark_mode { egui::Color32::from_rgb(212, 212, 212) } else { egui::Color32::from_rgb(32, 32, 32) }, ..Default::default() };
                let highlight = egui::TextFormat { background: egui::Color32::from_rgb(240, 190, 65), color: egui::Color32::BLACK, ..normal.clone() };
                let text = text.as_str();
                let mut offset = 0;
                if query.is_empty() {
                    job.append(text, 0.0, normal);
                    return ui.fonts_mut(|fonts| fonts.layout_job(job));
                }
                if !layout_cache.as_ref().is_some_and(|(t, q, o, _)| t == text && q == &query && *o == options) {
                    *layout_cache = Some((text.to_owned(), query.clone(), options, matches(text, &query, options)));
                }
                for range in &layout_cache.as_ref().expect("layout cache initialized").3 {
                    job.append(&text[offset..range.start], 0.0, normal.clone());
                    job.append(&text[range.start..range.end], 0.0, highlight.clone());
                    offset = range.end;
                }
                job.append(&text[offset..], 0.0, normal);
                ui.fonts_mut(|fonts| fonts.layout_job(job))
            };
            let editor_height = ui.available_height();
            egui::ScrollArea::new([!self.word_wrap, true]).auto_shrink([false, false]).show(ui, |ui| {
                ui.horizontal_top(|ui| {
                    let gutter = if self.line_numbers {
                        let width = (self.active_doc().line_count().to_string().len() as f32 + 2.0) * self.font_size;
                        Some(ui.allocate_space(egui::vec2(width, 0.0)).1)
                    } else { None };
                    let editor_id = ui.make_persistent_id(("editor", self.active));
                    let row_background = ui.painter().add(egui::Shape::Noop);
                    let mut output = egui::TextEdit::multiline(&mut edited)
                            .frame(egui::Frame::NONE)
                            .min_size(egui::vec2(ui.available_width(), editor_height))
                            .id(editor_id)
                            .font(egui::FontId::monospace(self.font_size))
                            .lock_focus(true)
                            .layouter(&mut layouter)
                            .desired_width(if self.word_wrap { ui.available_width() } else { f32::INFINITY })
                            .show(ui);
                    let current_line = self.active_doc().text.char_to_line(self.cursor.min(self.active_doc().text.len_chars()));
                    let mut logical_line = 0;
                    let mut highlight_rect = egui::Rect::NOTHING;
                    for row in &output.galley.rows {
                        if logical_line == current_line {
                            let y = output.galley_pos.y + row.pos.y;
                            highlight_rect = highlight_rect.union(egui::Rect::from_min_max(
                                egui::pos2(output.response.rect.left(), y),
                                egui::pos2(output.response.rect.right(), y + self.font_size + 3.0)));
                        }
                        if row.ends_with_newline { logical_line += 1; }
                    }
                    if highlight_rect.is_positive() {
                        let color = if self.theme == Theme::Dark { egui::Color32::from_rgb(40, 45, 51) } else { egui::Color32::from_rgb(225, 235, 245) };
                        ui.painter().set(row_background, egui::Shape::rect_filled(highlight_rect, 0.0, color));
                    }
                    if let Some(gutter) = gutter {
                        let clip = ui.clip_rect();
                        let mut line = 1;
                        let mut first = true;
                        for row in &output.galley.rows {
                            let y = output.galley_pos.y + row.pos.y;
                            if first && y + self.font_size >= clip.top() && y <= clip.bottom() {
                                ui.painter().text(egui::pos2(gutter.right() - 4.0, y),
                                    egui::Align2::RIGHT_TOP, line.to_string(), font.clone(), if ui.visuals().dark_mode { egui::Color32::from_rgb(133, 133, 133) } else { ui.visuals().weak_text_color() });
                            }
                            if y > clip.bottom() { break; }
                            first = row.ends_with_newline;
                            if first { line += 1; }
                        }
                    }
                    if output.response.changed() {
                        self.active_doc_mut().replace_content(&edited);
                        self.buffer_key = Some((self.active, self.active_doc().revision));
                        self.match_index = None;
                    }
                    if let Some(range) = output.cursor_range { self.cursor = range.primary.index.into(); }
                    if self.select_match {
                        self.select_match = false;
                        if let Some(range) = self.search_ranges.get(self.match_index.unwrap_or(usize::MAX)) {
                            let start = edited[..range.start].chars().count();
                            let end = edited[..range.end].chars().count();
                            output.state.cursor.set_char_range(Some(egui::text::CCursorRange::two(
                                egui::text::CCursor::new(start), egui::text::CCursor::new(end))));
                            output.state.store(ui.ctx(), output.response.id);
                            output.response.request_focus();
                            self.cursor = end;
                        }
                    }
                });
            });
            self.editor_buffer = edited;
            self.layout_cache = local_cache;
        });
        if previous_preferences != (self.theme, self.line_numbers, self.font_size, self.search_options, self.word_wrap) {
            match self.persist_preferences() {
                Ok(()) => {},
                Err(error) => self.info = format!("Preferences save failed: {error}"),
            }
        }
    }
}

fn app_icon() -> egui::IconData {
    let mut rgba = Vec::with_capacity(64 * 64 * 4);
    for y in 0..64 {
        for x in 0..64 {
            let pixel = if !(4..60).contains(&x) || !(4..60).contains(&y) { [0, 0, 0, 0] }
            else if (14..50).contains(&x) && (10..54).contains(&y) {
                if (21..43).contains(&x) && ((22..25).contains(&y) || (30..33).contains(&y) || (38..41).contains(&y)) { [39, 76, 100, 255] }
                else { [235, 242, 248, 255] }
            } else { [28, 112, 145, 255] };
            rgba.extend_from_slice(&pixel);
        }
    }
    egui::IconData { rgba, width: 64, height: 64 }
}

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("RustNote")
            .with_icon(app_icon())
            .with_inner_size([1040.0, 720.0])
            .with_min_inner_size([480.0, 320.0]),
        ..Default::default()
    };
    eframe::run_native("RustNote", options, Box::new(|_| { let mut app = RustNote::default(); app.load_preferences(); for arg in std::env::args_os().skip(1) { let path = std::path::PathBuf::from(arg); match Document::open(&path) { Ok(doc) => { if app.tabs.len() == 1 && app.tabs[0].path.is_none() && !app.tabs[0].dirty { app.tabs[0] = doc; } else { app.tabs.push(doc); } app.active = app.tabs.len() - 1; }, Err(error) => app.info = format!("Open failed: {error}"), } } Ok(Box::new(app)) }))
}
