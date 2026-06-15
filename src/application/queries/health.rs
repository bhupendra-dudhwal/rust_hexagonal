use crate::domain::health::HealthSnapshot;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HealthView {
    component: String,
    status: String,
}

impl HealthView {
    pub fn new(component: impl Into<String>, status: impl Into<String>) -> Self {
        Self {
            component: component.into(),
            status: status.into(),
        }
    }

    pub fn component(&self) -> &str {
        &self.component
    }

    pub fn status(&self) -> &str {
        &self.status
    }
}

impl From<HealthSnapshot> for HealthView {
    fn from(snapshot: HealthSnapshot) -> Self {
        Self::new(snapshot.component(), snapshot.state().as_str())
    }
}
