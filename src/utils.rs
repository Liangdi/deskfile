use crate::error::{DeskfileError, Result};
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

pub fn parse_custom_fields(fields: &[String]) -> Result<HashMap<String, String>> {
    let mut custom_fields = HashMap::new();
    
    for field in fields {
        let parts: Vec<&str> = field.splitn(2, '=').collect();
        if parts.len() != 2 {
            return Err(DeskfileError::CustomFieldError(
                format!("Invalid custom field format: {}. Expected key=value", field)
            ));
        }
        
        let key = parts[0].trim().to_string();
        let value = parts[1].trim().to_string();
        
        if key.is_empty() {
            return Err(DeskfileError::CustomFieldError(
                "Custom field key cannot be empty".to_string()
            ));
        }
        
        if value.is_empty() {
            return Err(DeskfileError::CustomFieldError(
                "Custom field value cannot be empty".to_string()
            ));
        }
        
        custom_fields.insert(key, value);
    }
    
    Ok(custom_fields)
}

pub fn parse_comma_separated_list(input: &str) -> Vec<String> {
    input
        .split(',')
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect()
}

pub fn validate_executable_path(path: &str) -> Result<()> {
    if path.trim().is_empty() {
        return Err(DeskfileError::InvalidFieldValue("Executable path cannot be empty".to_string()));
    }
    
    // Basic validation - check if path starts with / or contains common path separators
    if !path.starts_with('/') && !path.contains('/') && !path.contains('\\') {
        // Allow relative paths and commands that might be in PATH
        tracing::warn!("Executable path '{}' is not an absolute path", path);
    }
    
    Ok(())
}

pub fn validate_icon_path(path: &str) -> Result<()> {
    if path.trim().is_empty() {
        return Err(DeskfileError::InvalidFieldValue("Icon path cannot be empty".to_string()));
    }
    
    // Icon can be either a path or an icon name
    // If it contains path separators, it should be a valid path
    if path.contains('/') || path.contains('\\') {
        // It's a path, do basic validation
        if !path.starts_with('/') && !path.contains('\\') {
            tracing::warn!("Icon path '{}' is not an absolute path", path);
        }
    } else {
        // It's an icon name, which is valid
        tracing::debug!("Using icon name: {}", path);
    }
    
    Ok(())
}

/// 将相对路径转换为绝对路径
/// 如果路径已经是绝对路径，则返回原路径
/// 如果路径是相对路径，则将其转换为相对于当前工作目录的绝对路径
pub fn resolve_to_absolute_path(path: &str) -> Result<String> {
    let path = path.trim();
    
    if path.is_empty() {
        return Err(DeskfileError::InvalidFieldValue("Path cannot be empty".to_string()));
    }
    
    let path_buf = PathBuf::from(path);
    
    // 如果已经是绝对路径，直接返回
    if path_buf.is_absolute() {
        return Ok(path.to_string());
    }
    
    // 对于相对路径，转换为绝对路径
    match std::env::current_dir() {
        Ok(current_dir) => {
            let absolute_path = current_dir.join(path_buf);
            match absolute_path.canonicalize() {
                Ok(canonical_path) => {
                    let path_str = canonical_path.to_string_lossy().to_string();
                    tracing::info!("Converted relative path '{}' to absolute path '{}'", path, path_str);
                    Ok(path_str)
                }
                Err(e) => {
                    tracing::warn!("Failed to canonicalize path '{}': {}", absolute_path.display(), e);
                    // 如果无法规范化，至少返回拼接后的路径
                    Ok(absolute_path.to_string_lossy().to_string())
                }
            }
        }
        Err(e) => {
            tracing::error!("Failed to get current working directory: {}", e);
            Err(DeskfileError::IoError(e))
        }
    }
}

/// 处理 exec 路径，将其转换为绝对路径（如果需要）
pub fn process_exec_path(exec_path: &str) -> Result<String> {
    // 首先验证路径
    validate_executable_path(exec_path)?;
    
    // 如果是简单的命令（不包含路径分隔符），保持原样
    if !exec_path.contains('/') && !exec_path.contains('\\') {
        tracing::debug!("Exec path '{}' appears to be a command name, keeping as is", exec_path);
        return Ok(exec_path.to_string());
    }
    
    // 否则转换为绝对路径
    resolve_to_absolute_path(exec_path)
}

