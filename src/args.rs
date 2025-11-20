#[derive(Debug, clap::Parser)]
pub struct Args {
    #[clap(short, long, default_value_t = 16)]
    pub width: u16,
    #[clap(long, default_value_t = 16)]
    pub height: u16,
    #[clap(short, long, default_value_t = 40)]
    pub mines: u16,
    #[clap(short, long, default_value_t = false)]
    pub screensaver: bool,
}
