use anyhow::{Context, Result, anyhow};
use quick_xml::{de::from_str, se::to_string};
use reqwest::{Client, Method, header::HeaderMap};
use serde::{Serialize, de::DeserializeOwned};
use std::time::Duration;
use std::time::Instant;

use crate::infrastructure::config::settings::HttpClientConfig;

#[derive(Clone)]
pub struct ExternalClient {
    client: Client,
}

impl ExternalClient {
    pub fn new(cfg: &HttpClientConfig) -> Result<Self> {
        Ok(Self {
            client: Self::build_http_client(cfg)?,
        })
    }

    fn build_http_client(cfg: &HttpClientConfig) -> Result<Client> {
        Ok(Client::builder()
            .connect_timeout(Duration::from_secs(cfg.connect_timeout_secs))
            .timeout(Duration::from_secs(cfg.request_timeout_secs))
            .pool_idle_timeout(Duration::from_secs(cfg.pool_idle_timeout_secs))
            .pool_max_idle_per_host(cfg.max_idle_per_hosts)
            .build()?)
    }

    pub async fn execute<Req, Res>(
        &self,
        method: Method,
        url: &str,
        payload: Option<&Req>,
        headers: Option<HeaderMap>,
    ) -> Result<Res>
    where
        Req: Serialize + ?Sized,
        Res: DeserializeOwned,
    {
        let method_name = method.as_str().to_owned();

        let mut request = self.client.request(method, url);

        if let Some(headers) = headers {
            request = request.headers(headers);
        }

        if let Some(body) = payload {
            let xml = to_string(body)?;

            request = request.header("Content-Type", "application/xml").body(xml);
        }

        let start = Instant::now();

        let response = match request.send().await {
            Ok(response) => response,
            Err(error) => {
                tracing::error!(
                    method = %method_name,
                    url = url,
                    latency_ms = start.elapsed().as_millis(),
                    error = %error,
                    "external api failed"
                );

                return Err(error.into());
            }
        };

        let latency = start.elapsed();
        let status = response.status();

        tracing::info!(
            method = %method_name,
            url = url,
            status = status.as_u16(),
            latency_ms = latency.as_millis(),
            "external api completed"
        );

        let body = response.text().await?;

        if !status.is_success() {
            tracing::warn!(
                method = %method_name,
                url = url,
                status = status.as_u16(),
                latency_ms = latency.as_millis(),
                response_body = %body,
                "external api returned non-success status"
            );

            return Err(anyhow!("status={}, body={}", status, body));
        }

        let result: Res = from_str(&body).context("failed to deserialize xml response")?;

        Ok(result)
    }
}
