#[cfg(test)]
mod tests {
    use super::super::app::{App, AppState};
    use crate::generator::DesktopFile;

    #[test]
    fn test_app_creation() {
        let app = App::new();
        assert_eq!(app.current_screen, AppState::MainMenu);
        assert_eq!(app.main_menu_selected, 0);
        assert_eq!(app.form_field_index, 0);
        assert_eq!(app.advanced_field_index, 0);
        assert!(!app.show_help);
        assert!(!app.saved);
    }

    #[test]
    fn test_main_menu_navigation() {
        let mut app = App::new();
        
        // 测试向下导航
        app.main_menu_next();
        assert_eq!(app.main_menu_selected, 1);
        
        app.main_menu_next();
        assert_eq!(app.main_menu_selected, 2);
        
        // 测试向上导航
        app.main_menu_previous();
        assert_eq!(app.main_menu_selected, 1);
        
        app.main_menu_previous();
        assert_eq!(app.main_menu_selected, 0);
        
        // 测试循环导航
        app.main_menu_previous();
        assert_eq!(app.main_menu_selected, 4); // 最后一个菜单项
    }

    #[test]
    fn test_form_navigation() {
        let mut app = App::new();
        app.current_screen = AppState::Form;
        
        // 测试表单字段导航
        app.form_next_field();
        assert_eq!(app.form_field_index, 1);
        
        app.form_next_field();
        assert_eq!(app.form_field_index, 2);
        
        // 测试向上导航
        app.form_previous_field();
        assert_eq!(app.form_field_index, 1);
        
        // 测试循环导航
        app.form_previous_field();
        assert_eq!(app.form_field_index, 0);
        
        app.form_previous_field();
        assert_eq!(app.form_field_index, 4); // 最后一个字段
    }

    #[test]
    fn test_advanced_navigation() {
        let mut app = App::new();
        app.current_screen = AppState::Advanced;
        
        // 测试高级选项字段导航
        app.advanced_next_field();
        assert_eq!(app.advanced_field_index, 1);
        
        app.advanced_next_field();
        assert_eq!(app.advanced_field_index, 2);
        
        // 测试向上导航
        app.advanced_previous_field();
        assert_eq!(app.advanced_field_index, 1);
        
        // 测试循环导航
        app.advanced_previous_field();
        assert_eq!(app.advanced_field_index, 0);
        
        app.advanced_previous_field();
        assert_eq!(app.advanced_field_index, 5); // 最后一个字段 (索引 0-5)
    }

    #[test]
    fn test_desktop_file_input() {
        let mut app = App::new();
        
        // 测试名称输入
        app.handle_name_input(crossterm::event::KeyCode::Char('T'));
        app.handle_name_input(crossterm::event::KeyCode::Char('e'));
        app.handle_name_input(crossterm::event::KeyCode::Char('s'));
        app.handle_name_input(crossterm::event::KeyCode::Char('t'));
        assert_eq!(app.desktop_file.name, "Test");
        
        // 测试退格
        app.handle_name_input(crossterm::event::KeyCode::Backspace);
        assert_eq!(app.desktop_file.name, "Tes");
    }

    #[test]
    fn test_desktop_file_exec_input() {
        let mut app = App::new();
        
        // 测试可执行文件路径输入
        app.handle_exec_input(crossterm::event::KeyCode::Char('/'));
        app.handle_exec_input(crossterm::event::KeyCode::Char('u'));
        app.handle_exec_input(crossterm::event::KeyCode::Char('s'));
        app.handle_exec_input(crossterm::event::KeyCode::Char('r'));
        app.handle_exec_input(crossterm::event::KeyCode::Char('/'));
        app.handle_exec_input(crossterm::event::KeyCode::Char('b'));
        app.handle_exec_input(crossterm::event::KeyCode::Char('i'));
        app.handle_exec_input(crossterm::event::KeyCode::Char('n'));
        assert_eq!(app.desktop_file.exec, "/usr/bin");
    }

