use reqwest::{Client, Method, Response};
use serde::de::DeserializeOwned;
use serde::Serialize;

use crate::config::{get_api_key, BASE_URL};

use super::error::ApiError;

pub struct ApolloClient {
    client: Client,
    api_key: String,
}

impl ApolloClient {
    pub fn new() -> Result<Self, ApiError> {
        let api_key = get_api_key().map_err(ApiError::Config)?;
        let client = Client::new();
        Ok(Self { client, api_key })
    }

    #[allow(dead_code)]
    pub fn with_api_key(api_key: String) -> Self {
        Self {
            client: Client::new(),
            api_key,
        }
    }

    fn url(&self, path: &str) -> String {
        format!("{}{}", BASE_URL, path)
    }

    pub async fn get<T: DeserializeOwned>(&self, path: &str) -> Result<T, ApiError> {
        self.request(Method::GET, path, Option::<&()>::None).await
    }

    #[allow(dead_code)]
    pub async fn get_with_query<T: DeserializeOwned, Q: Serialize>(
        &self,
        path: &str,
        query: &Q,
    ) -> Result<T, ApiError> {
        let url = self.url(path);
        let response = self
            .client
            .get(&url)
            .header("X-Api-Key", &self.api_key)
            .header("Content-Type", "application/json")
            .query(query)
            .send()
            .await?;

        self.handle_response(response).await
    }

    pub async fn post<T: DeserializeOwned, B: Serialize>(
        &self,
        path: &str,
        body: &B,
    ) -> Result<T, ApiError> {
        self.request(Method::POST, path, Some(body)).await
    }

    pub async fn patch<T: DeserializeOwned, B: Serialize>(
        &self,
        path: &str,
        body: &B,
    ) -> Result<T, ApiError> {
        self.request(Method::PATCH, path, Some(body)).await
    }

    pub async fn put<T: DeserializeOwned, B: Serialize>(
        &self,
        path: &str,
        body: &B,
    ) -> Result<T, ApiError> {
        self.request(Method::PUT, path, Some(body)).await
    }

    #[allow(dead_code)]
    pub async fn delete<T: DeserializeOwned>(&self, path: &str) -> Result<T, ApiError> {
        self.request(Method::DELETE, path, Option::<&()>::None)
            .await
    }

    async fn request<T: DeserializeOwned, B: Serialize>(
        &self,
        method: Method,
        path: &str,
        body: Option<&B>,
    ) -> Result<T, ApiError> {
        let url = self.url(path);
        let mut request = self
            .client
            .request(method, &url)
            .header("X-Api-Key", &self.api_key)
            .header("Content-Type", "application/json");

        if let Some(body) = body {
            request = request.json(body);
        }

        let response = request.send().await?;
        self.handle_response(response).await
    }

    async fn handle_response<T: DeserializeOwned>(&self, response: Response) -> Result<T, ApiError> {
        let status = response.status();
        let body = response.text().await?;

        if !status.is_success() {
            // Try to parse error response from Apollo
            if let Ok(error_value) = serde_json::from_str::<serde_json::Value>(&body) {
                let message = error_value
                    .get("message")
                    .or_else(|| error_value.get("error"))
                    .and_then(|v| v.as_str())
                    .unwrap_or("Unknown error")
                    .to_string();

                return Err(ApiError::Api {
                    code: status.as_str().to_string(),
                    message,
                });
            }

            return Err(ApiError::Api {
                code: status.as_str().to_string(),
                message: body,
            });
        }

        serde_json::from_str(&body).map_err(ApiError::Json)
    }

    /// Make a raw request returning the JSON value directly (for pass-through)
    pub async fn raw_post(
        &self,
        path: &str,
        body: &serde_json::Value,
    ) -> Result<serde_json::Value, ApiError> {
        self.post(path, body).await
    }

    pub async fn raw_get(&self, path: &str) -> Result<serde_json::Value, ApiError> {
        self.get(path).await
    }

    pub async fn raw_patch(
        &self,
        path: &str,
        body: &serde_json::Value,
    ) -> Result<serde_json::Value, ApiError> {
        self.patch(path, body).await
    }

    pub async fn raw_put(
        &self,
        path: &str,
        body: &serde_json::Value,
    ) -> Result<serde_json::Value, ApiError> {
        self.put(path, body).await
    }

    #[allow(dead_code)]
    pub async fn raw_delete(&self, path: &str) -> Result<serde_json::Value, ApiError> {
        self.delete(path).await
    }
}
