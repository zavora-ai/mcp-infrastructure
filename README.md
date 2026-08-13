# Infrastructure MCP Server

[![Crates.io](https://img.shields.io/crates/v/mcp-infrastructure.svg)](https://crates.io/crates/mcp-infrastructure)
[![License](https://img.shields.io/badge/license-Apache--2.0-blue.svg)](LICENSE)
[![ADK-Rust Enterprise](https://img.shields.io/badge/ADK--Rust-Enterprise-purple.svg)](https://enterprise.adk-rust.com)

Cloud infrastructure management for AI agents — deploy, scale, rollback, DNS, secrets, containers, environments, costs, and health monitoring. 24 tools with Kubernetes, Vercel, Railway, Fly.io, and Custom API backends.

## Tools (24)

### Services (5)

| Tool | Purpose | Risk |
|------|---------|------|
| `list_services` | All deployed services with status | read_only |
| `get_service` | Service details: replicas, image, URL | read_only |
| `get_logs` | Service logs (last N lines or since) | read_only |
| `get_resources` | CPU, memory, network usage | read_only |
| `get_deploy_history` | Deployment history | read_only |

### Deployments (4)

| Tool | Purpose | Risk |
|------|---------|------|
| `deploy` | Deploy service (new image/tag) | **production_write** |
| `scale` | Scale to N replicas | production_write |
| `rollback` | Rollback to previous version | production_write |
| `restart` | Rolling restart | production_write |

### DNS (3)

| Tool | Purpose | Risk |
|------|---------|------|
| `list_dns` | List DNS records for domain | read_only |
| `set_dns` | Create/update DNS record | production_write |
| `delete_dns` | Delete DNS record | destructive |

### Secrets & Env Vars (4)

| Tool | Purpose | Risk |
|------|---------|------|
| `list_secrets` | List secrets (names only, not values) | read_only |
| `set_secret` | Set a secret/env var | internal_write |
| `delete_secret` | Delete a secret | destructive |
| `rotate_secret` | Generate new secret value | internal_write |

### Environments (3)

| Tool | Purpose | Risk |
|------|---------|------|
| `list_environments` | List envs (prod, staging, dev) | read_only |
| `get_environment` | Env details: services, URLs | read_only |
| `promote` | Promote staging → production | **production_write** |

### Containers & Health (3)

| Tool | Purpose | Risk |
|------|---------|------|
| `list_containers` | Running containers/pods | read_only |
| `get_cluster_health` | Platform health overview | read_only |
| `get_costs` | Cost breakdown by service/env | read_only |

### Domains & SSL (2)

| Tool | Purpose | Risk |
|------|---------|------|
| `list_domains` | Custom domains + SSL status | read_only |
| `add_domain` | Add custom domain | internal_write |

## Installation

```bash
cargo install mcp-infrastructure
```

## Configuration

| Backend | Env Vars | Best for |
|---------|----------|----------|
| **Kubernetes** | `KUBERNETES_API_URL` + `KUBERNETES_TOKEN` | Self-hosted, EKS, GKE, AKS |
| **Vercel** | `VERCEL_TOKEN` | Serverless, frontend, Next.js |
| **Railway** | `RAILWAY_TOKEN` | Full-stack apps, databases |
| **Fly.io** | `FLY_API_TOKEN` | Edge compute, containers |
| **Custom API** | `INFRA_API_URL` + `INFRA_API_KEY` | Your own platform |

## Client Configuration

```json
{
  "mcpServers": {
    "infrastructure": {
      "command": "mcp-infrastructure",
      "args": [],
      "env": {
        "VERCEL_TOKEN": "your-token"
      }
    }
  }
}
```

## Usage Examples

### Deploy
```
"Deploy the API service with the latest image"
→ deploy(service="api", tag="latest", environment="staging")
```

### Scale for traffic
```
"Scale the web service to 5 replicas"
→ scale(service="web", replicas=5)
```

### Investigate issues
```
"Why is the API slow?"
→ get_logs(service="api", lines=100)
→ get_resources(service="api") — check CPU/memory
→ list_containers(service="api") — check pod health
```

### Promote to production
```
"Promote staging to production"
→ promote(service="api", environment="staging")
```

### Manage secrets
```
"Rotate the database password"
→ rotate_secret(name="DATABASE_URL", environment="production")
```

## Governance

- `deploy`, `scale`, `rollback`, `promote` — **production_write** (affects live traffic)
- `delete_dns`, `delete_secret` — **destructive** (cannot undo)
- `set_secret` — internal_write (doesn't affect traffic directly)
- All read operations — safe, no side effects

## License

Apache-2.0

---

Part of the [ADK-Rust Enterprise](https://enterprise.adk-rust.com) MCP server ecosystem.

Built with ❤️ by [Zavora AI](https://zavora.ai)

## rmcp and MCP compatibility

This server is built with [`rmcp` 3.1.2](https://github.com/modelcontextprotocol/rust-sdk/releases/tag/rmcp-v3.1.2) and requires Rust 1.94.1 or newer. The rmcp 3 rollout retains legacy MCP initialization compatibility and targets MCP protocol revisions `2025-11-25` and `2026-07-28`.

## MCP 2026-07-28 rollout (P2 high-impact)

This server uses `rmcp` 3.1.2 and `adk-mcp-sdk` 0.2 with a minimum supported
Rust version of **1.94.1**. It accepts stateless MCP 2026 requests with
per-request protocol, client identity, and capability metadata while retaining
the legacy MCP 2025-11-25 initialize flow for ordinary tools.

- **Tasks:** `get_deploy_history`
- **MRTR approvals:** `get_deploy_history`, `deploy`, `rollback`, `restart`, `set_dns`, `delete_dns`, `set_secret`, `delete_secret`, `rotate_secret`, `promote`, `add_domain`
- **Discovery and routing:** rmcp serves on-demand discovery and validates the
  per-request protocol envelope; HTTP deployments can route with `Mcp-Method`
  and `Mcp-Name`. The packaged binary currently uses stdio.
- **Caching:** `tools/list` returns a public `ttlMs` of 60,000 for MCP 2026;
  rmcp omits the cache fields for legacy clients.
- **Deprecated extensions:** this server does not add new Roots, Sampling, or
  dynamic client-registration dependencies.

Protected tools require `MCP_REQUEST_STATE_KEY` with at least 32 high-entropy
bytes. All replicas must share that key so sealed approval state can resume on
another instance. Approval state is bound to the client identity, tool, and
arguments and expires after two minutes. Missing identity, invalid state,
rejection, or legacy protocol use fails closed. Task records are process-local
for the current stdio runtime; use a durable task store before deploying the
server behind scale-to-zero HTTP infrastructure.
