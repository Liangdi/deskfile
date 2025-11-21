use crate::error::{DeskfileError, Result};
use std::fs;
use std::path::Path;

pub struct DesktopFileValidator;

impl DesktopFileValidator {
    pub fn new() -> Self {
        Self
    }

    pub fn validate_file(&self, file_path: &Path) -> Result<()> {
        tracing::info!("Validating .desktop file: {:?}", file_path);
        
        if !file_path.exists() {
            return Err(DeskfileError::InvalidPath(format!("File does not exist: {:?}", file_path)));
        }

        let content = fs::read_to_string(file_path).map_err(|e| DeskfileError::IoError(e))?;
        self.validate_content(&content)
    }

    pub fn validate_content(&self, content: &str) -> Result<()> {
        let lines: Vec<&str> = content.lines().collect();
        
        // Check if file starts with [Desktop Entry]
        if lines.is_empty() || !lines[0].trim().starts_with("[Desktop Entry]") {
            return Err(DeskfileError::InvalidFormat("File must start with [Desktop Entry]".to_string()));
        }

        let mut has_name = false;
        let mut has_exec = false;
        let mut has_icon = false;
        let mut has_type = false;

        for (line_num, line) in lines.iter().enumerate().skip(1) {
            let line = line.trim();
            
            // Skip empty lines and comments
            if line.is_empty() || line.starts_with('#') {
                continue;
            }

            // Check for key=value format
            if !line.contains('=') {
                return Err(DeskfileError::InvalidFormat(format!("Invalid format at line {}: {}", line_num + 1, line)));
            }

            let parts: Vec<&str> = line.splitn(2, '=').collect();
            if parts.len() != 2 {
                return Err(DeskfileError::InvalidFormat(format!("Invalid key=value format at line {}: {}", line_num + 1, line)));
            }

            let key = parts[0].trim();
            let value = parts[1].trim();

            // Validate required fields
            match key {
                "Name" => {
                    if value.is_empty() {
                        return Err(DeskfileError::InvalidFieldValue("Name field cannot be empty".to_string()));
                    }
                    has_name = true;
                }
                "Exec" => {
                    if value.is_empty() {
                        return Err(DeskfileError::InvalidFieldValue("Exec field cannot be empty".to_string()));
                    }
                    has_exec = true;
                }
                "Icon" => {
                    if value.is_empty() {
                        return Err(DeskfileError::InvalidFieldValue("Icon field cannot be empty".to_string()));
                    }
                    has_icon = true;
                }
                "Type" => {
                    if value.is_empty() {
                        return Err(DeskfileError::InvalidFieldValue("Type field cannot be empty".to_string()));
                    }
                    let valid_types = ["Application", "Link", "Directory"];
                    if !valid_types.contains(&value) {
                        return Err(DeskfileError::InvalidFieldValue(format!("Invalid Type value: {}. Must be one of: Application, Link, Directory", value)));
                    }
                    has_type = true;
                }
                "Terminal" => {
                    if value != "true" && value != "false" {
                        return Err(DeskfileError::InvalidFieldValue(format!("Terminal field must be 'true' or 'false', got: {}", value)));
                    }
                }
                "StartupNotify" => {
                    if value != "true" && value != "false" {
                        return Err(DeskfileError::InvalidFieldValue(format!("StartupNotify field must be 'true' or 'false', got: {}", value)));
                    }
                }
                "Categories" => {
                    if value.is_empty() {
                        return Err(DeskfileError::InvalidFieldValue("Categories field cannot be empty if present".to_string()));
                    }
                }
                "Keywords" => {
                    if value.is_empty() {
                        return Err(DeskfileError::InvalidFieldValue("Keywords field cannot be empty if present".to_string()));
                    }
                }
                _ => {
                    // Custom fields are allowed, just check they have values
                    if value.is_empty() {
                        return Err(DeskfileError::InvalidFieldValue(format!("Field {} cannot be empty", key)));
                    }
                }
            }
        }

        // Check required fields
        if !has_name {
            return Err(DeskfileError::MissingField("Name".to_string()));
        }
        if !has_exec {
            return Err(DeskfileError::MissingField("Exec".to_string()));
        }
        if !has_icon {
            return Err(DeskfileError::MissingField("Icon".to_string()));
        }
        if !has_type {
            return Err(DeskfileError::MissingField("Type".to_string()));
        }

        tracing::info!("Desktop file validation passed");
        Ok(())
    }