/// 处理 icon 路径，将其转换为绝对路径（如果需要）
pub fn process_icon_path(icon_path: &str) -> Result<String> {
    // 首先验证路径
    validate_icon_path(icon_path)?;
    
    // 如果是图标名称（不包含路径分隔符），保持原样
    if !icon_path.contains('/') && !icon_path.contains('\\') {
        tracing::debug!("Icon path '{}' appears to be an icon name, keeping as is", icon_path);
        return Ok(icon_path.to_string());
    }
    
    // 否则转换为绝对路径
    resolve_to_absolute_path(icon_path)
}

/// 获取可用的系统应用目录列表
pub fn get_system_application_directories() -> Vec<std::path::PathBuf> {
    let mut directories = Vec::new();
    
    // 系统级目录（需要root权限）
    directories.push(std::path::PathBuf::from("/usr/share/applications"));
    directories.push(std::path::PathBuf::from("/usr/local/share/applications"));
    
    // 用户级目录（不需要特殊权限）
    if let Ok(home) = std::env::var("HOME") {
        directories.push(std::path::PathBuf::from(format!("{}/.local/share/applications", home)));
    }
    
    directories
}

/// 检查目录是否存在且有写入权限
pub fn check_directory_writable(path: &Path) -> Result<bool> {
    if !path.exists() {
        // 如果目录不存在，检查是否可以创建
        if let Some(parent) = path.parent() {
            if !parent.exists() {
                return Ok(false);
            }
            // 尝试创建测试文件来检查写入权限
            return check_write_permission(parent);
        }
        return Ok(false);
    }
    
    // 目录存在，检查是否可写
    check_write_permission(path)
}

/// 通过尝试创建临时文件来检查目录写入权限
fn check_write_permission(dir: &Path) -> Result<bool> {
    use std::time::{SystemTime, UNIX_EPOCH};
    
    let timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs();
    
    let test_file = dir.join(format!(".deskfile_test_{}", timestamp));
    
    // 尝试创建临时文件
    match fs::write(&test_file, "test") {
        Ok(_) => {
            // 成功创建，删除测试文件
            let _ = fs::remove_file(&test_file);
            Ok(true)
        }
        Err(_) => Ok(false),
    }
}

/// 选择最佳的安装目录
pub fn select_install_directory() -> Result<std::path::PathBuf> {
    let directories = get_system_application_directories();
    
    // 优先选择用户目录，因为不需要特殊权限
    for dir in &directories {
        if dir.to_string_lossy().contains(".local") {
            if let Ok(true) = check_directory_writable(dir) {
                return Ok(dir.clone());
            }
        }
    }
    
    // 其次选择系统目录
    for dir in &directories {
        if dir.to_string_lossy().contains(".local") {
            continue; // 跳过用户目录，已经检查过
        }
        
        if let Ok(true) = check_directory_writable(dir) {
            return Ok(dir.clone());
        }
    }
    
    // 如果都不行，创建用户目录
    if let Ok(home) = std::env::var("HOME") {
        let user_dir = std::path::PathBuf::from(format!("{}/.local/share/applications", home));
        if let Err(e) = fs::create_dir_all(&user_dir) {
            return Err(DeskfileError::IoError(e));
        }
        return Ok(user_dir);
    }
    
    Err(DeskfileError::SystemDirectoryNotFound(
        "No suitable application directory found".to_string()
    ))
}

/// 安装 .desktop 文件到系统目录
pub fn install_desktop_file(desktop_file: &crate::generator::DesktopFile, app_name: &str) -> Result<std::path::PathBuf> {
    let install_dir = select_install_directory()?;
    let file_path = install_dir.join(format!("{}.desktop", app_name));
    
    // 确保目录存在
    if !install_dir.exists() {
        fs::create_dir_all(&install_dir).map_err(|e| DeskfileError::IoError(e))?;
    }
    
    // 检查文件是否已存在
    if file_path.exists() {
        tracing::warn!("Desktop file already exists at: {:?}", file_path);
        return Err(DeskfileError::InvalidPath(
            format!("Desktop file already exists: {}", file_path.display())
        ));
    }
    
    // 检查是否有写入权限
    if !check_directory_writable(&install_dir)? {
        return Err(DeskfileError::PermissionDenied(
            format!("No write permission for directory: {}", install_dir.display())
        ));
    }
    
    desktop_file.save_to_file(&file_path)?;
    
    tracing::info!("Successfully installed desktop file to: {:?}", file_path);
    Ok(file_path)
}

