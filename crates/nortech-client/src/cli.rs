#[derive(clap::Parser)]
pub struct CliArgs {
    #[arg(short, long)]
    pub addr: Option<String>,

    #[arg(short, long)]
    pub log_level: Option<String>,

    #[arg(short, long)]
    pub player_name: Option<String>,

    #[arg(short, long, default_value_t = 0xdead_beed)]
    pub seed: u32,
}
