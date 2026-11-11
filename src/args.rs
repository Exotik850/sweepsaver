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
    #[clap(short, long, default_value = "10m", value_parser = parse_delay)]
    pub delay: std::time::Duration,
    #[clap(long, default_value = "3s", value_parser = parse_delay)]
    pub reset_delay: std::time::Duration,
}

fn parse_delay(delay: &str) -> Result<std::time::Duration, String> {
    let chars = delay.chars();
    let mut number_str = String::new();

    for c in chars {
        if c.is_ascii_digit() {
            number_str.push(c);
        } else {
            let number: u64 = number_str.parse().map_err(|_| "Invalid number in delay")?;
            return match c {
                's' => Ok(std::time::Duration::from_secs(number)),
                'm' => Ok(std::time::Duration::from_millis(number)),
                _ => Err("Invalid time unit in delay. Use 's' for seconds or 'm' for milliseconds.".to_string()),
            };
        }
    }

    Err("Delay string is empty or invalid".to_string())
}
