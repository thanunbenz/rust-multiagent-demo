# Multi-Agent Demo: Building test-api Project

Step-by-step demo showing how to build this Rust Actix-web API using claude-flow multi-agent coordination.

## Project Overview

**test-api**: REST API with Users and Products resources using Rust, Actix-web, and MySQL.

## Quick Start

```bash
# Clone or create project
mkdir test-api && cd test-api

# Initialize claude-flow
npx @claude-flow/cli@latest init --wizard
```

## Demo Flow

### Step 1: Initialize Swarm

```bash
# Setup hierarchical swarm for coordinated development
npx @claude-flow/cli@latest swarm init \
  --topology hierarchical \
  --max-agents 6 \
  --strategy specialized \
  --consensus raft

# Verify swarm status
npx @claude-flow/cli@latest swarm status
```

**Output:**
```
Swarm initialized successfully
- Topology: hierarchical
- Max Agents: 6
- Strategy: specialized
- Consensus: raft
- Status: ready
```

### Step 2: Spawn Multi-Agent Team (Single Message)

```typescript
// Spawn all agents in parallel - ONE MESSAGE ONLY
Agent({
  description: "Setup Rust project",
  prompt: `Create Cargo.toml for Rust API project with:
- actix-web 4
- actix-cors 0.7
- serde with derive
- sqlx with MySQL
- dotenv
- env_logger
Save to /Users/sumbenz/workspace/test-api/Cargo.toml`,
  subagent_type: "coder",
  name: "rust-setup",
  run_in_background: true
})

Agent({
  description: "Create database models",
  prompt: `Create Rust models for:
- User (id, name, email, created_at)
- Product (id, name, description, price, stock, created_at)
Use SQLx and Serde. Save to src/models/`,
  subagent_type: "coder",
  name: "model-coder",
  run_in_background: true
})

Agent({
  description: "Create API handlers",
  prompt: `Create Actix-web handlers for:
- User CRUD endpoints
- Product CRUD endpoints
- Health check endpoint
Save to src/handlers/`,
  subagent_type: "coder",
  name: "handler-coder",
  run_in_background: true
})

Agent({
  description: "Setup database layer",
  prompt: `Create database module with:
- MySQL connection pool using SQLx
- Table migrations for users and products
Save to src/db.rs`,
  subagent_type: "coder",
  name: "db-coder",
  run_in_background: true
})

Agent({
  description: "Write tests",
  prompt: `Create integration tests for:
- User endpoints
- Product endpoints
Save to tests/`,
  subagent_type: "tester",
  name: "test-writer",
  run_in_background: true
})

Agent({
  description: "Create docker-compose",
  prompt: `Create docker-compose.yml with MySQL 8.0 service`,
  subagent_type: "coder",
  name: "docker-setup",
  run_in_background: true
})
```

**IMPORTANT:** After spawning, STOP. Wait for agents to return results.

### Step 3: Review Results

When all agents complete, review the generated code:

```bash
# Check swarm status
npx @claude-flow/cli@latest swarm status

# View performance metrics
npx @claude-flow/cli@latest hooks metrics
```

**Expected Output:**
```
Agent Results:
✓ rust-setup: Created Cargo.toml
✓ model-coder: Created src/models/user.rs, src/models/product.rs
✓ handler-coder: Created src/handlers/user.rs, src/handlers/product.rs
✓ db-coder: Created src/db.rs
✓ test-writer: Created tests/user_tests.rs, tests/product_tests.rs
✓ docker-setup: Created docker-compose.yml

Performance:
- Total time: 45s
- Parallel execution: 6 agents
- Cost: $0.12 (3 Haiku, 3 Sonnet)
```

### Step 4: Store Patterns (Learning)

```bash
# Store the successful pattern for future use
npx @claude-flow/cli@latest memory store \
  --key "rust-api-pattern" \
  --value "Actix-web with SQLx MySQL, CRUD endpoints, hierarchical swarm with 6 agents" \
  --namespace "patterns" \
  --tags "rust,api,actix-web,mysql"

# Store architectural decision
npx @claude-flow/cli@latest memory store \
  --key "api-architecture" \
  --value "Domain-driven design with handlers, models, db layers. Files under 500 lines." \
  --namespace "architecture"
```

### Step 5: Run the Project

```bash
# Start MySQL
docker-compose up -d

# Create .env file
echo "DATABASE_URL=mysql://root:password@localhost:3306/testdb" > .env

# Build and run
cargo build
cargo run
```

**Server starts at:** http://127.0.0.1:8080

### Step 6: Test the API

```bash
# Health check
curl http://127.0.0.1:8080/health

# Create user
curl -X POST http://127.0.0.1:8080/users \
  -H "Content-Type: application/json" \
  -d '{"name":"John Doe","email":"john@example.com"}'

# List users
curl http://127.0.0.1:8080/users

# Create product
curl -X POST http://127.0.0.1:8080/products \
  -H "Content-Type: application/json" \
  -d '{"name":"Laptop","description":"MacBook Pro","price":2999.99,"stock":10}'

# List products
curl http://127.0.0.1:8080/products
```

## Advanced Patterns

### Pattern 1: Code Review Swarm

```bash
# Initialize review swarm
npx @claude-flow/cli@latest swarm init --topology mesh --max-agents 4

# Spawn reviewers in parallel
Agent({ subagent_type: "security-auditor", prompt: "Review for security", run_in_background: true })
Agent({ subagent_type: "reviewer", prompt: "Review code quality", run_in_background: true })
Agent({ subagent_type: "tester", prompt: "Check test coverage", run_in_background: true })
Agent({ subagent_type: "performance-engineer", prompt: "Check performance", run_in_background: true })
```

