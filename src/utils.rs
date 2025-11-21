use crate::error::{DeskfileError, Result};
use std::collections::HashMap;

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
}