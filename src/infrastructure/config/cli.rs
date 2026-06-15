use clap::Parser;

#[derive(Debug, Parser)]
#[command(author, version, about)]
pub struct CliArgs {
    #[arg(long, help = "Configuration file path")]
    pub config: Option<String>,
}
