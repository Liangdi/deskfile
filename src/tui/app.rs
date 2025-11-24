use anyhow::Result;
use crate::generator::{DesktopFile, DesktopFileGenerator};
use crate::validator::DesktopFileValidator;
use crate::utils;
use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq)]
pub enum AppState {
    MainMenu,
    Form,
    Advanced,
    Preview,
    Help,
}

#[derive(Debug, Clone)]
pub struct App {
    pub current_screen: AppState,
    pub main_menu_selected: usize,
    pub desktop_file: DesktopFile,
    pub form_field_index: usize,
    pub advanced_field_index: usize,
    pub output_path: Option<PathBuf>,
    pub show_help: bool,
    pub saved: bool,
}

impl App {
    pub fn new() -> Self {
        Self {
            current_screen: AppState::MainMenu,
            main_menu_selected: 0,
            desktop_file: DesktopFile::new(
                "".to_string(),
                "".to_string(),
                "".to_string(),
            ),
            form_field_index: 0,
            advanced_field_index: 0,
            output_path: None,
            show_help: false,
            saved: false,
        }
    }

    pub fn draw(&mut self, frame: &mut ratatui::Frame) {
        match self.current_screen {
            AppState::MainMenu => {
                crate::tui::main_menu::draw_main_menu(frame, self);
            }
            AppState::Form => {
                crate::tui::form::draw_form(frame, self);
            }
            AppState::Advanced => {
                crate::tui::advanced::draw_advanced(frame, self);
            }
            AppState::Preview => {
                crate::tui::preview::draw_preview(frame, self);
            }
            AppState::Help => {
                crate::tui::main_menu::draw_help(frame);
            }
        }
    }

    // 主菜单相关方法
    pub fn main_menu_next(&mut self) {
        self.main_menu_selected = (self.main_menu_selected + 1) % 5; // 5个菜单项
    }

    pub fn main_menu_previous(&mut self) {
        if self.main_menu_selected == 0 {
            self.main_menu_selected = 4;
        } else {
            self.main_menu_selected -= 1;
        }
    }

    pub fn handle_main_menu_selection(&mut self) -> Result<()> {
        match self.main_menu_selected {
            0 => {
                // 创建新的 .desktop 文件
                self.current_screen = AppState::Form;
                // 重置表单数据
                self.desktop_file = DesktopFile::new(
                    "".to_string(),
                    "".to_string(),
                    "".to_string(),
                );
                self.form_field_index = 0;
            }
            1 => {
                // 编辑现有的 .desktop 文件
                // TODO: 实现文件选择器
                tracing::info!("编辑现有文件功能待实现");
            }
            2 => {
                // 使用模板创建
                // TODO: 实现模板选择
                tracing::info!("模板功能待实现");
            }
            3 => {
                // 查看帮助
                self.show_help = true;
                self.current_screen = AppState::Help;
            }
            4 => {
                // 退出
                std::process::exit(0);
            }
            _ => {}
        }
        Ok(())
    }

    // 表单相关方法
    pub fn form_next_field(&mut self) {
        self.form_field_index = (self.form_field_index + 1) % 5; // 5个基本字段
    }

    pub fn form_previous_field(&mut self) {
        if self.form_field_index == 0 {
            self.form_field_index = 4;
        } else {
            self.form_field_index -= 1;
        }
    }

    pub fn handle_form_input(&mut self, key: crossterm::event::KeyCode) {
        match self.form_field_index {
            0 => self.handle_name_input(key),
            1 => self.handle_exec_input(key),
            2 => self.handle_icon_input(key),
            3 => self.handle_type_input(key),
            4 => self.handle_comment_input(key),
            _ => {}
        }
    }

    pub fn handle_name_input(&mut self, key: crossterm::event::KeyCode) {
        match key {
            crossterm::event::KeyCode::Char(c) => {
                self.desktop_file.name.push(c);
            }
            crossterm::event::KeyCode::Backspace => {
                self.desktop_file.name.pop();
            }
            _ => {}
        }
    }

    pub fn handle_exec_input(&mut self, key: crossterm::event::KeyCode) {
        match key {
            crossterm::event::KeyCode::Char(c) => {
                self.desktop_file.exec.push(c);
            }
            crossterm::event::KeyCode::Backspace => {
                self.desktop_file.exec.pop();
            }
            _ => {}
        }
    }

