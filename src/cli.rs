use clap::Parser;

#[derive(Parser, Debug)]
#[command(name = "github-status-cli")]
#[command(about = "Monitor GitHub status with TUI", long_about = None)]
#[command(version)]
pub struct CliArgs {
    /// Enable notifications at startup
    #[arg(short = 'n', long = "notify", conflicts_with = "silent")]
    pub notify: bool,

    /// Disable notifications at startup (default)
    #[arg(short = 's', long = "silent")]
    pub silent: bool,

    /// Path to custom notification sound file (WAV format)
    #[arg(long = "sound-file", value_name = "PATH")]
    pub sound_file: Option<String>,
}
