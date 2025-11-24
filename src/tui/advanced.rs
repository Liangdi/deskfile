use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph, Wrap},
    Frame,
};

use super::app::App;

pub fn draw_advanced(frame: &mut Frame, app: &mut App) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .margin(1)
        .constraints([
            Constraint::Length(3),
            Constraint::Min(0),
            Constraint::Length(3),
        ])
        .split(frame.size());

    // 标题
    let title = Paragraph::new("高级选项设置")
        .style(Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD))
        .alignment(Alignment::Center)
        .block(Block::default().borders(Borders::BOTTOM));
    frame.render_widget(title, chunks[0]);

    // 高级选项内容
    let advanced_chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(14), // 分类和关键词区域
            Constraint::Length(4),  // 按钮区域
        ])
        .split(chunks[1]);

    draw_categories_and_keywords(frame, app, advanced_chunks[0]);
    draw_advanced_buttons(frame, app, advanced_chunks[1]);

    // 底部提示
    let help_text = "Tab: 切换字段  Enter: 确认  Esc: 返回表单  Ctrl+S: 保存";
    let help = Paragraph::new(help_text)
        .style(Style::default().fg(Color::Gray))
        .alignment(Alignment::Center);
    frame.render_widget(help, chunks[2]);
}

fn draw_categories_and_keywords(frame: &mut Frame, app: &mut App, area: Rect) {
    let block = Block::default()
        .title("分类和关键词")
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::White));

    let inner_area = block.inner(area);
    frame.render_widget(block, area);

    let fields = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(2), // 主分类
            Constraint::Length(2), // 附加分类
            Constraint::Length(2), // 关键词
            Constraint::Length(2), // 启动选项标题
            Constraint::Length(2), // 在终端运行
            Constraint::Length(2), // 启动通知
            Constraint::Length(2), // 工作目录
            Constraint::Length(2), // MIME 类型
        ])
        .split(inner_area);

    // 主分类
    let main_cat_style = if app.advanced_field_index == 0 {
        Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)
    } else {
        Style::default().fg(Color::White)
    };
    let main_cat_label = Paragraph::new("主分类:")
        .style(main_cat_style);
    frame.render_widget(main_cat_label, fields[0]);

    let main_cat_text = app.desktop_file.categories.as_ref()
        .and_then(|cats| cats.first())
        .map(|s| s.as_str())
        .unwrap_or("");
    let main_cat_input = Paragraph::new(main_cat_text)
        .style(if app.advanced_field_index == 0 {
            Style::default().fg(Color::Yellow).bg(Color::DarkGray)
        } else {
            Style::default().fg(Color::White)
        })
        .block(Block::default().borders(Borders::ALL));
    
    let main_cat_input_area = Rect {
        x: fields[0].x + 10,
        y: fields[0].y,
        width: fields[0].width - 13, // 为 ▼ 按钮留出空间
        height: fields[0].height,
    };
    frame.render_widget(main_cat_input, main_cat_input_area);

    // ▼ 下拉按钮
    let dropdown_button = Paragraph::new("▼")
        .style(Style::default().fg(Color::Cyan))
        .alignment(Alignment::Center);
    let dropdown_button_area = Rect {
        x: main_cat_input_area.x + main_cat_input_area.width + 1,
        y: main_cat_input_area.y,
        width: 3,
        height: main_cat_input_area.height,
    };
    frame.render_widget(dropdown_button, dropdown_button_area);

    // 附加分类
    let add_cat_style = if app.advanced_field_index == 1 {
        Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)
    } else {
        Style::default().fg(Color::White)
    };
    let add_cat_label = Paragraph::new("附加分类:")
        .style(add_cat_style);
    frame.render_widget(add_cat_label, fields[1]);

    let add_cat_text = if let Some(ref categories) = app.desktop_file.categories {
        if categories.len() > 1 {
            categories[1..].join(",")
        } else {
            String::new()
        }
    } else {
        String::new()
    };
    let add_cat_input = Paragraph::new(add_cat_text.as_str())
        .style(if app.advanced_field_index == 1 {
            Style::default().fg(Color::Yellow).bg(Color::DarkGray)
        } else {
            Style::default().fg(Color::White)
        })
        .block(Block::default().borders(Borders::ALL));
    
    let add_cat_input_area = Rect {
        x: fields[1].x + 10,
        y: fields[1].y,
        width: fields[1].width - 10,
        height: fields[1].height,
    };
    frame.render_widget(add_cat_input, add_cat_input_area);

    // 关键词
    let keywords_style = if app.advanced_field_index == 2 {
        Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)
    } else {
        Style::default().fg(Color::White)
    };
    let keywords_label = Paragraph::new("关键词:")
        .style(keywords_style);
    frame.render_widget(keywords_label, fields[2]);

    let keywords_text = if let Some(ref keywords) = app.desktop_file.keywords {
        keywords.join(",")
    } else {
        String::new()
    };
    let keywords_input = Paragraph::new(keywords_text.as_str())
        .style(if app.advanced_field_index == 2 {
            Style::default().fg(Color::Yellow).bg(Color::DarkGray)
        } else {
            Style::default().fg(Color::White)
        })
        .block(Block::default().borders(Borders::ALL));
    
    let keywords_input_area = Rect {
        x: fields[2].x + 10,
        y: fields[2].y,
        width: fields[2].width - 10,
        height: fields[2].height,
    };
    frame.render_widget(keywords_input, keywords_input_area);

    // 启动选项标题
    let startup_title = Paragraph::new("启动选项")
        .style(Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD));
    frame.render_widget(startup_title, fields[3]);

    // 在终端运行
    let terminal_style = if app.advanced_field_index == 3 {
        Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)
    } else {
        Style::default().fg(Color::White)
    };
    let terminal_label = Paragraph::new("在终端运行:")
        .style(terminal_style);
    frame.render_widget(terminal_label, fields[4]);

    let terminal_radio = if app.desktop_file.terminal {
        "[✓] Yes  [ ] No"
    } else {
        "[ ] Yes  [✓] No"
    };
    let terminal_radio_widget = Paragraph::new(terminal_radio)
        .style(if app.advanced_field_index == 3 {
            Style::default().fg(Color::Yellow)
        } else {
            Style::default().fg(Color::White)
        });
    
    let terminal_radio_area = Rect {
        x: fields[4].x + 15,
        y: fields[4].y,
        width: fields[4].width - 15,
        height: fields[4].height,
    };
    frame.render_widget(terminal_radio_widget, terminal_radio_area);

    // 启动通知
    let notify_style = if app.advanced_field_index == 4 {
        Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)
    } else {
        Style::default().fg(Color::White)
    };
    let notify_label = Paragraph::new("启动通知:")
        .style(notify_style);
    frame.render_widget(notify_label, fields[5]);

    let notify_radio = if app.desktop_file.startup_notify {
        "[✓] Yes  [ ] No"
    } else {
        "[ ] Yes  [✓] No"
    };
    let notify_radio_widget = Paragraph::new(notify_radio)
        .style(if app.advanced_field_index == 4 {
            Style::default().fg(Color::Yellow)
        } else {
            Style::default().fg(Color::White)
        });
    
    let notify_radio_area = Rect {
        x: fields[5].x + 15,
        y: fields[5].y,
        width: fields[5].width - 15,
        height: fields[5].height,
    };
    frame.render_widget(notify_radio_widget, notify_radio_area);

    // 工作目录
    let work_dir_style = if app.advanced_field_index == 5 {
        Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)
    } else {
        Style::default().fg(Color::White)
    };
    let work_dir_label = Paragraph::new("工作目录:")
        .style(work_dir_style);
    frame.render_widget(work_dir_label, fields[6]);

    let work_dir_text = app.desktop_file.custom_fields.get("Path")
        .map(|s| s.as_str())
        .unwrap_or("");
    let work_dir_input = Paragraph::new(work_dir_text)
        .style(if app.advanced_field_index == 5 {
            Style::default().fg(Color::Yellow).bg(Color::DarkGray)
        } else {
            Style::default().fg(Color::White)
        })
        .block(Block::default().borders(Borders::ALL));
    
    let work_dir_input_area = Rect {
        x: fields[6].x + 10,
        y: fields[6].y,
        width: fields[6].width - 13, // 为 📁 按钮留出空间
        height: fields[6].height,
    };
    frame.render_widget(work_dir_input, work_dir_input_area);

    // 📁 按钮
    let work_dir_folder_button = Paragraph::new("📁")
        .style(Style::default().fg(Color::Cyan))
        .alignment(Alignment::Center);
    let work_dir_folder_button_area = Rect {
        x: work_dir_input_area.x + work_dir_input_area.width + 1,
        y: work_dir_input_area.y,
        width: 3,
        height: work_dir_input_area.height,
    };
    frame.render_widget(work_dir_folder_button, work_dir_folder_button_area);

    // MIME 类型
    let mime_style = if app.advanced_field_index == 6 {
        Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)
    } else {
        Style::default().fg(Color::White)
    };
    let mime_label = Paragraph::new("MIME 类型:")
        .style(mime_style);
    frame.render_widget(mime_label, fields[7]);

    let mime_text = app.desktop_file.custom_fields.get("MimeType")
        .map(|s| s.as_str())
        .unwrap_or("");
    let mime_input = Paragraph::new(mime_text)
        .style(if app.advanced_field_index == 6 {
            Style::default().fg(Color::Yellow).bg(Color::DarkGray)
        } else {
            Style::default().fg(Color::White)
        })
        .block(Block::default().borders(Borders::ALL));
    
    let mime_input_area = Rect {
        x: fields[7].x + 10,
        y: fields[7].y,
        width: fields[7].width - 10,
        height: fields[7].height,
    };
    frame.render_widget(mime_input, mime_input_area);
}

fn draw_advanced_buttons(frame: &mut Frame, app: &mut App, area: Rect) {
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

    // 下一步按钮
    let next_button = Paragraph::new("下一步")
        .style(button_style(false))
        .alignment(Alignment::Center)
        .block(Block::default().borders(Borders::ALL));
    frame.render_widget(next_button, buttons[1]);

    // 预览按钮
    let preview_button = Paragraph::new("预览")
        .style(button_style(false))
        .alignment(Alignment::Center)
        .block(Block::default().borders(Borders::ALL));
    frame.render_widget(preview_button, buttons[2]);

    // 取消按钮
    let cancel_button = Paragraph::new("取消")
        .style(button_style(false))
        .alignment(Alignment::Center)
        .block(Block::default().borders(Borders::ALL));
    frame.render_widget(cancel_button, buttons[3]);
}