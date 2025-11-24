#[cfg(test)]
mod tests {
    use super::super::app::{App, FileBrowserTarget};
    use std::path::PathBuf;

    #[test]
    fn test_file_selection_flow() {
        // 创建应用实例
        let mut app = App::new();
        
        // 模拟打开文件浏览器选择可执行文件
        app.open_file_browser(FileBrowserTarget::Executable);
        assert!(app.file_browser.is_some());
        assert_eq!(app.file_browser_target, FileBrowserTarget::Executable);
        
        // 模拟选择一个测试文件
        let test_path = PathBuf::from("/usr/bin/test");
        app.handle_file_selection(test_path.clone());
        
        // 验证路径是否正确设置
        assert_eq!(app.desktop_file.exec, test_path.to_string_lossy());
        assert!(app.file_browser.is_none()); // 文件浏览器应该被关闭
        assert_eq!(app.current_screen, super::super::app::AppState::Form);
    }

    #[test]
    fn test_icon_file_selection() {
        // 创建应用实例
        let mut app = App::new();
        
        // 模拟打开文件浏览器选择图标文件
        app.open_file_browser(FileBrowserTarget::Icon);
        assert!(app.file_browser.is_some());
        assert_eq!(app.file_browser_target, FileBrowserTarget::Icon);
        
        // 模拟选择一个测试图标文件
        let test_path = PathBuf::from("/usr/share/icons/test.png");
        app.handle_file_selection(test_path.clone());
        
        // 验证路径是否正确设置
        assert_eq!(app.desktop_file.icon, test_path.to_string_lossy());
        assert!(app.file_browser.is_none()); // 文件浏览器应该被关闭
        assert_eq!(app.current_screen, super::super::app::AppState::Form);
    }
}