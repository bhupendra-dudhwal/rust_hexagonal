use axum::{
    extract::State,
    http::StatusCode,
    response::{IntoResponse, Response},
};

use crate::{
    application::{
        commands::CreateUserCommand, ports::inbound::RegisterUserError, queries::UserView,
    },
    shared::{
        api::{ApiPayload, ApiPayloadError, ApiRequest, ApiResponse},
        state::AppState,
        xml::Xml,
    },
};

pub struct UserHttpHandler;

impl UserHttpHandler {
    pub(crate) async fn register(
        State(state): State<AppState>,
        Xml(request): Xml<ApiRequest>,
    ) -> Response {
        let request = match RegisterUserRequest::try_from(request.into_payload()) {
            Ok(request) => request,
            Err(error) => return UserHttpError::BadRequest(error.to_string()).into_response(),
        };

        let user_registration = state.services().user_registration();
        let result = user_registration.register(request.into()).await;

        match result {
            Ok(user) => (
                StatusCode::CREATED,
                Xml(ApiResponse::success("user registered", user_payload(user))),
            )
                .into_response(),
            Err(error) => UserHttpError::from(error).into_response(),
        }
    }
}

struct RegisterUserRequest {
    name: String,
    email: String,
}

impl TryFrom<ApiPayload> for RegisterUserRequest {
    type Error = ApiPayloadError;

    fn try_from(payload: ApiPayload) -> Result<Self, Self::Error> {
        Ok(Self {
            name: payload.require_name()?,
            email: payload.require_email()?,
        })
    }
}

impl From<RegisterUserRequest> for CreateUserCommand {
    fn from(request: RegisterUserRequest) -> Self {
        Self::new(request.name, request.email)
    }
}

fn user_payload(view: UserView) -> ApiPayload {
    ApiPayload::new()
        .with_id(view.id())
        .with_name(view.name())
        .with_email(view.email())
}

enum UserHttpError {
    BadRequest(String),
    Conflict(String),
    Internal,
}

impl From<RegisterUserError> for UserHttpError {
    fn from(error: RegisterUserError) -> Self {
        match error {
            RegisterUserError::Validation(error) => Self::BadRequest(error.to_string()),
            RegisterUserError::EmailAlreadyExists => {
                Self::Conflict("email address is already registered".to_owned())
            }
            RegisterUserError::Repository(message) => {
                tracing::error!(error = %message, "user registration failed");
                Self::Internal
            }
        }
    }
}

impl IntoResponse for UserHttpError {
    fn into_response(self) -> Response {
        match self {
            Self::BadRequest(message) => (
                StatusCode::BAD_REQUEST,
                Xml(ApiResponse::bad_request(message)),
            )
                .into_response(),
            Self::Conflict(message) => {
                (StatusCode::CONFLICT, Xml(ApiResponse::conflict(message))).into_response()
            }
            Self::Internal => (
                StatusCode::INTERNAL_SERVER_ERROR,
                Xml(ApiResponse::internal_error()),
            )
                .into_response(),
        }
    }
}
