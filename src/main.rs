use anyhow::{anyhow, Result};
use clap::{Parser, Subcommand};
use display_tuner::display::{apply_display_config, enumerate_displays, DisplayConfig};
use tracing_subscriber::EnvFilter;

#[derive(Parser, Debug)]
#[command(name = "display-tuner", about = "Tune Windows display resolution and scaling", version)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand, Debug)]
enum Commands {
    /// List detected displays and their current settings
    List,
    /// Apply settings
    Set(SetArgs),
}

#[derive(clap::Args, Debug)]
struct SetArgs {
    /// Target display source id; omit applying to all or use --all
    #[arg(long)]
    id: Option<u32>,
    /// Apply to all displays (overrides --id)
    #[arg(long)]
    all: bool,
    /// Width in pixels (e.g. 1920)
    #[arg(long)]
    width: Option<u32>,
    /// Height in pixels (e.g. 1080)
    #[arg(long)]
    height: Option<u32>,
    /// Scaling percentage (100,125,150,175,...)
    #[arg(long)]
    scaling: Option<i32>,
}

fn init_logging() {
    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info"));
    tracing_subscriber::fmt().with_env_filter(filter).init();
}

fn main() -> Result<()> {
    init_logging();

    let cli = Cli::parse();
    
    match cli.command {
        Commands::List => {
            let displays = enumerate_displays()?;
            for d in &displays {
                println!("{d}");
            }
        }
        Commands::Set(args) => {
            let mut displays = enumerate_displays()?;

            if !args.all {
                if let Some(id) = args.id {
                    displays.retain(|d| d.source_id == id);
                } else {
                   return Err(anyhow!("未指定显示器源 ID"));
                }
            }

            if displays.is_empty() {
                return Err(anyhow!("未找到匹配的显示器"));
            }

            for disp in &displays {
                let target =
                    DisplayConfig {
                        width: args.width.unwrap_or(disp.width),
                        height: args.height.unwrap_or(disp.height),
                        scaling: args.scaling.unwrap_or(disp.scaling_current),
                    };
                println!(
                    "正在应用到显示器 {}：{}x{} @ {}%",
                    disp.source_id, target.width, target.height, target.scaling
                );
                apply_display_config(disp, &target)?;
            }
        }
    }

    Ok(())
}
