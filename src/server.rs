use crate::client::InfraBackend;
use rmcp::{handler::server::wrapper::Parameters, schemars, tool, tool_router};
use serde_json::json;

#[derive(Debug, serde::Deserialize, schemars::JsonSchema)]
pub struct EmptyInput {}
#[derive(Debug, serde::Deserialize, schemars::JsonSchema)]
pub struct NameInput { pub name: String }
#[derive(Debug, serde::Deserialize, schemars::JsonSchema)]
pub struct ServiceInput { pub service: String, pub environment: Option<String> }
#[derive(Debug, serde::Deserialize, schemars::JsonSchema)]
pub struct DeployInput { pub service: String, pub image: Option<String>, pub tag: Option<String>, pub environment: Option<String>, pub env_vars: Option<serde_json::Value> }
#[derive(Debug, serde::Deserialize, schemars::JsonSchema)]
pub struct ScaleInput { pub service: String, pub replicas: u32, pub environment: Option<String> }
#[derive(Debug, serde::Deserialize, schemars::JsonSchema)]
pub struct RollbackInput { pub service: String, pub version: Option<String> }
#[derive(Debug, serde::Deserialize, schemars::JsonSchema)]
pub struct DnsInput { pub domain: String, pub record_type: Option<String>, pub value: Option<String>, pub ttl: Option<u32> }
#[derive(Debug, serde::Deserialize, schemars::JsonSchema)]
pub struct SecretInput { pub name: String, pub value: Option<String>, pub environment: Option<String> }
#[derive(Debug, serde::Deserialize, schemars::JsonSchema)]
pub struct LogsInput { pub service: String, pub lines: Option<u32>, pub since: Option<String> }
#[derive(Debug, serde::Deserialize, schemars::JsonSchema)]
pub struct EnvFilterInput { pub environment: Option<String> }

#[derive(Clone)]
pub struct InfraServer { pub backend: InfraBackend }

fn r(result: Result<serde_json::Value, anyhow::Error>) -> String {
    match result { Ok(v) => serde_json::to_string_pretty(&v).unwrap(), Err(e) => format!("Error: {}", e) }
}

#[tool_router]
impl InfraServer {
    // === Services (5) ===

    #[tool(description = "List all deployed services/apps with status")]
    async fn list_services(&self, Parameters(input): Parameters<EnvFilterInput>) -> String {
        let mut path = "/services?".to_string();
        if let Some(e) = &input.environment { path.push_str(&format!("environment={}&", e)); }
        r(self.backend.api.get(&path).await)
    }

    #[tool(description = "Get service details: status, replicas, image, resources, URL")]
    async fn get_service(&self, Parameters(input): Parameters<ServiceInput>) -> String {
        let mut path = format!("/services/{}", input.service);
        if let Some(e) = &input.environment { path.push_str(&format!("?environment={}", e)); }
        r(self.backend.api.get(&path).await)
    }

    #[tool(description = "Get service logs (last N lines or since timestamp)")]
    async fn get_logs(&self, Parameters(input): Parameters<LogsInput>) -> String {
        let mut path = format!("/services/{}/logs?", input.service);
        if let Some(n) = input.lines { path.push_str(&format!("lines={}&", n)); }
        if let Some(s) = &input.since { path.push_str(&format!("since={}&", s)); }
        r(self.backend.api.get(&path).await)
    }

    #[tool(description = "Get service resource usage: CPU, memory, network")]
    async fn get_resources(&self, Parameters(input): Parameters<ServiceInput>) -> String {
        r(self.backend.api.get(&format!("/services/{}/resources", input.service)).await)
    }

    #[tool(description = "Get deployment history for a service")]
    async fn get_deploy_history(&self, Parameters(input): Parameters<ServiceInput>) -> String {
        r(self.backend.api.get(&format!("/services/{}/deployments", input.service)).await)
    }

    // === Deployments (4) ===

    #[tool(description = "Deploy a service (new image/tag or redeploy current)")]
    async fn deploy(&self, Parameters(input): Parameters<DeployInput>) -> String {
        r(self.backend.api.post("/deployments", &json!({
            "service": input.service, "image": input.image, "tag": input.tag,
            "environment": input.environment, "env_vars": input.env_vars
        })).await)
    }

    #[tool(description = "Scale a service to N replicas")]
    async fn scale(&self, Parameters(input): Parameters<ScaleInput>) -> String {
        r(self.backend.api.post(&format!("/services/{}/scale", input.service), &json!({
            "replicas": input.replicas, "environment": input.environment
        })).await)
    }

    #[tool(description = "Rollback a service to a previous version")]
    async fn rollback(&self, Parameters(input): Parameters<RollbackInput>) -> String {
        r(self.backend.api.post(&format!("/services/{}/rollback", input.service), &json!({"version": input.version})).await)
    }

