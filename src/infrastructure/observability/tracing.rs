use tracing_subscriber::{EnvFilter, fmt};

pub fn init(level: &str) {
    fmt().with_env_filter(EnvFilter::new(level)).init();
}
