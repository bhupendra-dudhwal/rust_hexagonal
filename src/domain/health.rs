#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HealthState {
    Serving,
}

impl HealthState {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Serving => "serving",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HealthSnapshot {
    component: String,
    state: HealthState,
}

impl HealthSnapshot {
    pub fn serving(component: impl Into<String>) -> Self {
        Self {
            component: component.into(),
            state: HealthState::Serving,
        }
    }

    pub fn component(&self) -> &str {
        &self.component
    }

    pub fn state(&self) -> HealthState {
        self.state
    }
}
