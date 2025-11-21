use crate::error::{DeskfileError, Result};
use std::collections::HashMap;
use std::fs;
use std::path::Path;

#[derive(Debug, Clone)]
pub struct DesktopFile {
    pub name: String,
    pub exec: String,
    pub icon: String,
    pub type_: String,
    pub comment: Option<String>,
    pub categories: Option<Vec<String>>,
    pub keywords: Option<Vec<String>>,
    pub terminal: bool,
    pub startup_notify: bool,
    pub custom_fields: HashMap<String, String>,
}

impl DesktopFile {
    pub fn new(name: String, exec: String, icon: String) -> Self {
        Self {
            name,
            exec,
            icon,
            type_: "Application".to_string(),
            comment: None,
            categories: None,
            keywords: None,
            terminal: false,
            startup_notify: true,
            custom_fields: HashMap::new(),
        }
    }

    pub fn with_type(mut self, type_: String) -> Self {
        self.type_ = type_;
        self
    }

    pub fn with_comment(mut self, comment: String) -> Self {
        self.comment = Some(comment);
        self
    }

    pub fn with_categories(mut self, categories: Vec<String>) -> Self {
        self.categories = Some(categories);
        self
    }

    pub fn with_keywords(mut self, keywords: Vec<String>) -> Self {
        self.keywords = Some(keywords);
        self
    }

    pub fn with_terminal(mut self, terminal: bool) -> Self {
        self.terminal = terminal;
        self
    }

    pub fn with_startup_notify(mut self, startup_notify: bool) -> Self {
        self.startup_notify = startup_notify;
        self
    }

    pub fn with_custom_field(mut self, key: String, value: String) -> Self {
        self.custom_fields.insert(key, value);
        self
    }

    pub fn to_content(&self) -> String {
        let mut content = String::new();
        content.push_str("[Desktop Entry]\n");
        content.push_str(&format!("Name={}\n", self.name));
        content.push_str(&format!("Exec={}\n", self.exec));
        content.push_str(&format!("Icon={}\n", self.icon));
        content.push_str(&format!("Type={}\n", self.type_));
        
        if let Some(comment) = &self.comment {
            content.push_str(&format!("Comment={}\n", comment));
        }
        
        if let Some(categories) = &self.categories {
            content.push_str(&format!("Categories={}\n", categories.join(";")));
        }
        
        if let Some(keywords) = &self.keywords {
            content.push_str(&format!("Keywords={}\n", keywords.join(";")));
        }
        
        content.push_str(&format!("Terminal={}\n", if self.terminal { "true" } else { "false" }));
        content.push_str(&format!("StartupNotify={}\n", if self.startup_notify { "true" } else { "false" }));
        
        for (key, value) in &self.custom_fields {
            content.push_str(&format!("{}={}\n", key, value));
        }
        
        content
    }

    pub fn save_to_file(&self, path: &Path) -> Result<()> {
        let content = self.to_content();
        fs::write(path, content).map_err(|e| DeskfileError::IoError(e))?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    #[test]
    fn test_desktop_file_creation() {
        let desktop_file = DesktopFile::new(
            "Test App".to_string(),
            "/usr/bin/testapp".to_string(),
            "test-icon".to_string(),
        );

        assert_eq!(desktop_file.name, "Test App");
        assert_eq!(desktop_file.exec, "/usr/bin/testapp");
        assert_eq!(desktop_file.icon, "test-icon");
        assert_eq!(desktop_file.type_, "Application");
        assert!(!desktop_file.terminal);
        assert!(desktop_file.startup_notify);
    }

    #[test]
    fn test_desktop_file_with_options() {
        let desktop_file = DesktopFile::new(
            "Test App".to_string(),
            "/usr/bin/testapp".to_string(),
            "test-icon".to_string(),
        )
        .with_comment("A test application".to_string())
        .with_categories(vec!["Utility".to_string(), "Test".to_string()])
        .with_keywords(vec!["test".to_string(), "app".to_string()])
        .with_terminal(true)
        .with_startup_notify(false);

        assert_eq!(desktop_file.comment, Some("A test application".to_string()));
        assert_eq!(desktop_file.categories, Some(vec!["Utility".to_string(), "Test".to_string()]));
        assert_eq!(desktop_file.keywords, Some(vec!["test".to_string(), "app".to_string()]));
        assert!(desktop_file.terminal);
        assert!(!desktop_file.startup_notify);
    }

    #[test]
    fn test_desktop_file_to_content() {
        let desktop_file = DesktopFile::new(
            "Test App".to_string(),
            "/usr/bin/testapp".to_string(),
            "test-icon".to_string(),
        )
        .with_comment("A test application".to_string())
        .with_categories(vec!["Utility".to_string(), "Test".to_string()]);

        let content = desktop_file.to_content();
        
        assert!(content.contains("[Desktop Entry]"));
        assert!(content.contains("Name=Test App"));
        assert!(content.contains("Exec=/usr/bin/testapp"));
        assert!(content.contains("Icon=test-icon"));
        assert!(content.contains("Type=Application"));
        assert!(content.contains("Comment=A test application"));
        assert!(content.contains("Categories=Utility;Test"));
        assert!(content.contains("Terminal=false"));
        assert!(content.contains("StartupNotify=true"));
    }

    #[test]
    fn test_custom_fields() {
        let mut desktop_file = DesktopFile::new(
            "Test App".to_string(),
            "/usr/bin/testapp".to_string(),
            "test-icon".to_string(),
        );
        
        desktop_file.custom_fields.insert("X-GNOME-FullName".to_string(), "Test Application".to_string());
        desktop_file.custom_fields.insert("X-KDE-StartupNotify".to_string(), "false".to_string());

        let content = desktop_file.to_content();
        assert!(content.contains("X-GNOME-FullName=Test Application"));
        assert!(content.contains("X-KDE-StartupNotify=false"));
    }
}

pub struct DesktopFileGenerator;

impl DesktopFileGenerator {
    pub fn new() -> Self {
        Self
    }

    pub fn generate(&self, desktop_file: &DesktopFile, output_path: &Path) -> Result<()> {
        tracing::info!("Generating .desktop file at: {:?}", output_path);
        
        // Ensure parent directory exists
        if let Some(parent) = output_path.parent() {
            if !parent.exists() {
                fs::create_dir_all(parent).map_err(|e| DeskfileError::IoError(e))?;
            }
        }
        
        desktop_file.save_to_file(output_path)?;
        tracing::info!("Successfully generated .desktop file");
        Ok(())
    }
}