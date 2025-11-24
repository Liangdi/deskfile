use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Clear, Paragraph, Wrap},
    Frame,
};

use super::app::App;

pub fn draw_main_menu(frame: &mut Frame, app: &mut App) {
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
    let title = Paragraph::new("Deskfile Generator")
        .style(Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD))
        .alignment(Alignment::Center)
        .block(Block::default().borders(Borders::BOTTOM));
    frame.render_widget(title, chunks[0]);

    // 主菜单内容
    let menu_items = vec![
        "创建新的 .desktop 文件",
        "编辑现有的 .desktop 文件",
        "使用模板创建",
        "查看帮助",
        "退出",
    ];

    let mut menu_text = Vec::new();
    for (i, item) in menu_items.iter().enumerate() {
        let prefix = if i == app.main_menu_selected { "●" } else { "○" };
        let style = if i == app.main_menu_selected {
            Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)
        } else {
            Style::default().fg(Color::White)
        };
        menu_text.push(Line::from(Span::styled(format!("  {} {}", prefix, item), style)));
    }

    let menu = Paragraph::new(menu_text)
        .block(
            Block::default()
                .title("请选择操作")
                .borders(Borders::ALL)
                .border_style(Style::default().fg(Color::White)),
        )
        .alignment(Alignment::Left);

    // 计算菜单居中位置
    let menu_area = centered_rect(60, 50, chunks[1]);
    frame.render_widget(menu, menu_area);

    // 底部提示
    let help_text = "使用 ↑↓ 键选择，Enter 确认，Esc 返回";
    let help = Paragraph::new(help_text)
        .style(Style::default().fg(Color::Gray))
        .alignment(Alignment::Center);
    frame.render_widget(help, chunks[2]);

    // 如果显示帮助，绘制帮助窗口
    if app.show_help {
        draw_help_overlay(frame);
    }
}

pub fn draw_help(frame: &mut Frame) {
    draw_help_overlay(frame);
}

fn draw_help_overlay(frame: &mut Frame) {
    let help_text = vec![
        Line::from("Deskfile TUI 帮助"),
        Line::from(""),
        Line::from("键盘快捷键："),
        Line::from("  ↑↓     - 在菜单项间移动"),
        Line::from("  ←→     - 在单选按钮间切换"),
        Line::from("  Tab    - 在表单字段间切换"),
        Line::from("  Enter  - 确认选择或进入编辑模式"),
        Line::from("  Esc    - 返回上一级或取消操作"),
        Line::from("  F1     - 显示字段帮助信息"),
        Line::from("  Ctrl+S - 快速保存"),
        Line::from("  Ctrl+Q - 退出程序"),
        Line::from(""),
        Line::from("字段说明："),
        Line::from("  Name        - 应用程序名称"),
        Line::from("  Exec        - 可执行文件路径"),
        Line::from("  Icon        - 图标文件路径或名称"),
        Line::from("  Type        - 应用程序类型 (Application/Link/Directory)"),
        Line::from("  Comment     - 应用程序描述"),
        Line::from("  Categories  - 应用程序分类"),
        Line::from("  Keywords    - 搜索关键词"),
        Line::from("  Terminal    - 是否在终端中运行"),
        Line::from("  StartupNotify - 是否显示启动通知"),
        Line::from(""),
        Line::from("按任意键返回..."),
    ];

    let help_paragraph = Paragraph::new(help_text)
        .block(
            Block::default()
                .title("帮助")
                .borders(Borders::ALL)
                .border_style(Style::default().fg(Color::Yellow)),
        )
        .style(Style::default().fg(Color::White))
        .alignment(Alignment::Left)
        .wrap(Wrap { trim: true });

    let area = centered_rect(80, 80, frame.size());
    frame.render_widget(Clear, area); // 清空背景
    frame.render_widget(help_paragraph, area);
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