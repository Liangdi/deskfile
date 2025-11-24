use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph},
    Frame,
};

use super::app::{App, FormMode};

pub fn draw_form(frame: &mut Frame, app: &mut App) {
    let mut constraints = vec![
        Constraint::Length(3),    // 标题
        Constraint::Min(0),       // 表单内容
        Constraint::Length(3),    // 底部提示
    ];

    // 如果有错误信息，添加错误显示区域
    if app.has_error() {
        constraints.insert(2, Constraint::Length(3)); // 在表单内容和底部提示之间插入错误显示
    }

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .margin(1)
        .constraints(constraints)
        .split(frame.size());

    // 标题
    let title = Paragraph::new("创建 .desktop 文件")
        .style(Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD))
        .alignment(Alignment::Center)
        .block(Block::default().borders(Borders::BOTTOM));
    frame.render_widget(title, chunks[0]);

    // 表单内容
    let form_chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(12), // 基本信息区域
            Constraint::Length(4),  // 按钮区域
        ])
        .split(chunks[1]);

    draw_basic_info(frame, app, form_chunks[0]);
    draw_form_buttons(frame, app, form_chunks[1]);

    let mut current_index = 2;
    
    // 错误信息显示
    if app.has_error() {
        draw_error_message(frame, app, chunks[current_index]);
        current_index += 1;
    }

    // 底部提示
    let help_text = match app.form_mode {
        FormMode::Navigation => "F1: 帮助  Tab: 切换字段  直接输入: 自动进入编辑  Enter: 特殊操作  Ctrl+S: 保存  Esc: 返回主菜单",
        FormMode::Editing => "编辑模式: 直接输入  Enter: 完成编辑  Esc: 退出编辑",
    };
    let help = Paragraph::new(help_text)
        .style(Style::default().fg(Color::Gray))
        .alignment(Alignment::Center);
    frame.render_widget(help, chunks[current_index]);
}

