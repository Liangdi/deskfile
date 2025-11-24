pub mod cli;
pub mod error;
pub mod generator;
pub mod utils;
pub mod validator;
pub mod tui;

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;
    use crate::tui::components::FileBrowser;

    #[test]
    fn test_file_browser_creation() {
        let file_browser = FileBrowser::new(PathBuf::from("."));
        assert!(!file_browser.files.is_empty());
        println!("文件浏览器创建成功，发现 {} 个文件/目录", file_browser.files.len());
        println!("当前路径: {}", file_browser.current_path.display());
        println!("是否有父目录: {}", file_browser.current_path.parent().is_some());
        
        // 打印所有文件条目
        for (i, file) in file_browser.files.iter().enumerate() {
            println!("{}: {} {} (dir: {}, exec: {}, img: {})",
                i, file.get_icon(), file.name, file.is_dir, file.is_executable, file.is_image);
        }
        
        // 检查是否有上级目录条目（只有在不是根目录时才有）
        if file_browser.current_path.parent().is_some() {
            let has_parent = file_browser.files.iter().any(|f| f.name == "..");
            println!("检查上级目录条目: {}", has_parent);
            if !has_parent {
                println!("警告：没有找到上级目录条目，但当前路径有父目录");
            }
        }
        
        // 检查文件类型识别
        for file in &file_browser.files {
            if file.name.ends_with(".rs") {
                println!("发现Rust文件: {} {}", file.get_icon(), file.name);
            } else if file.is_dir {
                println!("发现目录: {} {}", file.get_icon(), file.name);
            }
        }
    }

    #[test]
    fn test_file_browser_navigation() {
        let mut file_browser = FileBrowser::new(PathBuf::from("."));
        let initial_index = file_browser.selected_index;
        
        // 测试向下导航
        file_browser.navigate_down();
        assert_ne!(file_browser.selected_index, initial_index);
        
        // 测试向上导航
        file_browser.navigate_up();
        assert_eq!(file_browser.selected_index, initial_index);
        
        println!("文件浏览器导航测试通过");
    }

    #[test]
    fn test_file_type_detection() {
        // 创建一些测试文件
        let test_dir = std::env::temp_dir().join("deskfile_test");
        std::fs::create_dir_all(&test_dir).unwrap();
        
        // 创建测试文件
        let exe_file = test_dir.join("test.sh");
        std::fs::write(&exe_file, "#!/bin/bash\necho test").unwrap();
        
        let img_file = test_dir.join("test.png");
        std::fs::write(&img_file, "fake png content").unwrap();
        
        let txt_file = test_dir.join("test.txt");
        std::fs::write(&txt_file, "text content").unwrap();
        
        let mut browser = FileBrowser::new(test_dir.clone());
        
        // 检查文件类型识别
        for file in &browser.files {
            match file.name.as_str() {
                "test.sh" => assert!(file.is_executable, "sh文件应该被识别为可执行文件"),
                "test.png" => assert!(file.is_image, "png文件应该被识别为图片文件"),
                "test.txt" => assert!(!file.is_executable && !file.is_image, "txt文件应该是普通文件"),
                _ => {}
            }
        }
        
        // 清理测试文件
        std::fs::remove_dir_all(&test_dir).unwrap();
        
        println!("文件类型检测测试通过");
    }
}