    pub fn handle_icon_input(&mut self, key: crossterm::event::KeyCode) {
        match key {
            crossterm::event::KeyCode::Char(c) => {
                self.desktop_file.icon.push(c);
            }
            crossterm::event::KeyCode::Backspace => {
                self.desktop_file.icon.pop();
            }
            _ => {}
        }
    }

    pub fn handle_type_input(&mut self, key: crossterm::event::KeyCode) {
        match key {
            crossterm::event::KeyCode::Char(c) => {
                self.desktop_file.type_.push(c);
            }
            crossterm::event::KeyCode::Backspace => {
                self.desktop_file.type_.pop();
            }
            _ => {}
        }
    }

    pub fn handle_comment_input(&mut self, key: crossterm::event::KeyCode) {
        match key {
            crossterm::event::KeyCode::Char(c) => {
                if let Some(ref mut comment) = self.desktop_file.comment {
                    comment.push(c);
                } else {
                    self.desktop_file.comment = Some(c.to_string());
                }
            }
            crossterm::event::KeyCode::Backspace => {
                if let Some(ref mut comment) = self.desktop_file.comment {
                    comment.pop();
                    if comment.is_empty() {
                        self.desktop_file.comment = None;
                    }
                }
            }
            _ => {}
        }
    }

    pub fn handle_form_action(&mut self) -> Result<()> {
        match self.form_field_index {
            1 => {
                // 可执行文件路径，打开文件浏览器
                // TODO: 实现文件浏览器
                tracing::info!("文件浏览器功能待实现");
            }
            2 => {
                // 图标文件路径，打开文件浏览器
                // TODO: 实现文件浏览器
                tracing::info!("文件浏览器功能待实现");
            }
            _ => {
                // 跳转到高级选项
                self.current_screen = AppState::Advanced;
            }
        }
        Ok(())
    }

    // 高级选项相关方法
    pub fn advanced_next_field(&mut self) {
        self.advanced_field_index = (self.advanced_field_index + 1) % 6; // 6个高级字段
    }

    pub fn advanced_previous_field(&mut self) {
        if self.advanced_field_index == 0 {
            self.advanced_field_index = 5;
        } else {
            self.advanced_field_index -= 1;
        }
    }

    pub fn handle_advanced_input(&mut self, key: crossterm::event::KeyCode) {
        match self.advanced_field_index {
            0 => self.handle_categories_input(key),
            1 => self.handle_keywords_input(key),
            2 => self.handle_terminal_toggle(),
            3 => self.handle_startup_notify_toggle(),
            4 => self.handle_working_dir_input(key),
            5 => self.handle_mime_types_input(key),
            _ => {}
        }
    }

    pub fn handle_categories_input(&mut self, key: crossterm::event::KeyCode) {
        match key {
            crossterm::event::KeyCode::Char(c) => {
                if let Some(ref mut categories) = self.desktop_file.categories {
                    categories[0].push(c);
                } else {
                    self.desktop_file.categories = Some(vec![c.to_string()]);
                }
            }
            crossterm::event::KeyCode::Backspace => {
                if let Some(ref mut categories) = self.desktop_file.categories {
                    if !categories.is_empty() {
                        categories[0].pop();
                        if categories[0].is_empty() {
                            categories.remove(0);
                            if categories.is_empty() {
                                self.desktop_file.categories = None;
                            }
                        }
                    }
                }
            }
            _ => {}
        }
    }

    pub fn handle_keywords_input(&mut self, key: crossterm::event::KeyCode) {
        match key {
            crossterm::event::KeyCode::Char(c) => {
                if let Some(ref mut keywords) = self.desktop_file.keywords {
                    keywords[0].push(c);
                } else {
                    self.desktop_file.keywords = Some(vec![c.to_string()]);
                }
            }
            crossterm::event::KeyCode::Backspace => {
                if let Some(ref mut keywords) = self.desktop_file.keywords {
                    if !keywords.is_empty() {
                        keywords[0].pop();
                        if keywords[0].is_empty() {
                            keywords.remove(0);
                            if keywords.is_empty() {
                                self.desktop_file.keywords = None;
                            }
                        }
                    }
                }
            }
            _ => {}
        }
    }

    pub fn handle_terminal_toggle(&mut self) {
        self.desktop_file.terminal = !self.desktop_file.terminal;
    }

    pub fn handle_startup_notify_toggle(&mut self) {
        self.desktop_file.startup_notify = !self.desktop_file.startup_notify;
    }

