use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Clear, List, ListItem, Paragraph},
    Frame,
};
use std::path::{Path, PathBuf};
use std::fs;

#[derive(Debug, Clone)]
pub struct FileBrowser {
    pub current_path: PathBuf,
    pub selected_index: usize,
    pub files: Vec<FileEntry>,
    pub focused: bool,
}

#[derive(Debug, Clone)]
pub struct FileEntry {
    pub name: String,
    pub path: PathBuf,
    pub is_dir: bool,
    pub is_executable: bool,
    pub is_image: bool,
}

impl FileEntry {
    pub fn from_path(path: &Path) -> Option<Self> {
        let metadata = fs::metadata(path).ok()?;
        let is_dir = metadata.is_dir();
        
        // 处理特殊路径情况
        let name = if path == Path::new(".") {
            ".".to_string()
        } else if path == Path::new("..") {
            "..".to_string()
        } else {
            path.file_name()?.to_string_lossy().to_string()
        };
        
        let is_executable = !is_dir && is_executable_file(&name);
        let is_image = !is_dir && is_image_file(&name);

        Some(FileEntry {
            name,
            path: path.to_path_buf(),
            is_dir,
            is_executable,
            is_image,
        })
    }

    pub fn get_icon(&self) -> &'static str {
        if self.is_dir {
            "📁"
        } else if self.is_executable {
            "⚙️"
        } else if self.is_image {
            "🖼️"
        } else {
            "📄"
        }
    }
}

fn is_image_file(name: &str) -> bool {
    let extensions = [".png", ".jpg", ".jpeg", ".gif", ".svg", ".ico", ".xpm"];
    let name_lower = name.to_lowercase();
    extensions.iter().any(|ext| name_lower.ends_with(ext))
}

fn is_executable_file(name: &str) -> bool {
    // 简单的可执行文件检测，基于文件扩展名
    let executable_extensions = [".exe", ".sh", ".bin", ".app", ".deb", ".rpm"];
    let name_lower = name.to_lowercase();
    executable_extensions.iter().any(|ext| name_lower.ends_with(ext)) ||
    !name.contains('.') // 没有扩展名的文件通常也是可执行的
}

impl FileBrowser {
    pub fn new(start_path: PathBuf) -> Self {
        let mut browser = Self {
            current_path: start_path,
            selected_index: 0,
            files: Vec::new(),
            focused: false,
        };
        browser.refresh_files();
        browser
    }

    pub fn set_focus(&mut self, focused: bool) {
        self.focused = focused;
    }

    pub fn refresh_files(&mut self) {
        self.files.clear();
        
        // 添加上级目录
        if let Some(parent) = self.current_path.parent() {
            if let Some(parent_entry) = FileEntry::from_path(parent) {
                let mut parent_entry = parent_entry;
                parent_entry.name = "..".to_string();
                self.files.push(parent_entry);
            }
        }

        // 读取当前目录的文件
        if let Ok(entries) = fs::read_dir(&self.current_path) {
            let mut file_entries: Vec<FileEntry> = entries
                .filter_map(|entry| entry.ok())
                .filter_map(|entry| FileEntry::from_path(&entry.path()))
                .collect();

            // 排序：目录在前，然后按名称排序
            file_entries.sort_by(|a, b| {
                match (a.is_dir, b.is_dir) {
                    (true, false) => std::cmp::Ordering::Less,
                    (false, true) => std::cmp::Ordering::Greater,
                    _ => a.name.cmp(&b.name),
                }
            });

            self.files.extend(file_entries);
        }

        // 确保选中索引有效
        if self.selected_index >= self.files.len() && !self.files.is_empty() {
            self.selected_index = self.files.len() - 1;
        }
    }

    pub fn navigate_up(&mut self) {
        if self.selected_index > 0 {
            self.selected_index -= 1;
        } else if !self.files.is_empty() {
            self.selected_index = self.files.len() - 1;
        }
    }

    pub fn navigate_down(&mut self) {
        if !self.files.is_empty() {
            self.selected_index = (self.selected_index + 1) % self.files.len();
        }
    }

    pub fn enter_selected(&mut self) -> Option<PathBuf> {
        if let Some(entry) = self.files.get(self.selected_index) {
            if entry.is_dir {
                self.current_path = entry.path.clone();
                self.selected_index = 0;
                self.refresh_files();
                None
            } else {
                Some(entry.path.clone())
            }
        } else {
            None
        }
    }

    pub fn get_selected_path(&self) -> Option<&Path> {
        self.files.get(self.selected_index).map(|entry| entry.path.as_path())
    }