    pub fn validate_generated_content(&self, name: &str, exec: &str, icon: &str) -> Result<()> {
        tracing::debug!("Validating generated content parameters");
        
        if name.trim().is_empty() {
            return Err(DeskfileError::InvalidFieldValue("Name cannot be empty".to_string()));
        }
        
        if exec.trim().is_empty() {
            return Err(DeskfileError::InvalidFieldValue("Exec cannot be empty".to_string()));
        }
        
        if icon.trim().is_empty() {
            return Err(DeskfileError::InvalidFieldValue("Icon cannot be empty".to_string()));
        }
        
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_valid_desktop_file_content() {
        let content = r#"[Desktop Entry]
Name=Test App
Exec=/usr/bin/testapp
Icon=test-icon
Type=Application
Comment=A test application
Categories=Utility;Test
Keywords=test;app
Terminal=false
StartupNotify=true
"#;

        let validator = DesktopFileValidator::new();
        assert!(validator.validate_content(content).is_ok());
    }

    #[test]
    fn test_missing_required_fields() {
        let content = r#"[Desktop Entry]
Name=Test App
Exec=/usr/bin/testapp
"#;

        let validator = DesktopFileValidator::new();
        let result = validator.validate_content(content);
        assert!(result.is_err());
        assert!(result.unwrap_err().to_string().contains("Missing required field: Icon"));
    }

    #[test]
    fn test_invalid_type_field() {
        let content = r#"[Desktop Entry]
Name=Test App
Exec=/usr/bin/testapp
Icon=test-icon
Type=InvalidType
"#;

        let validator = DesktopFileValidator::new();
        let result = validator.validate_content(content);
        assert!(result.is_err());
        assert!(result.unwrap_err().to_string().contains("Invalid Type value"));
    }

    #[test]
    fn test_invalid_boolean_field() {
        let content = r#"[Desktop Entry]
Name=Test App
Exec=/usr/bin/testapp
Icon=test-icon
Type=Application
Terminal=maybe
"#;

        let validator = DesktopFileValidator::new();
        let result = validator.validate_content(content);
        assert!(result.is_err());
        assert!(result.unwrap_err().to_string().contains("Terminal field must be 'true' or 'false'"));
    }

    #[test]
    fn test_invalid_format() {
        let content = r#"Invalid content
Not a desktop file
"#;

        let validator = DesktopFileValidator::new();
        let result = validator.validate_content(content);
        assert!(result.is_err());
        assert!(result.unwrap_err().to_string().contains("File must start with [Desktop Entry]"));
    }

    #[test]
    fn test_validate_generated_content() {
        let validator = DesktopFileValidator::new();
        
        // Valid content
        assert!(validator.validate_generated_content("Test App", "/usr/bin/testapp", "test-icon").is_ok());
        
        // Empty name
        let result = validator.validate_generated_content("", "/usr/bin/testapp", "test-icon");
        assert!(result.is_err());
        assert!(result.unwrap_err().to_string().contains("Name cannot be empty"));
        
        // Empty exec
        let result = validator.validate_generated_content("Test App", "", "test-icon");
        assert!(result.is_err());
        assert!(result.unwrap_err().to_string().contains("Exec cannot be empty"));
        
        // Empty icon
        let result = validator.validate_generated_content("Test App", "/usr/bin/testapp", "");
        assert!(result.is_err());
        assert!(result.unwrap_err().to_string().contains("Icon cannot be empty"));
    }
}