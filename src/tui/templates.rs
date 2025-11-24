use anyhow::Result;
use crate::generator::DesktopFile;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Template {
    pub name: String,
    pub description: String,
    pub category: String,
    pub desktop_file: TemplateDesktopFile,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TemplateDesktopFile {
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

impl Default for TemplateDesktopFile {
    fn default() -> Self {
        Self {
            name: "New Application".to_string(),
            exec: "/usr/bin/application".to_string(),
            icon: "application".to_string(),
            type_: "Application".to_string(),
            comment: None,
            categories: None,
            keywords: None,
            terminal: false,
            startup_notify: true,
            custom_fields: HashMap::new(),
        }
    }
}

impl Template {
    pub fn new(name: String, description: String, category: String) -> Self {
        Self {
            name,
            description,
            category,
            desktop_file: TemplateDesktopFile::default(),
        }
    }

    pub fn to_desktop_file(&self) -> DesktopFile {
        let mut desktop_file = DesktopFile::new(
            self.desktop_file.name.clone(),
            self.desktop_file.exec.clone(),
            self.desktop_file.icon.clone(),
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

        for (key, value) in &self.desktop_file.custom_fields {
            desktop_file = desktop_file.with_custom_field(key.clone(), value.clone());
        }

        desktop_file
    }

    pub fn from_desktop_file(name: String, description: String, category: String, desktop_file: &DesktopFile) -> Self {
        let template_desktop_file = TemplateDesktopFile {
            name: desktop_file.name.clone(),
            exec: desktop_file.exec.clone(),
            icon: desktop_file.icon.clone(),
            type_: desktop_file.type_.clone(),
            comment: desktop_file.comment.clone(),
            categories: desktop_file.categories.clone(),
            keywords: desktop_file.keywords.clone(),
            terminal: desktop_file.terminal,
            startup_notify: desktop_file.startup_notify,
            custom_fields: desktop_file.custom_fields.clone(),
        };

        Self {
            name,
            description,
            category,
            desktop_file: template_desktop_file,
        }
    }
}

pub struct TemplateManager {
    templates: HashMap<String, Template>,
    user_templates_path: PathBuf,
}

impl TemplateManager {
    pub fn new() -> Result<Self> {
        let user_templates_path = Self::get_user_templates_path()?;
        
        let mut manager = Self {
            templates: HashMap::new(),
            user_templates_path,
        };

        // 加载内置模板
        manager.load_builtin_templates()?;
        
        // 加载用户模板
        manager.load_user_templates()?;

        Ok(manager)
    }

    pub fn get_template(&self, name: &str) -> Option<&Template> {
        self.templates.get(name)
    }

    pub fn get_all_templates(&self) -> Vec<&Template> {
        self.templates.values().collect()
    }

    pub fn get_templates_by_category(&self, category: &str) -> Vec<&Template> {
        self.templates
            .values()
            .filter(|t| t.category == category)
            .collect()
    }

    pub fn get_categories(&self) -> Vec<String> {
        let mut categories: Vec<String> = self.templates
            .values()
            .map(|t| t.category.clone())
            .collect();
        
        categories.sort();
        categories.dedup();
        categories
    }

    pub fn add_template(&mut self, template: Template) -> Result<()> {
        self.templates.insert(template.name.clone(), template.clone());
        self.save_user_templates()?;
        Ok(())
    }

    pub fn remove_template(&mut self, name: &str) -> Result<bool> {
        if self.templates.remove(name).is_some() {
            self.save_user_templates()?;
            Ok(true)
        } else {
            Ok(false)
        }
    }

    pub fn save_as_template(&mut self, name: String, description: String, category: String, desktop_file: &DesktopFile) -> Result<()> {
        let template = Template::from_desktop_file(name, description, category, desktop_file);
        self.add_template(template)
    }

    fn load_builtin_templates(&mut self) -> Result<()> {
        // 开发工具模板
        let mut dev_template = Template::new(
            "Development Tool".to_string(),
            "通用开发工具模板".to_string(),
            "Development".to_string(),
        );
        dev_template.desktop_file.categories = Some(vec!["Development".to_string(), "IDE".to_string()]);
        dev_template.desktop_file.keywords = Some(vec!["development".to_string(), "tool".to_string()]);
        dev_template.desktop_file.terminal = false;
        dev_template.desktop_file.startup_notify = true;
        self.templates.insert("Development Tool".to_string(), dev_template);

        // 文本编辑器模板
        let mut editor_template = Template::new(
            "Text Editor".to_string(),
            "文本编辑器模板".to_string(),
            "Development".to_string(),
        );
        editor_template.desktop_file.categories = Some(vec!["Development".to_string(), "TextEditor".to_string()]);
        editor_template.desktop_file.keywords = Some(vec!["text".to_string(), "editor".to_string(), "code".to_string()]);
        editor_template.desktop_file.terminal = false;
        editor_template.desktop_file.startup_notify = true;
        self.templates.insert("Text Editor".to_string(), editor_template);

        // 终端应用模板
        let mut terminal_template = Template::new(
            "Terminal Application".to_string(),
            "终端应用程序模板".to_string(),
            "System".to_string(),
        );
        terminal_template.desktop_file.categories = Some(vec!["System".to_string(), "TerminalEmulator".to_string()]);
        terminal_template.desktop_file.keywords = Some(vec!["terminal".to_string(), "console".to_string()]);
        terminal_template.desktop_file.terminal = true;
        terminal_template.desktop_file.startup_notify = false;
        self.templates.insert("Terminal Application".to_string(), terminal_template);

        // 游戏模板
        let mut game_template = Template::new(
            "Game".to_string(),
            "游戏应用程序模板".to_string(),
            "Game".to_string(),
        );
        game_template.desktop_file.categories = Some(vec!["Game".to_string(), "ArcadeGame".to_string()]);
        game_template.desktop_file.keywords = Some(vec!["game".to_string(), "entertainment".to_string()]);
        game_template.desktop_file.terminal = false;
        game_template.desktop_file.startup_notify = true;
        self.templates.insert("Game".to_string(), game_template);

        // 办公软件模板
        let mut office_template = Template::new(
            "Office Application".to_string(),
            "办公应用程序模板".to_string(),
            "Office".to_string(),
        );
        office_template.desktop_file.categories = Some(vec!["Office".to_string(), "WordProcessor".to_string()]);
        office_template.desktop_file.keywords = Some(vec!["office".to_string(), "productivity".to_string()]);
        office_template.desktop_file.terminal = false;
        office_template.desktop_file.startup_notify = true;
        self.templates.insert("Office Application".to_string(), office_template);

        // 多媒体应用模板
        let mut media_template = Template::new(
            "Media Application".to_string(),
            "多媒体应用程序模板".to_string(),
            "AudioVideo".to_string(),
        );
        media_template.desktop_file.categories = Some(vec!["AudioVideo".to_string(), "Player".to_string()]);
        media_template.desktop_file.keywords = Some(vec!["media".to_string(), "audio".to_string(), "video".to_string()]);
        media_template.desktop_file.terminal = false;
        media_template.desktop_file.startup_notify = true;
        self.templates.insert("Media Application".to_string(), media_template);

        Ok(())
    }

    fn load_user_templates(&mut self) -> Result<()> {
        if !self.user_templates_path.exists() {
            return Ok(());
        }

        let content = fs::read_to_string(&self.user_templates_path)?;
        let user_templates: HashMap<String, Template> = toml::from_str(&content)?;
        
        for (name, template) in user_templates {
            self.templates.insert(name, template);
        }

        Ok(())
    }

    fn save_user_templates(&self) -> Result<()> {
        // 只保存用户模板（非内置模板）
        let user_templates: HashMap<String, Template> = self.templates
            .iter()
            .filter(|(name, _)| !Self::is_builtin_template(name))
            .map(|(name, template)| (name.clone(), template.clone()))
            .collect();

        if !user_templates.is_empty() {
            // 确保目录存在
            if let Some(parent) = self.user_templates_path.parent() {
                fs::create_dir_all(parent)?;
            }

            let content = toml::to_string_pretty(&user_templates)?;
            fs::write(&self.user_templates_path, content)?;
            
            tracing::info!("User templates saved to: {:?}", self.user_templates_path);
        }

        Ok(())
    }

    fn get_user_templates_path() -> Result<PathBuf> {
        let data_dir = crate::tui::config::TuiConfig::get_data_dir()?;
        Ok(data_dir.join("user_templates.toml"))
    }

    fn is_builtin_template(name: &str) -> bool {
        matches!(name, 
            "Development Tool" | 
            "Text Editor" | 
            "Terminal Application" | 
            "Game" | 
            "Office Application" | 
            "Media Application"
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn test_template_creation() {
        let template = Template::new(
            "Test Template".to_string(),
            "Test description".to_string(),
            "Test category".to_string(),
        );

        assert_eq!(template.name, "Test Template");
        assert_eq!(template.description, "Test description");
        assert_eq!(template.category, "Test category");
    }

    #[test]
    fn test_template_to_desktop_file() {
        let mut template = Template::new(
            "Test App".to_string(),
            "Test application".to_string(),
            "Test".to_string(),
        );
        
        template.desktop_file.name = "My App".to_string();
        template.desktop_file.exec = "/usr/bin/myapp".to_string();
        template.desktop_file.icon = "myapp".to_string();
        template.desktop_file.comment = Some("My test application".to_string());
        template.desktop_file.categories = Some(vec!["Test".to_string()]);

        let desktop_file = template.to_desktop_file();
        
        assert_eq!(desktop_file.name, "My App");
        assert_eq!(desktop_file.exec, "/usr/bin/myapp");
        assert_eq!(desktop_file.icon, "myapp");
        assert_eq!(desktop_file.comment, Some("My test application".to_string()));
        assert_eq!(desktop_file.categories, Some(vec!["Test".to_string()]));
    }

    #[test]
    fn test_builtin_template_detection() {
        assert!(TemplateManager::is_builtin_template("Development Tool"));
        assert!(TemplateManager::is_builtin_template("Text Editor"));
        assert!(!TemplateManager::is_builtin_template("My Custom Template"));
    }

    #[test]
    fn test_template_manager_categories() {
        let temp_dir = TempDir::new().unwrap();
        unsafe {
            std::env::set_var("HOME", temp_dir.path());
        }
        
        let manager = TemplateManager::new().unwrap();
        let categories = manager.get_categories();
        
        assert!(categories.contains(&"Development".to_string()));
        assert!(categories.contains(&"System".to_string()));
        assert!(categories.contains(&"Game".to_string()));
    }
}