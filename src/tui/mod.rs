pub mod app;
pub mod main_menu;
pub mod form;
pub mod advanced;
pub mod preview;
pub mod components;
pub mod config;
pub mod templates;
#[cfg(test)]
mod tests;

use anyhow::Result;
use crossterm::{
    event::{self, DisableMouseCapture, EnableMouseCapture, Event, KeyCode},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{
    backend::{Backend, CrosstermBackend},
    Terminal,
};
use std::io;

pub use app::{App, AppState};

/// 初始化 TUI 终端
pub fn init_terminal() -> Result<Terminal<CrosstermBackend<io::Stdout>>> {
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen, EnableMouseCapture)?;
    let backend = CrosstermBackend::new(stdout);
    let terminal = Terminal::new(backend)?;
    Ok(terminal)
}

/// 恢复终端
pub fn restore_terminal(
    terminal: &mut Terminal<CrosstermBackend<io::Stdout>>,
) -> Result<()> {
    disable_raw_mode()?;
    execute!(
        terminal.backend_mut(),
        LeaveAlternateScreen,
        DisableMouseCapture
    )?;
    terminal.show_cursor()?;
    Ok(())
}

/// 运行 TUI 应用
pub fn run_tui() -> Result<()> {
    let mut terminal = init_terminal()?;
    let mut app = App::new();
    let result = run_app(&mut terminal, &mut app);
    restore_terminal(&mut terminal)?;
    result
}

/// 运行 TUI 应用主循环
fn run_app<B: Backend>(terminal: &mut Terminal<B>, app: &mut App) -> Result<()>
where
    B::Error: std::error::Error + Send + Sync + 'static,
{
    loop {
        terminal.draw(|f| app.draw(f))?;

        if let Event::Key(key) = event::read()? {
            match app.current_screen {
                AppState::MainMenu => {
                    match key.code {
                        KeyCode::Char('q') | KeyCode::Esc => return Ok(()),
                        KeyCode::Enter => {
                            app.handle_main_menu_selection()?;
                        }
                        KeyCode::Up => app.main_menu_previous(),
                        KeyCode::Down => app.main_menu_next(),
                        _ => {}
                    }
                }
                AppState::Form => {
                    match key.code {
                        KeyCode::Esc => {
                            if app.form_mode == app::FormMode::Editing {
                                // 编辑模式下，Esc 退出编辑模式
                                app.exit_edit_mode();
                            } else {
                                // 导航模式下，Esc 返回主菜单
                                app.clear_error();
                                app.return_to_main_menu();
                            }
                        }
                        KeyCode::Tab => app.form_next_field(),
                        KeyCode::BackTab => app.form_previous_field(),
                        KeyCode::Enter => {
                            if app.form_mode == app::FormMode::Navigation {
                                // 导航模式下，Enter 进入编辑模式或执行特殊操作
                                app.enter_edit_mode();
                            } else {
                                // 编辑模式下，Enter 可以执行特殊操作或退出编辑模式
                                match app.form_field_index {
                                    3 => {
                                        // 应用程序类型字段，在编辑模式下也可以切换
                                        app.type_selector.toggle_expanded();
                                    }
                                    _ => {
                                        // 其他字段，退出编辑模式
                                        app.exit_edit_mode();
                                    }
                                }
                            }
                        }
                        KeyCode::Char('s') if key.modifiers.contains(event::KeyModifiers::CONTROL) => {
                            if let Err(e) = app.save_desktop_file() {
                                app.set_error(format!("保存失败: {}", e));
                            }
                        }
                        KeyCode::F(1) => app.show_help(),
                        _ => app.handle_form_input(key.code),
                    }
                }
                AppState::Advanced => {
                    match key.code {
                        KeyCode::Esc => {
                            app.clear_error();
                            app.return_to_form();
                        }
                        KeyCode::Tab => app.advanced_next_field(),
                        KeyCode::BackTab => app.advanced_previous_field(),
                        KeyCode::Enter => {
                            if let Err(e) = app.handle_advanced_action() {
                                app.set_error(format!("操作失败: {}", e));
                            }
                        }
                        KeyCode::Char('s') if key.modifiers.contains(event::KeyModifiers::CONTROL) => {
                            if let Err(e) = app.save_desktop_file() {
                                app.set_error(format!("保存失败: {}", e));
                            }
                        }
                        _ => app.handle_advanced_input(key.code),
                    }
                }
                AppState::Preview => {
                    match key.code {
                        KeyCode::Esc => {
                            app.clear_error();
                            app.return_to_form();
                        }
                        KeyCode::Char('s') if key.modifiers.contains(event::KeyModifiers::CONTROL) => {
                            if let Err(e) = app.save_desktop_file() {
                                app.set_error(format!("保存失败: {}", e));
                            }
                        }
                        KeyCode::Enter => {
                            if let Err(e) = app.confirm_save() {
                                app.set_error(format!("确认保存失败: {}", e));
                            }
                        }
                        _ => {}
                    }
                }
                AppState::Help => {
                    match key.code {
                        KeyCode::Esc | KeyCode::Char('q') => app.close_help(),
                        _ => {}
                    }
                }
                AppState::FileBrowser => {
                    match key.code {
                        KeyCode::Esc => {
                            app.close_file_browser();
                        }
                        KeyCode::Up => {
                            if let Some(ref mut file_browser) = app.file_browser {
                                file_browser.navigate_up();
                            }
                        }
                        KeyCode::Down => {
                            if let Some(ref mut file_browser) = app.file_browser {
                                file_browser.navigate_down();
                            }
                        }
                        KeyCode::Enter => {
                            if let Some(ref mut file_browser) = app.file_browser {
                                if let Some(selected_path) = file_browser.enter_selected() {
                                    app.handle_file_selection(selected_path);
                                }
                            }
                        }
                        _ => {}
                    }
                }
            }
        }
    }
}