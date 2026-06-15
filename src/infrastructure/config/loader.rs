use anyhow::Result;
use clap::Parser;
use config::{Config, File};
use std::sync::atomic::{AtomicBool, Ordering};

use super::{cli::CliArgs, settings::Settings};

pub struct ConfigLoader;

impl ConfigLoader {
    pub fn load() -> Result<Settings> {
        let args = CliArgs::parse();

        let config_file = args
            .config
            .unwrap_or_else(|| "config/default.toml".to_string());

        let settings = Config::builder()
            .add_source(File::with_name(&config_file))
            .build()?;

        Ok(settings.try_deserialize()?)
    }
}

pub struct RuntimeConfig {
    prometheus_enabled: AtomicBool,
}

impl RuntimeConfig {
    pub fn new(prometheus_enabled: bool) -> Self {
        Self {
            prometheus_enabled: AtomicBool::new(prometheus_enabled),
        }
    }

    pub fn is_prometheus_enabled(&self) -> bool {
        self.prometheus_enabled.load(Ordering::Relaxed)
    }

    pub fn set_prometheus_enabled(&self, enabled: bool) {
        self.prometheus_enabled.store(enabled, Ordering::Relaxed);
    }
}
