use axum::{
    body::Bytes,
    extract::{FromRequest, Request},
    http::{
        StatusCode,
        header::{self, HeaderMap, HeaderValue},
    },
    response::{IntoResponse, Response},
};
use serde::{Serialize, de::DeserializeOwned};

use super::api::ApiResponse;

const XML_CONTENT_TYPE: &str = "application/xml";
const INTERNAL_ERROR_XML: &str =
    "<response><code>internal_error</code><message>internal server error</message></response>";

#[derive(Debug, Clone, Copy, Default)]
#[must_use]
pub struct Xml<T>(pub T);

impl<T, S> FromRequest<S> for Xml<T>
where
    T: DeserializeOwned,
    S: Send + Sync,
{
    type Rejection = Response;

    async fn from_request(req: Request, state: &S) -> Result<Self, Self::Rejection> {
        if !xml_content_type(req.headers()) {
            return Err(xml_error(
                StatusCode::UNSUPPORTED_MEDIA_TYPE,
                "expected content-type application/xml",
            ));
        }

        let bytes = Bytes::from_request(req, state).await.map_err(|error| {
            let status = error.into_response().status();
            xml_error(status, "failed to read request body")
        })?;

        Self::from_bytes(&bytes)
    }
}

impl<T> Xml<T>
where
    T: DeserializeOwned,
{
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, Response> {
        let body = std::str::from_utf8(bytes)
            .map_err(|_| xml_error(StatusCode::BAD_REQUEST, "request body must be valid UTF-8"))?;

        quick_xml::de::from_str(body)
            .map(Self)
            .map_err(|_| xml_error(StatusCode::BAD_REQUEST, "request body must be valid XML"))
    }
}

impl<T> From<T> for Xml<T> {
    fn from(inner: T) -> Self {
        Self(inner)
    }
}

impl<T> IntoResponse for Xml<T>
where
    T: Serialize,
{
    fn into_response(self) -> Response {
        match quick_xml::se::to_string(&self.0) {
            Ok(body) => (
                [(
                    header::CONTENT_TYPE,
                    HeaderValue::from_static(XML_CONTENT_TYPE),
                )],
                body,
            )
                .into_response(),
            Err(error) => {
                tracing::error!(error = %error, "failed to serialize XML response");
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    [(
                        header::CONTENT_TYPE,
                        HeaderValue::from_static(XML_CONTENT_TYPE),
                    )],
                    INTERNAL_ERROR_XML,
                )
                    .into_response()
            }
        }
    }
}

fn xml_content_type(headers: &HeaderMap) -> bool {
    let Some(content_type) = headers.get(header::CONTENT_TYPE) else {
        return false;
    };

    let Ok(content_type) = content_type.to_str() else {
        return false;
    };

    let media_type = content_type
        .split(';')
        .next()
        .unwrap_or_default()
        .trim()
        .to_ascii_lowercase();

    matches!(media_type.as_str(), "application/xml" | "text/xml") || media_type.ends_with("+xml")
}

fn xml_error(status: StatusCode, message: impl Into<String>) -> Response {
    let body = match status {
        StatusCode::UNSUPPORTED_MEDIA_TYPE => ApiResponse::unsupported_media_type(message),
        status if status.is_client_error() => ApiResponse::bad_request(message),
        _ => ApiResponse::internal_error(),
    };

    (status, Xml(body)).into_response()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shared::api::{ApiPayload, ApiRequest, ApiResponse};

    #[test]
    fn parses_common_xml_request_body() {
        let Xml(request) = Xml::<ApiRequest>::from_bytes(
            br#"<request><payload><name>Ada Lovelace</name><email>ada@example.com</email></payload></request>"#,
        )
        .expect("valid XML should parse");
        let payload = request.into_payload();

        assert_eq!(payload.require_name().expect("name"), "Ada Lovelace");
        assert_eq!(payload.require_email().expect("email"), "ada@example.com");
    }

    #[test]
    fn reports_missing_mandatory_payload_field() {
        let Xml(request) = Xml::<ApiRequest>::from_bytes(
            br#"<request><payload><email>ada@example.com</email></payload></request>"#,
        )
        .expect("valid XML should parse");

        let error = request
            .into_payload()
            .require_name()
            .expect_err("name should be mandatory here");

        assert_eq!(error.to_string(), "name is required");
    }

    #[test]
    fn serializes_common_xml_response_body() {
        let response = ApiResponse::success(
            "user registered",
            ApiPayload::new()
                .with_id("user-1")
                .with_name("Ada Lovelace")
                .with_email("ada@example.com"),
        );

        let body = quick_xml::se::to_string(&response).expect("response should serialize");

        assert!(body.starts_with("<response>"));
        assert!(body.contains("<code>success</code>"));
        assert!(body.contains("<payload>"));
    }

    #[test]
    fn accepts_xml_content_types() {
        let mut headers = HeaderMap::new();

        headers.insert(
            header::CONTENT_TYPE,
            HeaderValue::from_static("application/xml; charset=utf-8"),
        );
        assert!(xml_content_type(&headers));

        headers.insert(
            header::CONTENT_TYPE,
            HeaderValue::from_static("application/problem+xml"),
        );
        assert!(xml_content_type(&headers));
    }

    #[test]
    fn rejects_non_xml_content_type() {
        let mut headers = HeaderMap::new();

        headers.insert(
            header::CONTENT_TYPE,
            HeaderValue::from_static("application/json"),
        );

        assert!(!xml_content_type(&headers));
    }
}