    pub fn render(&self, frame: &mut Frame, area: Rect) {
        let block = Block::default()
            .title("文件浏览器")
            .borders(Borders::ALL)
            .border_style(if self.focused {
                Style::default().fg(Color::Yellow)
            } else {
                Style::default().fg(Color::White)
            });

        let inner_area = block.inner(area);
        frame.render_widget(block, area);

        // 分割区域：路径显示和文件列表
        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Length(3),  // 当前路径
                Constraint::Min(0),     // 文件列表
            ])
            .split(inner_area);

        // 显示当前路径
        let path_text = format!("当前路径: {}", self.current_path.display());
        let path_widget = Paragraph::new(path_text.as_str())
            .style(Style::default().fg(Color::Cyan))
            .block(Block::default().borders(Borders::BOTTOM));
        frame.render_widget(path_widget, chunks[0]);

        // 文件列表
        if self.files.is_empty() {
            let empty_widget = Paragraph::new("目录为空")
                .style(Style::default().fg(Color::DarkGray))
                .alignment(Alignment::Center);
            frame.render_widget(empty_widget, chunks[1]);
        } else {
            let items: Vec<ListItem> = self.files
                .iter()
                .enumerate()
                .map(|(i, entry)| {
                    let icon = entry.get_icon();
                    let name = &entry.name;
                    let style = if i == self.selected_index {
                        Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)
                    } else if entry.is_dir {
                        Style::default().fg(Color::Blue)
                    } else if entry.is_executable {
                        Style::default().fg(Color::Green)
                    } else if entry.is_image {
                        Style::default().fg(Color::Magenta)
                    } else {
                        Style::default().fg(Color::White)
                    };

                    let text = format!("{} {}", icon, name);
                    ListItem::new(Line::from(Span::styled(text, style)))
                })
                .collect();

            let list = List::new(items)
                .block(Block::default().borders(Borders::NONE));
            frame.render_widget(list, chunks[1]);
        }
    }

    pub fn render_help(&self, frame: &mut Frame) {
        let help_text = vec![
            Line::from("文件浏览器帮助"),
            Line::from(""),
            Line::from("键盘操作："),
            Line::from("  ↑↓     - 在文件间移动"),
            Line::from("  Enter  - 进入目录或选择文件"),
            Line::from("  Esc    - 返回"),
            Line::from(""),
            Line::from("图标说明："),
            Line::from("  📁 - 文件夹"),
            Line::from("  📄 - 普通文件"),
            Line::from("  ⚙️  - 可执行文件"),
            Line::from("  🖼️  - 图片文件"),
            Line::from(""),
            Line::from("按任意键关闭帮助..."),
        ];

        let help_widget = Paragraph::new(help_text)
            .block(
                Block::default()
                    .title("帮助")
                    .borders(Borders::ALL)
                    .border_style(Style::default().fg(Color::Yellow)),
            )
            .style(Style::default().fg(Color::White))
            .alignment(Alignment::Left);

        let area = centered_rect(60, 70, frame.size());
        frame.render_widget(Clear, area);
        frame.render_widget(help_widget, area);
    }
}

/// 计算居中的矩形区域
fn centered_rect(percent_x: u16, percent_y: u16, r: Rect) -> Rect {
    let popup_layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage((100 - percent_y) / 2),
            Constraint::Percentage(percent_y),
            Constraint::Percentage((100 - percent_y) / 2),
        ])
        .split(r);

    Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage((100 - percent_x) / 2),
            Constraint::Percentage(percent_x),
            Constraint::Percentage((100 - percent_x) / 2),
        ])
        .split(popup_layout[1])[1]
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::TempDir;

    #[test]
    fn test_file_entry_creation() {
        let temp_dir = TempDir::new().unwrap();
        let file_path = temp_dir.path().join("test.txt");
        fs::write(&file_path, "test content").unwrap();

        let entry = FileEntry::from_path(&file_path).unwrap();
        assert_eq!(entry.name, "test.txt");
        assert!(!entry.is_dir);
        assert!(!entry.is_executable);
        assert!(!entry.is_image);
        assert_eq!(entry.get_icon(), "📄");
    }

    #[test]
    fn test_image_file_detection() {
        assert!(is_image_file("test.png"));
        assert!(is_image_file("test.jpg"));
        assert!(is_image_file("test.JPEG"));
        assert!(!is_image_file("test.txt"));
        assert!(!is_image_file("test.exe"));
    }

    #[test]
    fn test_file_entry_icons() {
        let mut entry = FileEntry {
            name: "test".to_string(),
            path: PathBuf::from("test"),
            is_dir: true,
            is_executable: false,
            is_image: false,
        };
        assert_eq!(entry.get_icon(), "📁");

        entry.is_dir = false;
        entry.is_executable = true;
        assert_eq!(entry.get_icon(), "⚙️");

        entry.is_executable = false;
        entry.is_image = true;
        assert_eq!(entry.get_icon(), "🖼️");

        entry.is_image = false;
        assert_eq!(entry.get_icon(), "📄");
    }
}