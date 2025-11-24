use anyhow::Result;
use crate::generator::{DesktopFile, DesktopFileGenerator};
use crate::validator::DesktopFileValidator;
use crate::utils;
use crate::tui::components::{FileBrowser, SelectField};
use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq)]
pub enum AppState {
    MainMenu,
    Form,
    Advanced,
    Preview,
    Help,
    FileBrowser,
}

#[derive(Debug, Clone, PartialEq)]
pub enum FormMode {
    Navigation,
    Editing,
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
    pub error_message: Option<String>,
    pub show_error: bool,
    pub file_browser: Option<FileBrowser>,
    pub file_browser_target: FileBrowserTarget,
    pub type_selector: SelectField,
    pub form_mode: FormMode,
}

#[derive(Debug, Clone, PartialEq)]
pub enum FileBrowserTarget {
    Executable,
    Icon,
    WorkingDir,
}

impl App {
    pub fn new() -> Self {
        let mut type_selector = SelectField::new(
            "应用程序类型:".to_string(),
            vec![
                "Application".to_string(),
                "Link".to_string(),
                "Directory".to_string(),
            ],
        );
        type_selector.set_selected(0); // 默认选择 Application
        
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
            error_message: None,
            show_error: false,
            file_browser: None,
            file_browser_target: FileBrowserTarget::Executable,
            type_selector,
            form_mode: FormMode::Navigation,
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
            AppState::FileBrowser => {
                if let Some(ref file_browser) = self.file_browser {
                    file_browser.render(frame, frame.area());
                }
            }
        }
    }

    // 主菜单相关方法
    pub fn main_menu_next(&mut self) {
        self.main_menu_selected = (self.main_menu_selected + 1) % 3; // 3个菜单项
    }

    pub fn main_menu_previous(&mut self) {
        if self.main_menu_selected == 0 {
            self.main_menu_selected = 2;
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
                // 查看帮助
                self.show_help = true;
                self.current_screen = AppState::Help;
            }
            2 => {
                // 退出
                std::process::exit(0);
            }
            _ => {}
        }
        Ok(())
    }

    // 表单相关方法
    pub fn form_next_field(&mut self) {
        if self.form_mode != FormMode::Navigation {
            return;
        }
        
        // 清除当前字段的特殊状态
        if self.form_field_index == 3 {
            // 如果是类型字段，收起下拉列表
            self.type_selector.set_focus(false);
        }
        
        self.form_field_index = (self.form_field_index + 1) % 5; // 5个基本字段
        
        // 设置新字段的特殊状态
        if self.form_field_index == 3 {
            // 如果是类型字段，设置焦点但不展开
            self.type_selector.set_focus(true);
        }
    }

    pub fn form_previous_field(&mut self) {
        if self.form_mode != FormMode::Navigation {
            return;
        }
        
        // 清除当前字段的特殊状态
        if self.form_field_index == 3 {
            // 如果是类型字段，收起下拉列表
            self.type_selector.set_focus(false);
        }
        
        if self.form_field_index == 0 {
            self.form_field_index = 4;
        } else {
            self.form_field_index -= 1;
        }
        
        // 设置新字段的特殊状态
        if self.form_field_index == 3 {
            // 如果是类型字段，设置焦点但不展开
            self.type_selector.set_focus(true);
        }
    }

    pub fn enter_edit_mode(&mut self) {
        if self.form_mode == FormMode::Navigation {
            // 特殊字段（文件浏览器、类型选择器）保持原有行为
            match self.form_field_index {
                1 | 2 => {
                    // 可执行文件和图标文件字段，打开文件浏览器
                    let target = if self.form_field_index == 1 {
                        FileBrowserTarget::Executable
                    } else {
                        FileBrowserTarget::Icon
                    };
                    self.open_file_browser(target);
                    return;
                }
                3 => {
                    // 应用程序类型字段，展开/收起下拉列表
                    self.type_selector.toggle_expanded();
                    return;
                }
                _ => {
                    // 普通文本字段，进入编辑模式
                    self.form_mode = FormMode::Editing;
                    tracing::debug!("进入编辑模式，字段索引: {}", self.form_field_index);
                }
            }
        }
    }

    pub fn exit_edit_mode(&mut self) {
        if self.form_mode == FormMode::Editing {
            self.form_mode = FormMode::Navigation;
            tracing::debug!("退出编辑模式");
        }
    }

    pub fn handle_form_input(&mut self, key: crossterm::event::KeyCode) {
        match self.form_mode {
            FormMode::Navigation => {
                // 导航模式下，如果用户开始输入字符，自动进入编辑模式
                match key {
                    crossterm::event::KeyCode::Char(_c) => {
                        // 对于普通文本字段，自动进入编辑模式并处理输入
                        match self.form_field_index {
                            0 | 4 => {
                                // 应用程序名称和描述字段，自动进入编辑模式
                                self.form_mode = FormMode::Editing;
                                tracing::debug!("自动进入编辑模式，字段索引: {}", self.form_field_index);
                                // 立即处理这个字符输入
                                match self.form_field_index {
                                    0 => self.handle_name_input(key),
                                    4 => self.handle_comment_input(key),
                                    _ => {}
                                }
                            }
                            1 | 2 => {
                                // 可执行文件和图标文件字段，打开文件浏览器（保持原有行为）
                                // 不自动进入编辑模式，保持文件浏览器功能
                            }
                            3 => {
                                // 类型选择器，在导航模式下也能处理方向键
                                self.handle_type_input(key);
                            }
                            _ => {}
                        }
                    }
                    crossterm::event::KeyCode::Backspace => {
                        // 对于普通文本字段，Backspace也自动进入编辑模式
                        match self.form_field_index {
                            0 | 4 => {
                                self.form_mode = FormMode::Editing;
                                tracing::debug!("自动进入编辑模式（Backspace），字段索引: {}", self.form_field_index);
                                // 立即处理这个退格输入
                                match self.form_field_index {
                                    0 => self.handle_name_input(key),
                                    4 => self.handle_comment_input(key),
                                    _ => {}
                                }
                            }
                            _ => {
                                // 其他字段忽略退格键
                            }
                        }
                    }
                    _ => {
                        // 其他按键（如方向键）可以传递给具体的字段处理器
                        match self.form_field_index {
                            3 => self.handle_type_input(key), // 类型选择器在导航模式下也能处理方向键
                            _ => {}
                        }
                    }
                }
            }
            FormMode::Editing => {
                // 编辑模式下处理字符输入
                match self.form_field_index {
                    0 => self.handle_name_input(key),
                    1 => self.handle_exec_input(key),
                    2 => self.handle_icon_input(key),
                    4 => self.handle_comment_input(key),
                    _ => {}
                }
            }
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
            crossterm::event::KeyCode::Enter => {
                // 在编辑模式下，Enter键可以退出编辑模式或打开文件浏览器
                self.exit_edit_mode();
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
            crossterm::event::KeyCode::Enter => {
                // 在编辑模式下，Enter键可以退出编辑模式或打开文件浏览器
                self.exit_edit_mode();
            }
            _ => {}
        }
    }

    pub fn handle_type_input(&mut self, key: crossterm::event::KeyCode) {
        match key {
            crossterm::event::KeyCode::Up => {
                self.type_selector.previous_option();
                self.update_desktop_file_type();
            }
            crossterm::event::KeyCode::Down => {
                self.type_selector.next_option();
                self.update_desktop_file_type();
            }
            crossterm::event::KeyCode::Enter => {
                self.type_selector.toggle_expanded();
            }
            crossterm::event::KeyCode::Left | crossterm::event::KeyCode::Right => {
                self.type_selector.toggle_expanded();
            }
            _ => {}
        }
    }

    fn update_desktop_file_type(&mut self) {
        if let Some(selected_type) = self.type_selector.get_selected() {
            self.desktop_file.type_ = selected_type.clone();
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
                self.open_file_browser(FileBrowserTarget::Executable);
            }
            2 => {
                // 图标文件路径，打开文件浏览器
                self.open_file_browser(FileBrowserTarget::Icon);
            }
            3 => {
                // 应用程序类型，展开/收起下拉列表
                self.type_selector.toggle_expanded();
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
        // 清除之前的错误状态
        self.clear_error();
        
        // 验证必填字段
        let validator = DesktopFileValidator::new();
        if let Err(e) = validator.validate_generated_content(
            &self.desktop_file.name,
            &self.desktop_file.exec,
            &self.desktop_file.icon,
        ) {
            // 在TUI中显示错误而不是退出程序
            self.set_error(format!("验证失败: {}", e));
            return Ok(()); // 返回Ok以避免程序退出
        }

        // 验证类型字段
        if self.desktop_file.type_.trim().is_empty() {
            self.set_error("应用程序类型不能为空".to_string());
            return Ok(());
        }

        // 处理路径
        let processed_exec = match utils::process_exec_path(&self.desktop_file.exec) {
            Ok(path) => path,
            Err(e) => {
                self.set_error(format!("可执行文件路径处理失败: {}", e));
                return Ok(());
            }
        };
        
        let processed_icon = match utils::process_icon_path(&self.desktop_file.icon) {
            Ok(path) => path,
            Err(e) => {
                self.set_error(format!("图标文件路径处理失败: {}", e));
                return Ok(());
            }
        };

        // 同步类型选择器的值到desktop_file
        self.update_desktop_file_type();
        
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
        if let Err(e) = generator.generate(&desktop_file, &output_path) {
            self.set_error(format!("文件生成失败: {}", e));
            return Ok(());
        }

        self.saved = true;
        self.clear_error(); // 清除错误状态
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

    // 错误处理相关方法
    pub fn set_error(&mut self, message: String) {
        self.error_message = Some(message);
        self.show_error = true;
        tracing::warn!("设置错误状态: {}", self.error_message.as_ref().unwrap());
    }

    pub fn clear_error(&mut self) {
        self.error_message = None;
        self.show_error = false;
    }

    pub fn has_error(&self) -> bool {
        self.show_error
    }

    pub fn get_error_message(&self) -> Option<&String> {
        self.error_message.as_ref()
    }

    // 文件浏览器相关方法
    pub fn open_file_browser(&mut self, target: FileBrowserTarget) {
        let start_path = match target {
            FileBrowserTarget::Executable => {
                // 从当前执行路径开始，或者使用已有的路径
                if !self.desktop_file.exec.is_empty() {
                    if let Some(parent) = std::path::Path::new(&self.desktop_file.exec).parent() {
                        parent.to_path_buf()
                    } else {
                        std::env::current_dir().unwrap_or_else(|_| PathBuf::from("/"))
                    }
                } else {
                    std::env::current_dir().unwrap_or_else(|_| PathBuf::from("/"))
                }
            }
            FileBrowserTarget::Icon => {
                // 从当前图标路径开始，或者使用已有的路径
                if !self.desktop_file.icon.is_empty() {
                    if let Some(parent) = std::path::Path::new(&self.desktop_file.icon).parent() {
                        parent.to_path_buf()
                    } else {
                        std::env::current_dir().unwrap_or_else(|_| PathBuf::from("/"))
                    }
                } else {
                    std::env::current_dir().unwrap_or_else(|_| PathBuf::from("/"))
                }
            }
            FileBrowserTarget::WorkingDir => {
                // 从当前工作目录开始
                std::env::current_dir().unwrap_or_else(|_| PathBuf::from("/"))
            }
        };

        self.file_browser = Some(FileBrowser::new(start_path));
        self.file_browser_target = target;
        self.current_screen = AppState::FileBrowser;
    }

    pub fn close_file_browser(&mut self) {
        self.file_browser = None;
        // 根据之前的文件浏览器目标返回到相应的界面
        match self.file_browser_target {
            FileBrowserTarget::Executable | FileBrowserTarget::Icon => {
                self.current_screen = AppState::Form;
            }
            FileBrowserTarget::WorkingDir => {
                self.current_screen = AppState::Advanced;
            }
        }
    }

    pub fn handle_file_selection(&mut self, selected_path: PathBuf) {
        let path_str = selected_path.to_string_lossy().to_string();
        
        match self.file_browser_target {
            FileBrowserTarget::Executable => {
                self.desktop_file.exec = path_str;
            }
            FileBrowserTarget::Icon => {
                self.desktop_file.icon = path_str;
            }
            FileBrowserTarget::WorkingDir => {
                self.desktop_file.custom_fields.insert("Path".to_string(), path_str);
            }
        }
        
        self.close_file_browser();
    }
}
