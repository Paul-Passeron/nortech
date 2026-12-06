#[derive(clap::Parser)]
pub struct CliArgs {
    #[arg(short, long)]
    pub addr: Option<String>,

    #[arg(short, long)]
    pub log_level: Option<String>,

    #[arg(short, long)]
    pub player_name: Option<String>,
}