    pub fn handle_working_dir_input(&mut self, key: crossterm::event::KeyCode) {
        // TODO: 实现工作目录输入
        match key {
            crossterm::event::KeyCode::Char(c) => {
                if let Some(path) = self.desktop_file.custom_fields.get_mut("Path") {
                    path.push(c);
                } else {
                    self.desktop_file.custom_fields.insert("Path".to_string(), c.to_string());
                }
            }
            crossterm::event::KeyCode::Backspace => {
                if let Some(path) = self.desktop_file.custom_fields.get_mut("Path") {
                    path.pop();
                    if path.is_empty() {
                        self.desktop_file.custom_fields.remove("Path");
                    }
                }
            }
            _ => {}
        }
    }

    pub fn handle_mime_types_input(&mut self, key: crossterm::event::KeyCode) {
        match key {
            crossterm::event::KeyCode::Char(c) => {
                if let Some(mime) = self.desktop_file.custom_fields.get_mut("MimeType") {
                    mime.push(c);
                } else {
                    self.desktop_file.custom_fields.insert("MimeType".to_string(), c.to_string());
                }
            }
            crossterm::event::KeyCode::Backspace => {
                if let Some(mime) = self.desktop_file.custom_fields.get_mut("MimeType") {
                    mime.pop();
                    if mime.is_empty() {
                        self.desktop_file.custom_fields.remove("MimeType");
                    }
                }
            }
            _ => {}
        }
    }

    pub fn handle_advanced_action(&mut self) -> Result<()> {
        match self.advanced_field_index {
            4 => {
                // 工作目录，打开文件浏览器
                // TODO: 实现文件浏览器
                tracing::info!("文件浏览器功能待实现");
            }
            _ => {
                // 跳转到预览
                self.current_screen = AppState::Preview;
            }
        }
        Ok(())
    }

    // 预览相关方法
    pub fn save_desktop_file(&mut self) -> Result<()> {
        // 验证必填字段
        let validator = DesktopFileValidator::new();
        validator.validate_generated_content(
            &self.desktop_file.name,
            &self.desktop_file.exec,
            &self.desktop_file.icon,
        )?;

        // 处理路径
        let processed_exec = utils::process_exec_path(&self.desktop_file.exec)?;
        let processed_icon = utils::process_icon_path(&self.desktop_file.icon)?;

        // 创建新的 desktop file
        let mut desktop_file = DesktopFile::new(
            self.desktop_file.name.clone(),
            processed_exec,
            processed_icon,
        )
        .with_type(self.desktop_file.type_.clone())
        .with_terminal(self.desktop_file.terminal)
        .with_startup_notify(self.desktop_file.startup_notify);

        if let Some(ref comment) = self.desktop_file.comment {
            desktop_file = desktop_file.with_comment(comment.clone());
        }

        if let Some(ref categories) = self.desktop_file.categories {
            desktop_file = desktop_file.with_categories(categories.clone());
        }

        if let Some(ref keywords) = self.desktop_file.keywords {
            desktop_file = desktop_file.with_keywords(keywords.clone());
        }

        // 添加自定义字段
        for (key, value) in &self.desktop_file.custom_fields {
            desktop_file = desktop_file.with_custom_field(key.clone(), value.clone());
        }

        // 确定输出路径
        let output_path = self.output_path.clone().unwrap_or_else(|| {
            PathBuf::from(format!("{}.desktop", self.desktop_file.name))
        });

        // 生成文件
        let generator = DesktopFileGenerator::new();
        generator.generate(&desktop_file, &output_path)?;

        self.saved = true;
        tracing::info!("Successfully saved desktop file to: {:?}", output_path);
        Ok(())
    }

    pub fn confirm_save(&mut self) -> Result<()> {
        self.save_desktop_file()?;
        self.current_screen = AppState::MainMenu;
        Ok(())
    }

    // 导航方法
    pub fn return_to_main_menu(&mut self) {
        self.current_screen = AppState::MainMenu;
    }

    pub fn return_to_form(&mut self) {
        self.current_screen = AppState::Form;
    }

    pub fn return_to_advanced(&mut self) {
        self.current_screen = AppState::Advanced;
    }

    pub fn show_help(&mut self) {
        self.show_help = true;
        self.current_screen = AppState::Help;
    }

    pub fn close_help(&mut self) {
        self.show_help = false;
        self.current_screen = AppState::MainMenu;
    }
}