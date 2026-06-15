use std::{error::Error, fmt};

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ApiResponseCode {
    Success,
    BadRequest,
    Conflict,
    InternalError,
    UnsupportedMediaType,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename = "request")]
pub struct ApiRequest {
    #[serde(default)]
    payload: ApiPayload,
}

impl ApiRequest {
    pub fn into_payload(self) -> ApiPayload {
        self.payload
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize, Serialize)]
pub struct ApiPayload {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    email: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    component: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    status: Option<String>,
}

impl ApiPayload {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn require_name(&self) -> Result<String, ApiPayloadError> {
        required_string("name", self.name.as_deref())
    }

    pub fn require_email(&self) -> Result<String, ApiPayloadError> {
        required_string("email", self.email.as_deref())
    }

    pub fn with_id(mut self, id: impl Into<String>) -> Self {
        self.id = Some(id.into());
        self
    }

    pub fn with_name(mut self, name: impl Into<String>) -> Self {
        self.name = Some(name.into());
        self
    }

    pub fn with_email(mut self, email: impl Into<String>) -> Self {
        self.email = Some(email.into());
        self
    }

    pub fn with_component(mut self, component: impl Into<String>) -> Self {
        self.component = Some(component.into());
        self
    }

    pub fn with_status(mut self, status: impl Into<String>) -> Self {
        self.status = Some(status.into());
        self
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ApiPayloadError {
    field: &'static str,
}

impl ApiPayloadError {
    fn required(field: &'static str) -> Self {
        Self { field }
    }
}

impl fmt::Display for ApiPayloadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} is required", self.field)
    }
}

impl Error for ApiPayloadError {}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename = "response")]
pub struct ApiResponse {
    code: ApiResponseCode,
    message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    payload: Option<ApiPayload>,
}

impl ApiResponse {
    pub fn new(
        code: ApiResponseCode,
        message: impl Into<String>,
        payload: Option<ApiPayload>,
    ) -> Self {
        Self {
            code,
            message: message.into(),
            payload,
        }
    }

    pub fn success(message: impl Into<String>, payload: ApiPayload) -> Self {
        Self::new(ApiResponseCode::Success, message, Some(payload))
    }

    pub fn bad_request(message: impl Into<String>) -> Self {
        Self::new(ApiResponseCode::BadRequest, message, None)
    }

    pub fn conflict(message: impl Into<String>) -> Self {
        Self::new(ApiResponseCode::Conflict, message, None)
    }

    pub fn internal_error() -> Self {
        Self::new(
            ApiResponseCode::InternalError,
            "internal server error",
            None,
        )
    }

    pub fn unsupported_media_type(message: impl Into<String>) -> Self {
        Self::new(ApiResponseCode::UnsupportedMediaType, message, None)
    }
}

fn required_string(field: &'static str, value: Option<&str>) -> Result<String, ApiPayloadError> {
    value
        .filter(|value| !value.trim().is_empty())
        .map(ToOwned::to_owned)
        .ok_or_else(|| ApiPayloadError::required(field))
}