    #[tool(description = "Restart a service (zero-downtime rolling restart)")]
    async fn restart(&self, Parameters(input): Parameters<ServiceInput>) -> String {
        r(self.backend.api.post(&format!("/services/{}/restart", input.service), &json!({})).await)
    }

    // === DNS (3) ===

    #[tool(description = "List DNS records for a domain")]
    async fn list_dns(&self, Parameters(input): Parameters<NameInput>) -> String {
        r(self.backend.api.get(&format!("/dns/{}",  input.name)).await)
    }

    #[tool(description = "Create or update a DNS record")]
    async fn set_dns(&self, Parameters(input): Parameters<DnsInput>) -> String {
        r(self.backend.api.post("/dns", &json!({
            "domain": input.domain, "type": input.record_type.unwrap_or("A".into()),
            "value": input.value, "ttl": input.ttl.unwrap_or(300)
        })).await)
    }

    #[tool(description = "Delete a DNS record")]
    async fn delete_dns(&self, Parameters(input): Parameters<DnsInput>) -> String {
        r(self.backend.api.delete(&format!("/dns/{}?type={}&value={}", input.domain, input.record_type.unwrap_or("A".into()), input.value.unwrap_or_default())).await)
    }

    // === Secrets & Env Vars (4) ===

    #[tool(description = "List secrets/env vars for a service or environment")]
    async fn list_secrets(&self, Parameters(input): Parameters<ServiceInput>) -> String {
        let mut path = format!("/services/{}/secrets", input.service);
        if let Some(e) = &input.environment { path.push_str(&format!("?environment={}", e)); }
        r(self.backend.api.get(&path).await)
    }

    #[tool(description = "Set a secret/env var")]
    async fn set_secret(&self, Parameters(input): Parameters<SecretInput>) -> String {
        r(self.backend.api.post("/secrets", &json!({
            "name": input.name, "value": input.value, "environment": input.environment
        })).await)
    }

    #[tool(description = "Delete a secret/env var")]
    async fn delete_secret(&self, Parameters(input): Parameters<SecretInput>) -> String {
        r(self.backend.api.delete(&format!("/secrets/{}?environment={}", input.name, input.environment.unwrap_or("production".into()))).await)
    }

    #[tool(description = "Rotate a secret (generate new value)")]
    async fn rotate_secret(&self, Parameters(input): Parameters<SecretInput>) -> String {
        r(self.backend.api.post(&format!("/secrets/{}/rotate", input.name), &json!({"environment": input.environment})).await)
    }

    // === Environments (3) ===

    #[tool(description = "List environments (production, staging, development)")]
    async fn list_environments(&self, Parameters(_): Parameters<EmptyInput>) -> String {
        r(self.backend.api.get("/environments").await)
    }

    #[tool(description = "Get environment details: services, status, URL")]
    async fn get_environment(&self, Parameters(input): Parameters<NameInput>) -> String {
        r(self.backend.api.get(&format!("/environments/{}", input.name)).await)
    }

    #[tool(description = "Promote a deployment from one environment to another")]
    async fn promote(&self, Parameters(input): Parameters<DeployInput>) -> String {
        r(self.backend.api.post("/promote", &json!({
            "service": input.service, "from": input.environment.unwrap_or("staging".into()), "to": "production"
        })).await)
    }

    // === Containers & Health (3) ===

    #[tool(description = "List running containers/pods for a service")]
    async fn list_containers(&self, Parameters(input): Parameters<ServiceInput>) -> String {
        r(self.backend.api.get(&format!("/services/{}/containers", input.service)).await)
    }

    #[tool(description = "Get cluster/platform health overview")]
    async fn get_cluster_health(&self, Parameters(_): Parameters<EmptyInput>) -> String {
        r(self.backend.api.get("/health").await)
    }

    #[tool(description = "Get cost breakdown by service and environment")]
    async fn get_costs(&self, Parameters(input): Parameters<EnvFilterInput>) -> String {
        let mut path = "/costs?".to_string();
        if let Some(e) = &input.environment { path.push_str(&format!("environment={}&", e)); }
        r(self.backend.api.get(&path).await)
    }

    // === Domains & SSL (2) ===

    #[tool(description = "List custom domains with SSL status")]
    async fn list_domains(&self, Parameters(_): Parameters<EmptyInput>) -> String {
        r(self.backend.api.get("/domains").await)
    }

    #[tool(description = "Add a custom domain to a service")]
    async fn add_domain(&self, Parameters(input): Parameters<DnsInput>) -> String {
        r(self.backend.api.post("/domains", &json!({"domain": input.domain})).await)
    }
}

adk_mcp_sdk::mcp_2026_server! {
    server: InfraServer,
    task_tools: ["get_deploy_history"],
    approval_tools: ["get_deploy_history", "deploy", "rollback", "restart", "set_dns", "delete_dns", "set_secret", "delete_secret", "rotate_secret", "promote", "add_domain"],
    cache_ttl_ms: 60_000,
}
