use anyhow::Result;
use directories::ProjectDirs;
use ratatui::style::Color;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TuiConfig {
    pub theme: ThemeConfig,
    pub behavior: BehaviorConfig,
    pub paths: PathConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ThemeConfig {
    pub primary_color: String,
    pub secondary_color: String,
    pub accent_color: String,
    pub background_color: String,
    pub text_color: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BehaviorConfig {
    pub auto_save_draft: bool,
    pub auto_save_interval: u64, // seconds
    pub show_help_on_startup: bool,
    pub confirm_before_save: bool,
    pub validate_on_save: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PathConfig {
    pub last_used_directory: Option<PathBuf>,
    pub default_output_directory: Option<PathBuf>,
    pub favorite_directories: Vec<PathBuf>,
    pub template_directory: Option<PathBuf>,
}

impl Default for TuiConfig {
    fn default() -> Self {
        Self {
            theme: ThemeConfig::default(),
            behavior: BehaviorConfig::default(),
            paths: PathConfig::default(),
        }
    }
}

impl Default for ThemeConfig {
    fn default() -> Self {
        Self {
            primary_color: "cyan".to_string(),
            secondary_color: "blue".to_string(),
            accent_color: "yellow".to_string(),
            background_color: "black".to_string(),
            text_color: "white".to_string(),
        }
    }
}

impl Default for BehaviorConfig {
    fn default() -> Self {
        Self {
            auto_save_draft: true,
            auto_save_interval: 300, // 5 minutes
            show_help_on_startup: true,
            confirm_before_save: true,
            validate_on_save: true,
        }
    }
}

impl Default for PathConfig {
    fn default() -> Self {
        Self {
            last_used_directory: None,
            default_output_directory: None,
            favorite_directories: Vec::new(),
            template_directory: None,
        }
    }
}

impl TuiConfig {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn load() -> Result<Self> {
        let config_path = Self::get_config_path()?;
        
        if config_path.exists() {
            let content = fs::read_to_string(&config_path)?;
            let config: TuiConfig = toml::from_str(&content)?;
            Ok(config)
        } else {
            Ok(Self::default())
        }
    }

    pub fn save(&self) -> Result<()> {
        let config_path = Self::get_config_path()?;
        
        // 确保配置目录存在
        if let Some(parent) = config_path.parent() {
            fs::create_dir_all(parent)?;
        }

        let content = toml::to_string_pretty(self)?;
        fs::write(&config_path, content)?;
        
        tracing::info!("Configuration saved to: {:?}", config_path);
        Ok(())
    }

    pub fn get_config_path() -> Result<PathBuf> {
        let project_dirs = ProjectDirs::from("com", "deskfile", "deskfile-tui")
            .ok_or_else(|| anyhow::anyhow!("Unable to determine config directory"))?;
        
        Ok(project_dirs.config_dir().join("config.toml"))
    }

    pub fn get_data_dir() -> Result<PathBuf> {
        let project_dirs = ProjectDirs::from("com", "deskfile", "deskfile-tui")
            .ok_or_else(|| anyhow::anyhow!("Unable to determine data directory"))?;
        
        Ok(project_dirs.data_dir().to_path_buf())
    }

    pub fn get_cache_dir() -> Result<PathBuf> {
        let project_dirs = ProjectDirs::from("com", "deskfile", "deskfile-tui")
            .ok_or_else(|| anyhow::anyhow!("Unable to determine cache directory"))?;
        
        Ok(project_dirs.cache_dir().to_path_buf())
    }

    // 主题相关方法
    pub fn get_primary_color(&self) -> Color {
        Self::parse_color(&self.theme.primary_color).unwrap_or(Color::Cyan)
    }

    pub fn get_secondary_color(&self) -> Color {
        Self::parse_color(&self.theme.secondary_color).unwrap_or(Color::Blue)
    }

    pub fn get_accent_color(&self) -> Color {
        Self::parse_color(&self.theme.accent_color).unwrap_or(Color::Yellow)
    }

    pub fn get_background_color(&self) -> Color {
        Self::parse_color(&self.theme.background_color).unwrap_or(Color::Black)
    }

    pub fn get_text_color(&self) -> Color {
        Self::parse_color(&self.theme.text_color).unwrap_or(Color::White)
    }

    fn parse_color(color_str: &str) -> Option<Color> {
        match color_str.to_lowercase().as_str() {
            "black" => Some(Color::Black),
            "red" => Some(Color::Red),
            "green" => Some(Color::Green),
            "yellow" => Some(Color::Yellow),
            "blue" => Some(Color::Blue),
            "magenta" => Some(Color::Magenta),
            "cyan" => Some(Color::Cyan),
            "gray" | "grey" => Some(Color::Gray),
            "darkgray" | "darkgrey" => Some(Color::DarkGray),
            "lightred" => Some(Color::LightRed),
            "lightgreen" => Some(Color::LightGreen),
            "lightyellow" => Some(Color::LightYellow),
            "lightblue" => Some(Color::LightBlue),
            "lightmagenta" => Some(Color::LightMagenta),
            "lightcyan" => Some(Color::LightCyan),
            "white" => Some(Color::White),
            _ => None,
        }
    }

    // 行为相关方法
    pub fn should_auto_save(&self) -> bool {
        self.behavior.auto_save_draft
    }

    pub fn get_auto_save_interval(&self) -> std::time::Duration {
        std::time::Duration::from_secs(self.behavior.auto_save_interval)
    }

    pub fn should_show_help_on_startup(&self) -> bool {
        self.behavior.show_help_on_startup
    }

    pub fn should_confirm_before_save(&self) -> bool {
        self.behavior.confirm_before_save
    }

    pub fn should_validate_on_save(&self) -> bool {
        self.behavior.validate_on_save
    }

    // 路径相关方法
    pub fn get_last_used_directory(&self) -> Option<&PathBuf> {
        self.paths.last_used_directory.as_ref()
    }

    pub fn set_last_used_directory(&mut self, path: PathBuf) {
        self.paths.last_used_directory = Some(path);
    }

    pub fn get_default_output_directory(&self) -> Option<&PathBuf> {
        self.paths.default_output_directory.as_ref()
    }

    pub fn set_default_output_directory(&mut self, path: PathBuf) {
        self.paths.default_output_directory = Some(path);
    }

    pub fn get_favorite_directories(&self) -> &[PathBuf] {
        &self.paths.favorite_directories
    }

    pub fn add_favorite_directory(&mut self, path: PathBuf) {
        if !self.paths.favorite_directories.contains(&path) {
            self.paths.favorite_directories.push(path);
        }
    }

    pub fn remove_favorite_directory(&mut self, path: &Path) {
        self.paths.favorite_directories.retain(|p| p != path);
    }

    pub fn get_template_directory(&self) -> Option<&PathBuf> {
        self.paths.template_directory.as_ref()
    }

    pub fn set_template_directory(&mut self, path: PathBuf) {
        self.paths.template_directory = Some(path);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn test_config_default() {
        let config = TuiConfig::default();
        assert_eq!(config.theme.primary_color, "cyan");
        assert!(config.behavior.auto_save_draft);
        assert_eq!(config.behavior.auto_save_interval, 300);
    }

    #[test]
    fn test_color_parsing() {
        assert_eq!(TuiConfig::parse_color("cyan"), Some(Color::Cyan));
        assert_eq!(TuiConfig::parse_color("YELLOW"), Some(Color::Yellow));
        assert_eq!(TuiConfig::parse_color("invalid"), None);
    }

    #[test]
    fn test_favorite_directories() {
        let mut config = TuiConfig::default();
        let path1 = PathBuf::from("/test/path1");
        let path2 = PathBuf::from("/test/path2");

        config.add_favorite_directory(path1.clone());
        config.add_favorite_directory(path2.clone());
        assert_eq!(config.get_favorite_directories().len(), 2);

        config.remove_favorite_directory(&path1);
        assert_eq!(config.get_favorite_directories().len(), 1);
        assert_eq!(config.get_favorite_directories()[0], path2);
    }

    #[test]
    fn test_config_save_load() {
        let temp_dir = TempDir::new().unwrap();
        let config_path = temp_dir.path().join("test_config.toml");
        
        let mut config = TuiConfig::default();
        config.theme.primary_color = "red".to_string();
        config.behavior.auto_save_interval = 600;
        
        // 保存配置
        let content = toml::to_string_pretty(&config).unwrap();
        fs::write(&config_path, content).unwrap();
        
        // 加载配置
        let loaded_content = fs::read_to_string(&config_path).unwrap();
        let loaded_config: TuiConfig = toml::from_str(&loaded_content).unwrap();
        
        assert_eq!(loaded_config.theme.primary_color, "red");
        assert_eq!(loaded_config.behavior.auto_save_interval, 600);
    }
}