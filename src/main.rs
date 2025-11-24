mod cli;
mod error;
mod generator;
mod utils;
mod validator;
mod tui;

use anyhow::Result;
use clap::Parser;
use cli::{Cli, Commands};
use generator::{DesktopFile, DesktopFileGenerator};
use tracing::{debug, error, info};
use validator::DesktopFileValidator;
use std::process::Command;

fn main() -> Result<()> {
    // Initialize tracing
    tracing_subscriber::fmt()
        .with_target(false)
        .with_level(true)
        .init();

    let cli = Cli::parse();

    match cli.command {
        Commands::Tui => {
            info!("Starting TUI mode");
            match tui::run_tui() {
                Ok(_) => {
                    info!("TUI mode completed successfully");
                }
                Err(e) => {
                    error!("TUI mode failed: {}", e);
                    return Err(e);
                }
            }
        }
        Commands::Create {
            name,
            exec,
            icon,
            type_,
            comment,
            categories,
            keywords,
            terminal,
            startup_notify,
            output,
            install,
            force,
            validate,
            custom_fields,
        } => {
            handle_create_command(
                name,
                exec,
                icon,
                type_,
                comment,
                categories,
                keywords,
                terminal,
                startup_notify,
                output,
                install,
                force,
                validate,
                custom_fields,
            )?;
        }
        Commands::Validate { file } => {
            handle_validate_command(file)?;
        }
        Commands::Completion { shell } => {
            handle_completion_command(shell)?;
        }
    }

    Ok(())
}

fn handle_create_command(
    name: String,
    exec: String,
    icon: String,
    type_: String,
    comment: Option<String>,
    categories: Option<String>,
    keywords: Option<String>,
    terminal: bool,
    startup_notify: bool,
    output: Option<std::path::PathBuf>,
    install: bool,
    force: bool,
    validate: bool,
    custom_fields: Vec<String>,
) -> Result<()> {
    info!("Creating .desktop file for application: {}", name);

    // Parse custom fields
    let custom_fields_map = utils::parse_custom_fields(&custom_fields)?;

    // Parse categories and keywords
    let categories_vec = categories.map(|c| utils::parse_comma_separated_list(&c));
    let keywords_vec = keywords.map(|k| utils::parse_comma_separated_list(&k));

    // Validate basic parameters
    let validator = DesktopFileValidator::new();
    validator.validate_generated_content(&name, &exec, &icon)?;

    // Validate executable and icon paths
    utils::validate_executable_path(&exec)?;
    utils::validate_icon_path(&icon)?;

    // Process exec and icon paths - convert relative paths to absolute paths
    let processed_exec = utils::process_exec_path(&exec)?;
    let processed_icon = utils::process_icon_path(&icon)?;

    tracing::info!("Original exec path: {}, processed exec path: {}", exec, processed_exec);
    tracing::info!("Original icon path: {}, processed icon path: {}", icon, processed_icon);

    // Create desktop file
    let mut desktop_file = DesktopFile::new(name.clone(), processed_exec, processed_icon)
        .with_type(type_)
        .with_terminal(terminal)
        .with_startup_notify(startup_notify);

    if let Some(comment) = comment {
        desktop_file = desktop_file.with_comment(comment);
    }

    if let Some(categories) = categories_vec {
        desktop_file = desktop_file.with_categories(categories);
    }

    if let Some(keywords) = keywords_vec {
        desktop_file = desktop_file.with_keywords(keywords);
    }

    // Add custom fields
    for (key, value) in custom_fields_map {
        desktop_file = desktop_file.with_custom_field(key, value);
    }

    // Determine output path and handle installation
    let output_path = if install {
        // 安装到系统目录
        info!("Installing .desktop file to system directory");
        let installed_path = if force {
            utils::force_install_desktop_file(&desktop_file, &name)?
        } else {
            utils::install_desktop_file(&desktop_file, &name)?
        };
        
        info!("Successfully installed .desktop file to system directory");
        println!("✅ Installed .desktop file to system: {}", installed_path.display());
        
        // 更新桌面数据库（如果可用）
        update_desktop_database(&installed_path)?;
        
        installed_path
    } else {
        // 普通输出到指定路径或当前目录
        let path = output.unwrap_or_else(|| std::path::PathBuf::from(format!("{}.desktop", name)));
        
        // Generate the file
        let generator = DesktopFileGenerator::new();
        generator.generate(&desktop_file, &path)?;
        
        info!("Successfully created .desktop file at: {:?}", path);
        println!("✅ Created .desktop file: {}", path.display());
        
        path
    };

    // Validate if requested
    if validate {
        info!("Validating generated .desktop file");
        validator.validate_file(&output_path)?;
        info!("Validation passed");
    }

    Ok(())
}

/// 更新桌面数据库（如果系统支持）
fn update_desktop_database(installed_path: &std::path::Path) -> Result<()> {
    // 尝试更新桌面数据库
    let dir = installed_path.parent().unwrap_or(installed_path);
    
    // 尝试使用 update-desktop-database
    match Command::new("update-desktop-database").arg(dir).output() {
        Ok(output) if output.status.success() => {
            info!("Updated desktop database successfully");
        }
        Ok(_) => {
            // update-desktop-database 存在但执行失败，可能是权限问题
            debug!("update-desktop-database failed, may need sudo");
        }
        Err(_) => {
            // update-desktop-database 不存在，这是正常的
            debug!("update-desktop-database not available");
        }
    }
    
    Ok(())
}

fn handle_validate_command(file: std::path::PathBuf) -> Result<()> {
    info!("Validating .desktop file: {:?}", file);

    let validator = DesktopFileValidator::new();
    match validator.validate_file(&file) {
        Ok(_) => {
            info!("Validation passed");
            println!("✅ .desktop file is valid: {}", file.display());
            Ok(())
        }
        Err(e) => {
            error!("Validation failed: {}", e);
            eprintln!("❌ Validation failed: {}", e);
            Err(anyhow::anyhow!(e))
        }
    }
}

fn handle_completion_command(shell: cli::ShellType) -> Result<()> {
    info!("Generating completion script for shell: {:?}", shell);
    
    // 使用 cli 模块中的 generate_completion 函数
    cli::Commands::generate_completion(shell)?;
    
    Ok(())
}
