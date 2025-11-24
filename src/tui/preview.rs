use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph, Wrap},
    Frame,
};

use super::app::App;

pub fn draw_preview(frame: &mut Frame, app: &mut App) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .margin(1)
        .constraints([
            Constraint::Length(3),
            Constraint::Min(0),
            Constraint::Length(6),
            Constraint::Length(3),
        ])
        .split(frame.size());

    // 标题
    let title = Paragraph::new("文件预览")
        .style(Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD))
        .alignment(Alignment::Center)
        .block(Block::default().borders(Borders::BOTTOM));
    frame.render_widget(title, chunks[0]);

    // 预览内容
    draw_preview_content(frame, app, chunks[1]);

    // 保存路径信息
    let output_path = app.output_path.as_ref()
        .map(|p| p.to_string_lossy().to_string())
        .unwrap_or_else(|| format!("{}.desktop", app.desktop_file.name));
    
    let path_info = Paragraph::new(format!("保存路径: {}", output_path))
        .style(Style::default().fg(Color::Yellow))
        .alignment(Alignment::Center);
    frame.render_widget(path_info, chunks[2]);

    // 按钮区域
    draw_preview_buttons(frame, app, chunks[3]);
}

fn draw_preview_content(frame: &mut Frame, app: &mut App, area: Rect) {
    let block = Block::default()
        .title("即将生成以下 .desktop 文件内容：")
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::White));

    let inner_area = block.inner(area);
    frame.render_widget(block, area);

    // 生成 .desktop 文件内容
    let content = generate_desktop_content(app);
    
    let content_lines: Vec<Line> = content
        .lines()
        .map(|line| Line::from(Span::styled(line, Style::default().fg(Color::White))))
        .collect();

    let content_widget = Paragraph::new(content_lines)
        .block(Block::default().borders(Borders::NONE))
        .style(Style::default().fg(Color::White))
        .wrap(ratatui::widgets::Wrap { trim: true });

    frame.render_widget(content_widget, inner_area);
}

fn generate_desktop_content(app: &App) -> String {
    let mut content = String::new();
    content.push_str("[Desktop Entry]\n");
    content.push_str(&format!("Name={}\n", app.desktop_file.name));
    content.push_str(&format!("Exec={}\n", app.desktop_file.exec));
    content.push_str(&format!("Icon={}\n", app.desktop_file.icon));
    content.push_str(&format!("Type={}\n", app.desktop_file.type_));
    
    if let Some(ref comment) = app.desktop_file.comment {
        content.push_str(&format!("Comment={}\n", comment));
    }
    
    if let Some(ref categories) = app.desktop_file.categories {
        let categories_str = categories.join(";");
        if !categories_str.is_empty() {
            content.push_str(&format!("Categories={};\n", categories_str));
        }
    }
    
    if let Some(ref keywords) = app.desktop_file.keywords {
        let keywords_str = keywords.join(";");
        if !keywords_str.is_empty() {
            content.push_str(&format!("Keywords={}\n", keywords_str));
        }
    }
    
    content.push_str(&format!("Terminal={}\n", if app.desktop_file.terminal { "true" } else { "false" }));
    content.push_str(&format!("StartupNotify={}\n", if app.desktop_file.startup_notify { "true" } else { "false" }));
    
    // 添加自定义字段
    for (key, value) in &app.desktop_file.custom_fields {
        if !value.is_empty() {
            content.push_str(&format!("{}={}\n", key, value));
        }
    }
    
    content
}

fn draw_preview_buttons(frame: &mut Frame, app: &mut App, area: Rect) {
    let buttons = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage(25),
            Constraint::Percentage(25),
            Constraint::Percentage(25),
            Constraint::Percentage(25),
        ])
        .split(area);

    let button_style = |selected: bool| -> Style {
        if selected {
            Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD).bg(Color::DarkGray)
        } else {
            Style::default().fg(Color::White)
        }
    };

    // 上一步按钮
    let prev_button = Paragraph::new("上一步")
        .style(button_style(false))
        .alignment(Alignment::Center)
        .block(Block::default().borders(Borders::ALL));
    frame.render_widget(prev_button, buttons[0]);

    // 保存按钮
    let save_button = Paragraph::new("保存")
        .style(if app.saved {
            Style::default().fg(Color::Green).add_modifier(Modifier::BOLD)
        } else {
            button_style(false)
        })
        .alignment(Alignment::Center)
        .block(Block::default().borders(Borders::ALL));
    frame.render_widget(save_button, buttons[1]);

    // 编辑按钮
    let edit_button = Paragraph::new("编辑")
        .style(button_style(false))
        .alignment(Alignment::Center)
        .block(Block::default().borders(Borders::ALL));
    frame.render_widget(edit_button, buttons[2]);

    // 取消按钮
    let cancel_button = Paragraph::new("取消")
        .style(button_style(false))
        .alignment(Alignment::Center)
        .block(Block::default().borders(Borders::ALL));
    frame.render_widget(cancel_button, buttons[3]);
}