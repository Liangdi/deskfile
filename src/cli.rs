use clap::{Parser, Subcommand};
use std::path::PathBuf;

#[derive(Parser)]
#[command(name = "deskfile")]
#[command(about = "A CLI tool for generating freedesktop.org compliant .desktop files")]
#[command(version)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand)]
pub enum Commands {
    /// Create a new .desktop file
    Create {
        /// Application name (required)
        #[arg(short, long)]
        name: String,
        
        /// Executable file path (required)
        #[arg(short, long)]
        exec: String,
        
        /// Icon file path (required)
        #[arg(short, long)]
        icon: String,
        
        /// Application type (optional, default: Application)
        #[arg(short, long, default_value = "Application")]
        type_: String,
        
        /// Application description (optional)
        #[arg(short, long)]
        comment: Option<String>,
        
        /// Application categories, comma separated (optional)
        #[arg(long)]
        categories: Option<String>,
        
        /// Search keywords, comma separated (optional)
        #[arg(long)]
        keywords: Option<String>,
        
        /// Whether to run in terminal (optional, default: false)
        #[arg(short = 'T', long)]
        terminal: bool,
        
        /// Whether to show startup notification (optional, default: true)
        #[arg(long, default_value = "true")]
        startup_notify: bool,
        
        /// Output file path (optional, default: ./<name>.desktop)
        #[arg(short, long)]
        output: Option<PathBuf>,
        
        /// Install to system application directory (optional)
        #[arg(long)]
        install: bool,
        
        /// Force overwrite existing file (optional, used with --install)
        #[arg(long)]
        force: bool,
        
        /// Validate the generated file (optional)
        #[arg(long)]
        validate: bool,
        
        /// Custom fields in key=value format (optional, can be specified multiple times)
        #[arg(long = "field")]
        custom_fields: Vec<String>,
    },
    
    /// Validate an existing .desktop file
    Validate {
        /// Path to the .desktop file to validate
        #[arg(short, long)]
        file: PathBuf,
    },
}

impl Commands {
    pub fn get_output_path(&self, name: &str) -> PathBuf {
        match self {
            Commands::Create { output, .. } => {
                output.clone().unwrap_or_else(|| PathBuf::from(format!("{}.desktop", name)))
            }
            Commands::Validate { .. } => PathBuf::new(),
        }
    }
}