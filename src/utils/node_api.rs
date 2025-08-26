use crate::config::node_api::NodeApiConfig;
use anyhow::Result;
use reqwest::{Client, StatusCode};
use serde::de::DeserializeOwned;
use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct Resource<T> {
    // REST returns: { "type": "...", "data": { ... } }
    #[serde(default)]
    pub r#type: String,
    pub data: T,
}

pub struct NodeApi {
    client: Client,
    config: NodeApiConfig,
}

impl NodeApi {
    pub fn new(config: NodeApiConfig) -> Self {
        Self {
            client: Client::builder()
                .timeout(std::time::Duration::from_secs(30))
                .build()
                .expect("Failed to build HTTP client"),
            config,
        }
    }

    async fn execute_get_request<T: DeserializeOwned>(&self, path: &str) -> Result<Option<T>> {
        let url = self.config.api_address.join(path).unwrap();
        let resp = self
            .client
            .get(url.clone())
            .header("Accept", "application/json")
            .header(
                "Authorization",
                format!("Bearer {}", self.config.auth_token),
            )
            .send()
            .await?;

        match resp.status() {
            StatusCode::OK => Ok(Some(resp.json::<T>().await?)),
            StatusCode::NOT_FOUND => Ok(None),
            status => {
                let body = resp.text().await.unwrap_or_default();
                let truncated = match body.len() {
                    len if len > 500 => format!("{}... (truncated)", &body[..500]),
                    _ => body,
                };
                anyhow::bail!("unexpected status {} from {}: {}", status, url, truncated)
            }
        }
    }

    pub async fn get_account_resource<T: DeserializeOwned>(
        &self,
        account: &str,
        resouce: &str,
    ) -> Result<Option<Resource<T>>> {
        let path = format!("/v1/accounts/{}/resource/{}", account, resouce);
        self.execute_get_request(&path).await
    }
}