    #[test]
    fn test_desktop_file_comment_input() {
        let mut app = App::new();
        
        // 测试描述输入
        app.handle_comment_input(crossterm::event::KeyCode::Char('T'));
        app.handle_comment_input(crossterm::event::KeyCode::Char('e'));
        app.handle_comment_input(crossterm::event::KeyCode::Char('s'));
        app.handle_comment_input(crossterm::event::KeyCode::Char('t'));
        
        assert_eq!(app.desktop_file.comment, Some("Test".to_string()));
        
        // 测试退格
        app.handle_comment_input(crossterm::event::KeyCode::Backspace);
        assert_eq!(app.desktop_file.comment, Some("Tes".to_string()));
        
        // 测试清空
        app.handle_comment_input(crossterm::event::KeyCode::Backspace);
        app.handle_comment_input(crossterm::event::KeyCode::Backspace);
        app.handle_comment_input(crossterm::event::KeyCode::Backspace);
        assert_eq!(app.desktop_file.comment, None);
    }

    #[test]
    fn test_screen_navigation() {
        let mut app = App::new();
        
        // 初始状态应该是主菜单
        assert_eq!(app.current_screen, AppState::MainMenu);
        
        // 测试切换到表单
        app.current_screen = AppState::Form;
        assert_eq!(app.current_screen, AppState::Form);
        
        // 测试切换到高级选项
        app.current_screen = AppState::Advanced;
        assert_eq!(app.current_screen, AppState::Advanced);
        
        // 测试切换到预览
        app.current_screen = AppState::Preview;
        assert_eq!(app.current_screen, AppState::Preview);
        
        // 测试切换到帮助
        app.current_screen = AppState::Help;
        assert_eq!(app.current_screen, AppState::Help);
        
        // 测试返回主菜单
        app.return_to_main_menu();
        assert_eq!(app.current_screen, AppState::MainMenu);
        
        // 测试返回表单
        app.current_screen = AppState::Advanced;
        app.return_to_form();
        assert_eq!(app.current_screen, AppState::Form);
    }

    #[test]
    fn test_terminal_toggle() {
        let mut app = App::new();
        
        // 初始状态
        assert!(!app.desktop_file.terminal);
        
        // 切换终端选项
        app.handle_terminal_toggle();
        assert!(app.desktop_file.terminal);
        
        // 再次切换
        app.handle_terminal_toggle();
        assert!(!app.desktop_file.terminal);
    }

    #[test]
    fn test_startup_notify_toggle() {
        let mut app = App::new();
        
        // 初始状态（默认是 true）
        assert!(app.desktop_file.startup_notify);
        
        // 切换启动通知选项
        app.handle_startup_notify_toggle();
        assert!(!app.desktop_file.startup_notify);
        
        // 再次切换
        app.handle_startup_notify_toggle();
        assert!(app.desktop_file.startup_notify);
    }

    #[test]
    fn test_custom_fields_input() {
        let mut app = App::new();
        
        // 测试工作目录输入
        app.handle_working_dir_input(crossterm::event::KeyCode::Char('h'));
        app.handle_working_dir_input(crossterm::event::KeyCode::Char('o'));
        app.handle_working_dir_input(crossterm::event::KeyCode::Char('m'));
        app.handle_working_dir_input(crossterm::event::KeyCode::Char('e'));
        
        assert_eq!(app.desktop_file.custom_fields.get("Path"), Some(&"home".to_string()));
        
        // 测试 MIME 类型输入
        app.handle_mime_types_input(crossterm::event::KeyCode::Char('t'));
        app.handle_mime_types_input(crossterm::event::KeyCode::Char('e'));
        app.handle_mime_types_input(crossterm::event::KeyCode::Char('x'));
        app.handle_mime_types_input(crossterm::event::KeyCode::Char('t'));
        
        assert_eq!(app.desktop_file.custom_fields.get("MimeType"), Some(&"text".to_string()));
    }
}