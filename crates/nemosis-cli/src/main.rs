use clap::{Parser, Subcommand};
use std::path::PathBuf;

#[derive(Parser)]
#[command(name = "nemosis", about = "Knowledge Osmosis — distill expert reasoning into portable Agent Skills")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Capture execution traces from OpenClaw
    Capture {
        /// Path to the OpenClaw trace file (JSON)
        #[arg(short, long)]
        input: PathBuf,
    },
    /// Distill captured traces into a SKILL.md
    Distill {
        /// Path to the captured trace data
        #[arg(short, long)]
        input: PathBuf,
        /// Output path for the generated SKILL.md
        #[arg(short, long, default_value = "SKILL.md")]
        output: PathBuf,
    },
    /// Onboard a Student model with a distilled SKILL.md
    Onboard {
        /// Path to the SKILL.md file
        #[arg(short, long)]
        skill: PathBuf,
    },
}

fn main() {
    let cli = Cli::parse();

    match cli.command {
        Commands::Capture { input } => {
            println!("📡 Capturing traces from: {}", input.display());
            // TODO: Implement trace ingestion
        }
        Commands::Distill { input, output } => {
            println!(
                "🧪 Distilling {} → {}",
                input.display(),
                output.display()
            );
            // TODO: Implement distillation pipeline
        }
        Commands::Onboard { skill } => {
            println!("🎓 Onboarding with skill: {}", skill.display());
            // TODO: Implement skill onboarding
        }
    }
}