### Pattern 2: Iterative Development

```bash
# First iteration: Core features
npx @claude-flow/cli@latest task create \
  --title "Core API" \
  --description "Users and Products CRUD"

# Second iteration: Add features
npx @claude-flow/cli@latest task create \
  --title "Authentication" \
  --description "JWT auth middleware"

# Third iteration: Optimize
npx @claude-flow/cli@latest task create \
  --title "Performance" \
  --description "Add caching and connection pooling"
```

### Pattern 3: Memory-Driven Development

```bash
# Search for similar patterns
npx @claude-flow/cli@latest memory search \
  --query "rust api authentication" \
  --namespace "patterns"

# Retrieve specific pattern
npx @claude-flow/cli@latest memory retrieve \
  --key "jwt-auth-pattern" \
  --namespace "patterns"

# Use in agent prompt
Agent({
  description: "Add JWT auth",
  prompt: "Add JWT authentication based on pattern: [retrieved pattern]",
  subagent_type: "coder"
})
```

## Project Structure Created

```
test-api/
├── Cargo.toml              # Dependencies (actix-web, sqlx, etc.)
├── docker-compose.yml      # MySQL service
├── .env.example            # Environment template
├── src/
│   ├── main.rs            # Server entry point
│   ├── lib.rs             # App configuration
│   ├── db.rs              # Database layer
│   ├── models/
│   │   ├── mod.rs
│   │   ├── user.rs        # User model
│   │   └── product.rs     # Product model
│   └── handlers/
│       ├── mod.rs
│       ├── user.rs        # User endpoints
│       └── product.rs     # Product endpoints
└── tests/
    ├── user_tests.rs      # User API tests
    └── product_tests.rs   # Product API tests
```

## API Endpoints Created

### Users

| Method | Endpoint | Description |
|--------|----------|-------------|
| GET | /users | List all users |
| GET | /users/:id | Get user by ID |
| POST | /users | Create new user |
| PUT | /users/:id | Update user |
| DELETE | /users/:id | Delete user |

### Products

| Method | Endpoint | Description |
|--------|----------|-------------|
| GET | /products | List all products |
| GET | /products/:id | Get product by ID |
| POST | /products | Create new product |
| PUT | /products/:id | Update product |
| DELETE | /products/:id | Delete product |

### System

| Method | Endpoint | Description |
|--------|----------|-------------|
| GET | /health | Health check |

## Performance Metrics

**Swarm Execution:**
- 6 agents spawned in parallel
- Total time: ~45 seconds
- Cost: ~$0.12 (model routing)
  - 3 agents used Haiku (simple tasks)
  - 3 agents used Sonnet (complex logic)

**Single Agent (Sequential):**
- Estimated time: ~5 minutes
- Cost: ~$0.15 (all Sonnet)

**Speedup:** 6.7x faster with swarm

## Troubleshooting

### Agent Coordination Issues

```bash
# Check swarm health
npx @claude-flow/cli@latest swarm status

# Check agent health
npx @claude-flow/cli@latest agent list

# View logs
npx @claude-flow/cli@latest hooks intelligence stats
```

### Memory Issues

```bash
# Check memory usage
npx @claude-flow/cli@latest memory stats

# Clear stale entries
npx @claude-flow/cli@latest memory list --namespace temp | xargs delete
```

### Performance Issues

```bash
# View bottlenecks
npx @claude-flow/cli@latest performance bottleneck

# Optimize topology
npx @claude-flow/cli@latest coordination topology --auto
```

## Next Steps

### Add Features

```bash
# 1. Store the pattern
npx @claude-flow/cli@latest memory store \
  --key "next-features" \
  --value "JWT auth, pagination, caching, rate limiting"

# 2. Create tasks
npx @claude-flow/cli@latest task create --title "Add JWT auth"
npx @claude-flow/cli@latest task create --title "Add pagination"

# 3. Spawn agents
Agent({ subagent_type: "coder", prompt: "Add JWT auth using pattern..." })
```

### Setup CI/CD

```bash
# Spawn workflow automation agent
Agent({
  description: "Create GitHub Actions",
  prompt: "Create CI/CD workflow for Rust project with: build, test, lint",
  subagent_type: "cicd-engineer"
})
```

### Deploy

```bash
# Spawn DevOps agent
Agent({
  description: "Create deployment config",
  prompt: "Create Dockerfile and Kubernetes manifests for this API",
  subagent_type: "system-architect"
})
```

## Summary

**Time to Build:** ~2 minutes (including swarm setup)

**Lines of Code:** ~500 lines

**Agents Used:** 6 agents in parallel

**Cost:** ~$0.12

**Key Benefits:**
- Parallel development (6.7x faster)
- Consistent patterns (stored in memory)
- Quality code (specialized agents)
- Ready for production (tests included)

## Reference Commands

```bash
# Project lifecycle
npx @claude-flow/cli@latest init --wizard
npx @claude-flow/cli@latest swarm init --topology hierarchical
npx @claude-flow/cli@latest agent spawn -t coder --name my-agent
npx @claude-flow/cli@latest task create --title "Feature X"
npx @claude-flow/cli@latest memory store --key "pattern" --value "..."
npx @claude-flow/cli@latest swarm status
npx @claude-flow/cli@latest doctor --fix
```