fn draw_basic_info(frame: &mut Frame, app: &mut App, area: Rect) {
    let block = Block::default()
        .title("基本信息")
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::White));

    let inner_area = block.inner(area);
    frame.render_widget(block, area);

    let fields = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(2), // 应用程序名称
            Constraint::Length(2), // 可执行文件
            Constraint::Length(2), // 图标文件
            Constraint::Length(2), // 应用程序类型
            Constraint::Length(2), // 描述
        ])
        .split(inner_area);

    // 应用程序名称
    let name_style = if app.form_field_index == 0 && app.form_mode == FormMode::Navigation {
        Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)
    } else if app.form_field_index == 0 && app.form_mode == FormMode::Editing {
        Style::default().fg(Color::Green).add_modifier(Modifier::BOLD)
    } else {
        Style::default().fg(Color::White)
    };
    let name_label = Paragraph::new("应用程序名称:")
        .style(name_style);
    frame.render_widget(name_label, fields[0]);

    let name_input = Paragraph::new(app.desktop_file.name.as_str())
        .style(if app.form_field_index == 0 && app.form_mode == FormMode::Editing {
            Style::default().fg(Color::Green).bg(Color::DarkGray)
        } else if app.form_field_index == 0 && app.form_mode == FormMode::Navigation {
            Style::default().fg(Color::Yellow).bg(Color::DarkGray)
        } else {
            Style::default().fg(Color::White)
        })
        .block(Block::default().borders(Borders::ALL));
    
    let name_input_area = Rect {
        x: fields[0].x + 15,
        y: fields[0].y,
        width: fields[0].width - 15,
        height: fields[0].height,
    };
    frame.render_widget(name_input, name_input_area);

    // 可执行文件
    let exec_style = if app.form_field_index == 1 && app.form_mode == FormMode::Navigation {
        Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)
    } else {
        Style::default().fg(Color::White)
    };
    let exec_label = Paragraph::new("可执行文件:")
        .style(exec_style);
    frame.render_widget(exec_label, fields[1]);

    let exec_input = Paragraph::new(app.desktop_file.exec.as_str())
        .style(if app.form_field_index == 1 && app.form_mode == FormMode::Editing {
            Style::default().fg(Color::Green).bg(Color::DarkGray)
        } else if app.form_field_index == 1 && app.form_mode == FormMode::Navigation {
            Style::default().fg(Color::Yellow).bg(Color::DarkGray)
        } else {
            Style::default().fg(Color::White)
        })
        .block(Block::default().borders(Borders::ALL));
    
    let exec_input_area = Rect {
        x: fields[1].x + 15,
        y: fields[1].y,
        width: fields[1].width - 18, // 为 📁 按钮留出空间
        height: fields[1].height,
    };
    frame.render_widget(exec_input, exec_input_area);

    // 📁 按钮
    let folder_button = Paragraph::new("📁")
        .style(Style::default().fg(Color::Cyan))
        .alignment(Alignment::Center);
    let folder_button_area = Rect {
        x: exec_input_area.x + exec_input_area.width + 1,
        y: exec_input_area.y,
        width: 3,
        height: exec_input_area.height,
    };
    frame.render_widget(folder_button, folder_button_area);

    // 图标文件
    let icon_style = if app.form_field_index == 2 && app.form_mode == FormMode::Navigation {
        Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)
    } else {
        Style::default().fg(Color::White)
    };
    let icon_label = Paragraph::new("图标文件:")
        .style(icon_style);
    frame.render_widget(icon_label, fields[2]);

    let icon_input = Paragraph::new(app.desktop_file.icon.as_str())
        .style(if app.form_field_index == 2 && app.form_mode == FormMode::Editing {
            Style::default().fg(Color::Green).bg(Color::DarkGray)
        } else if app.form_field_index == 2 && app.form_mode == FormMode::Navigation {
            Style::default().fg(Color::Yellow).bg(Color::DarkGray)
        } else {
            Style::default().fg(Color::White)
        })
        .block(Block::default().borders(Borders::ALL));
    
    let icon_input_area = Rect {
        x: fields[2].x + 15,
        y: fields[2].y,
        width: fields[2].width - 18,
        height: fields[2].height,
    };
    frame.render_widget(icon_input, icon_input_area);

    // 📁 按钮
    let icon_folder_button = Paragraph::new("📁")
        .style(Style::default().fg(Color::Cyan))
        .alignment(Alignment::Center);
    let icon_folder_button_area = Rect {
        x: icon_input_area.x + icon_input_area.width + 1,
        y: icon_input_area.y,
        width: 3,
        height: icon_input_area.height,
    };
    frame.render_widget(icon_folder_button, icon_folder_button_area);

    // 应用程序类型选择器
    app.type_selector.set_focus(app.form_field_index == 3);
    let type_area = Rect {
        x: fields[3].x,
        y: fields[3].y,
        width: fields[3].width,
        height: fields[3].height,
    };
    
    // 渲染类型选择器
    app.type_selector.render(frame, type_area);
    
    // 如果下拉列表展开，确保它不会被其他界面元素遮挡
    if app.type_selector.expanded {
        // 计算下拉列表区域，确保在可见范围内
        let dropdown_height = app.type_selector.options.len().min(5) as u16 + 2;
        let available_height = frame.area().height - type_area.y - type_area.height;
        let actual_dropdown_height = dropdown_height.min(available_height);
        
        if actual_dropdown_height < dropdown_height {
            // 如果空间不足，调整渲染位置
            tracing::debug!("Dropdown list height adjusted to fit screen: {} -> {}", dropdown_height, actual_dropdown_height);
        }
    }

    // 描述
    let comment_style = if app.form_field_index == 4 && app.form_mode == FormMode::Navigation {
        Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)
    } else if app.form_field_index == 4 && app.form_mode == FormMode::Editing {
        Style::default().fg(Color::Green).add_modifier(Modifier::BOLD)
    } else {
        Style::default().fg(Color::White)
    };
    let comment_label = Paragraph::new("描述:")
        .style(comment_style);
    frame.render_widget(comment_label, fields[4]);

    let comment_text = app.desktop_file.comment.as_deref().unwrap_or("");
    let comment_input = Paragraph::new(comment_text)
        .style(if app.form_field_index == 4 && app.form_mode == FormMode::Editing {
            Style::default().fg(Color::Green).bg(Color::DarkGray)
        } else if app.form_field_index == 4 && app.form_mode == FormMode::Navigation {
            Style::default().fg(Color::Yellow).bg(Color::DarkGray)
        } else {
            Style::default().fg(Color::White)
        })
        .block(Block::default().borders(Borders::ALL));
    
    let comment_input_area = Rect {
        x: fields[4].x + 15,
        y: fields[4].y,
        width: fields[4].width - 15,
        height: fields[4].height,
    };
    frame.render_widget(comment_input, comment_input_area);
}

fn draw_form_buttons(frame: &mut Frame, app: &mut App, area: Rect) {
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

    // 上一步按钮（不可用，因为是第一个界面）
    let prev_button = Paragraph::new("上一步")
        .style(Style::default().fg(Color::DarkGray))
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

fn draw_error_message(frame: &mut Frame, app: &mut App, area: Rect) {
    if let Some(error_msg) = app.get_error_message() {
        let error_block = Block::default()
            .title("错误提示")
            .borders(Borders::ALL)
            .border_style(Style::default().fg(Color::Red));
        
        let error_text = Paragraph::new(error_msg.as_str())
            .style(Style::default().fg(Color::Red).add_modifier(Modifier::BOLD))
            .block(error_block)
            .alignment(Alignment::Center)
            .wrap(ratatui::widgets::Wrap { trim: true });
        
        frame.render_widget(error_text, area);
    }
}