use anyhow::{Result, bail};
use reqwest::Client;
use serde_json::Value;

#[derive(Clone)]
pub struct ApiClient {
    pub http: Client,
    pub base_url: String,
    pub auth_header: String,
}

impl ApiClient {
    pub async fn get(&self, path: &str) -> Result<Value> {
        let resp = self.http.get(format!("{}{}", self.base_url, path))
            .header("Authorization", &self.auth_header)
            .send().await?;
        if !resp.status().is_success() { bail!("API {}: {}", resp.status(), resp.text().await?); }
        Ok(resp.json().await?)
    }
    pub async fn post(&self, path: &str, body: &Value) -> Result<Value> {
        let resp = self.http.post(format!("{}{}", self.base_url, path))
            .header("Authorization", &self.auth_header)
            .json(body).send().await?;
        if !resp.status().is_success() { bail!("API {}: {}", resp.status(), resp.text().await?); }
        Ok(resp.json().await?)
    }
    pub async fn patch(&self, path: &str, body: &Value) -> Result<Value> {
        let resp = self.http.patch(format!("{}{}", self.base_url, path))
            .header("Authorization", &self.auth_header)
            .json(body).send().await?;
        if !resp.status().is_success() { bail!("API {}: {}", resp.status(), resp.text().await?); }
        Ok(resp.json().await?)
    }
    pub async fn delete(&self, path: &str) -> Result<Value> {
        let resp = self.http.delete(format!("{}{}", self.base_url, path))
            .header("Authorization", &self.auth_header)
            .send().await?;
        if !resp.status().is_success() { bail!("API {}: {}", resp.status(), resp.text().await?); }
        Ok(resp.json().await?)
    }
}

#[derive(Clone)]
pub struct InfraBackend { pub api: ApiClient, pub provider: String }

impl InfraBackend {
    pub fn from_env() -> Result<Self> {
        // Kubernetes
        if let Ok(url) = std::env::var("KUBERNETES_API_URL") {
            let token = std::env::var("KUBERNETES_TOKEN").unwrap_or_default();
            tracing::info!("Infrastructure backend: Kubernetes");
            return Ok(Self { api: ApiClient { http: Client::new(), base_url: url.trim_end_matches('/').into(), auth_header: format!("Bearer {}", token) }, provider: "kubernetes".into() });
        }
        // Vercel
        if let Ok(token) = std::env::var("VERCEL_TOKEN") {
            tracing::info!("Infrastructure backend: Vercel");
            return Ok(Self { api: ApiClient { http: Client::new(), base_url: "https://api.vercel.com".into(), auth_header: format!("Bearer {}", token) }, provider: "vercel".into() });
        }
        // Railway
        if let Ok(token) = std::env::var("RAILWAY_TOKEN") {
            tracing::info!("Infrastructure backend: Railway");
            return Ok(Self { api: ApiClient { http: Client::new(), base_url: "https://backboard.railway.app/graphql/v2".into(), auth_header: format!("Bearer {}", token) }, provider: "railway".into() });
        }
        // Fly.io
        if let Ok(token) = std::env::var("FLY_API_TOKEN") {
            tracing::info!("Infrastructure backend: Fly.io");
            return Ok(Self { api: ApiClient { http: Client::new(), base_url: "https://api.machines.dev/v1".into(), auth_header: format!("Bearer {}", token) }, provider: "fly".into() });
        }
        // Custom API
        if let Ok(url) = std::env::var("INFRA_API_URL") {
            let key = std::env::var("INFRA_API_KEY").unwrap_or_default();
            tracing::info!("Infrastructure backend: Custom API");
            return Ok(Self { api: ApiClient { http: Client::new(), base_url: url.trim_end_matches('/').into(), auth_header: format!("Bearer {}", key) }, provider: "custom".into() });
        }
        bail!("No infra backend. Set KUBERNETES_API_URL, VERCEL_TOKEN, RAILWAY_TOKEN, FLY_API_TOKEN, or INFRA_API_URL")
    }
}