/// 强制安装 .desktop 文件（允许覆盖）
pub fn force_install_desktop_file(desktop_file: &crate::generator::DesktopFile, app_name: &str) -> Result<std::path::PathBuf> {
    let install_dir = select_install_directory()?;
    let file_path = install_dir.join(format!("{}.desktop", app_name));
    
    // 确保目录存在
    if !install_dir.exists() {
        fs::create_dir_all(&install_dir).map_err(|e| DeskfileError::IoError(e))?;
    }
    
    // 检查是否有写入权限
    if !check_directory_writable(&install_dir)? {
        return Err(DeskfileError::PermissionDenied(
            format!("No write permission for directory: {}", install_dir.display())
        ));
    }
    
    // 如果文件已存在，删除它
    if file_path.exists() {
        tracing::warn!("Overwriting existing desktop file at: {:?}", file_path);
        fs::remove_file(&file_path).map_err(|e| DeskfileError::IoError(e))?;
    }
    
    desktop_file.save_to_file(&file_path)?;
    
    tracing::info!("Successfully force installed desktop file to: {:?}", file_path);
    Ok(file_path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_comma_separated_list() {
        let input = "Office, TextEditor, Utility";
        let result = parse_comma_separated_list(input);
        assert_eq!(result, vec!["Office", "TextEditor", "Utility"]);
    }

    #[test]
    fn test_parse_comma_separated_list_with_spaces() {
        let input = "Office,  TextEditor ,Utility";
        let result = parse_comma_separated_list(input);
        assert_eq!(result, vec!["Office", "TextEditor", "Utility"]);
    }

    #[test]
    fn test_parse_custom_fields() {
        let fields = vec![
            "X-GNOME-FullName=My Application".to_string(),
            "X-KDE-StartupNotify=false".to_string(),
        ];
        let result = parse_custom_fields(&fields).unwrap();
        assert_eq!(result.get("X-GNOME-FullName"), Some(&"My Application".to_string()));
        assert_eq!(result.get("X-KDE-StartupNotify"), Some(&"false".to_string()));
    }

    #[test]
    fn test_parse_custom_fields_invalid_format() {
        let fields = vec!["InvalidField".to_string()];
        let result = parse_custom_fields(&fields);
        assert!(result.is_err());
    }

    #[test]
    fn test_resolve_to_absolute_path() {
        // 测试绝对路径保持不变
        let absolute_path = "/usr/bin/test";
        let result = resolve_to_absolute_path(absolute_path).unwrap();
        assert_eq!(result, absolute_path);

        // 测试相对路径转换为绝对路径
        let relative_path = "./test";
        let result = resolve_to_absolute_path(relative_path).unwrap();
        assert!(result.contains("test"));
        assert!(PathBuf::from(&result).is_absolute());
    }

    #[test]
    fn test_process_exec_path() {
        // 测试命令名称保持不变
        let cmd = "firefox";
        let result = process_exec_path(cmd).unwrap();
        assert_eq!(result, cmd);

        // 测试相对路径转换为绝对路径
        let relative_path = "./myapp";
        let result = process_exec_path(relative_path).unwrap();
        assert!(PathBuf::from(&result).is_absolute());

        // 测试绝对路径保持不变
        let absolute_path = "/usr/bin/myapp";
        let result = process_exec_path(absolute_path).unwrap();
        assert_eq!(result, absolute_path);
    }

    #[test]
    fn test_process_icon_path() {
        // 测试图标名称保持不变
        let icon_name = "firefox";
        let result = process_icon_path(icon_name).unwrap();
        assert_eq!(result, icon_name);

        // 测试相对路径转换为绝对路径
        let relative_path = "./icon.png";
        let result = process_icon_path(relative_path).unwrap();
        assert!(PathBuf::from(&result).is_absolute());

        // 测试绝对路径保持不变
        let absolute_path = "/usr/share/icons/icon.png";
        let result = process_icon_path(absolute_path).unwrap();
        assert_eq!(result, absolute_path);
    }
}