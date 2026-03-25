# Claude Flow CLI vs Claude Code Built-in Multi-Agent

Quick comparison between @claude-flow/cli@latest and Claude Code's native Agent tool.

## Quick Reference

| Feature | @claude-flow/cli | Claude Code Built-in |
|---------|------------------|---------------------|
| **Installation** | `npx @claude-flow/cli@latest` | Built-in, no setup |
| **Agent Types** | 60+ specialized agents | 60+ specialized agents |
| **Swarm Coordination** | Via CLI + MCP server | Native Agent tool |
| **Memory System** | AgentDB with HNSW | Auto memory files |
| **Task Execution** | CLI commands + Agent tool | Agent tool directly |
| **Topology** | Hierarchical/Mesh/Adaptive | Defined in agent config |
| **Consensus** | Raft/Byzantine/Gossip | N/A |
| **Performance Monitoring** | Built-in metrics | Task output |

## When to Use What

### Use @claude-flow/cli when:

```bash
# Complex swarm coordination
npx @claude-flow/cli@latest swarm init --topology hierarchical --max-agents 8

# Persistent memory across sessions
npx @claude-flow/cli@latest memory store --key "auth-pattern" --value "JWT"

# Advanced routing (3-tier model)
# Tier 1: WASM Agent Booster (<1ms, $0)
# Tier 2: Haiku (~500ms, $0.0002)
# Tier 3: Sonnet/Opus (2-5s, $0.003-0.015)

# Hive-mind consensus
npx @claude-flow/cli@latest hive-mind init --consensus raft

# Performance monitoring
npx @claude-flow/cli@latest hooks metrics
```

### Use Claude Code Built-in when:

```typescript
// Simple agent spawning
Agent({
  description: "Code review task",
  prompt: "Review the user authentication code",
  subagent_type: "reviewer"
})

// Parallel agent execution
Agent({ subagent_type: "coder", prompt: "..." })
Agent({ subagent_type: "tester", prompt: "..." })

// Quick background tasks
Agent({
  subagent_type: "researcher",
  prompt: "...",
  run_in_background: true
})
```

## Architecture Comparison

### @claude-flow/cli Architecture

```
┌─────────────────────────────────────────┐
│         Claude Code (Main)              │
│                                         │
│  ┌────────────────────────────────────┐ │
│  │   @claude-flow/cli via Bash        │ │
│  │   - swarm init                     │ │
│  │   - memory store/search            │ │
│  │   - hooks setup                    │ │
│  └────────────────────────────────────┘ │
│              │                          │
│              ▼                          │
│  ┌────────────────────────────────────┐ │
│  │   MCP Server (claude-flow)         │ │
│  │   - AgentDB (HNSW + Neural)        │ │
│  │   - Coordination (Raft/Byzantine)  │ │
│  │   - Performance Monitoring         │ │
│  └────────────────────────────────────┘ │
│              │                          │
│              ▼                          │
│  ┌────────────────────────────────────┐ │
│  │   Agent Tool (Execution)           │ │
│  │   - Spawns 60+ agent types         │ │
│  │   - File operations                │ │
│  │   - Code generation                │ │
│  └────────────────────────────────────┘ │
└─────────────────────────────────────────┘
```

### Claude Code Built-in Architecture

```
┌─────────────────────────────────────────┐
│         Claude Code (Main)              │
│                                         │
│  ┌────────────────────────────────────┐ │
│  │   Agent Tool (Direct)              │ │
│  │   - 60+ agent types                │ │
│  │   - Background execution           │ │
│  │   - Parallel spawning              │ │
│  └────────────────────────────────────┘ │
│              │                          │
│              ▼                          │
│  ┌────────────────────────────────────┐ │
│  │   Auto Memory                      │ │
│  │   - File-based persistence         │ │
│  │   - User/Feedback/Project/Reference│ │
│  └────────────────────────────────────┘ │
└─────────────────────────────────────────┘
```

## Execution Model

### @claude-flow/cli: 2-Step Process

```bash
# Step 1: Initialize coordination (CLI)
npx @claude-flow/cli@latest swarm init --topology hierarchical

# Step 2: Execute with Agent tool
Agent({
  description: "Build API endpoints",
  prompt: "Create REST API with authentication",
  subagent_type: "coder",
  run_in_background: true
})
```

### Built-in: Direct Execution

```typescript
// Single step: spawn and execute
Agent({
  description: "Build API endpoints",
  prompt: "Create REST API with authentication",
  subagent_type: "coder",
  run_in_background: true
})
```

## Memory Comparison

### @claude-flow/cli: AgentDB

```bash
# Store with HNSW indexing
npx @claude-flow/cli@latest memory store \
  --key "api-pattern" \
  --value "RESTful with JWT auth" \
  --namespace "patterns"

# Semantic search
npx @claude-flow/cli@latest memory search \
  --query "authentication" \
  --limit 5
```

### Built-in: Auto Memory

```markdown
<!-- ~/.claude/projects/{project}/memory/user_preferences.md -->
---
name: API Development Patterns
description: Preferred API architecture patterns
type: feedback
---

Always use RESTful design with JWT authentication.
**Why:** Team standard for all new services.
**How to apply:** Include auth middleware in all protected routes.
```

## Performance Features

### @claude-flow/cli Advanced Features

| Feature | Description | CLI Command |
|---------|-------------|-------------|
| **3-Tier Routing** | Auto-route to WASM/Haiku/Sonnet | Automatic via hooks |
| **HNSW Search** | O(log n) semantic search | `memory search` |
| **Consensus** | Byzantine fault tolerance | `hive-mind init` |
| **Metrics** | Real-time performance tracking | `hooks metrics` |
| **Load Balancing** | Dynamic task distribution | `coordination load_balance` |

### Built-in Features

| Feature | Description | How to Use |
|---------|-------------|------------|
| **Parallel Spawn** | Multiple agents in one message | Multiple Agent calls |
| **Background Tasks** | Non-blocking execution | `run_in_background: true` |
| **Agent Types** | 60+ specialized agents | `subagent_type` param |
| **Memory Persistence** | Cross-session memory | Auto memory files |

## Common Patterns

### Pattern 1: Simple Code Generation

**Built-in (Recommended for simple tasks)**

```typescript
Agent({
  description: "Create user handler",
  prompt: "Create CRUD endpoints for users in Rust Actix-web",
  subagent_type: "coder"
})
```

**@claude-flow/cli (For complex coordination)**

```bash
npx @claude-flow/cli@latest swarm init --topology hierarchical --max-agents 6
# Then use Agent tool
```

### Pattern 2: Code Review

**Built-in**

```typescript
Agent({
  description: "Review authentication",
  prompt: "Review the auth middleware for security issues",
  subagent_type: "reviewer"
})
```

**@claude-flow/cli (With learning)**

```bash
# Stores review patterns in AgentDB
npx @claude-flow/cli@latest hooks intelligence pattern-store \
  --pattern "security-review" \
  --data "Always check: SQL injection, XSS, CSRF"
```

### Pattern 3: Multi-Agent Coordination

**Built-in (Parallel execution)**

```typescript
// All in one message
Agent({ subagent_type: "coder", prompt: "Implement API", run_in_background: true })
Agent({ subagent_type: "tester", prompt: "Write tests", run_in_background: true })
Agent({ subagent_type: "reviewer", prompt: "Review code", run_in_background: true })
```

**@claude-flow/cli (With swarm coordination)**

```bash
npx @claude-flow/cli@latest swarm init \
  --topology hierarchical \
  --max-agents 8 \
  --strategy specialized

# Then spawn agents via Agent tool
```

## Decision Matrix

| Scenario | Recommended Approach |
|----------|---------------------|
| Quick single agent task | Built-in Agent tool |
| Parallel agent execution (2-5 agents) | Built-in Agent tool |
| Complex swarm (8+ agents) | @claude-flow/cli + Agent tool |
| Need persistent memory across sessions | @claude-flow/cli |
| Need performance metrics | @claude-flow/cli |
| Need consensus/fault tolerance | @claude-flow/cli |
| Simple background task | Built-in Agent tool |
| Learning from past patterns | @claude-flow/cli |

## Best Practices

### For @claude-flow/cli

1. **Initialize once per project**
   ```bash
   npx @claude-flow/cli@latest init --wizard
   ```

2. **Use hierarchical topology for coding tasks**
   ```bash
   npx @claude-flow/cli@latest swarm init --topology hierarchical --max-agents 6-8
   ```

3. **Store reusable patterns**
   ```bash
   npx @claude-flow/cli@latest memory store --key "pattern" --value "..."
   ```

4. **Check health regularly**
   ```bash
   npx @claude-flow/cli@latest doctor --fix
   ```

### For Built-in Agent Tool

1. **Spawn all parallel agents in one message**
2. **Use `run_in_background: true` for independent tasks**
3. **Let agents return naturally - don't poll**
4. **Use specialized agent types for better results**

## Migration Path

### From Built-in to @claude-flow/cli

```bash
# 1. Setup
npx @claude-flow/cli@latest init --wizard
npx @claude-flow/cli@latest daemon start

# 2. Import memory (manual)
# Convert auto memory files to AgentDB entries

# 3. Setup hooks
npx @claude-flow/cli@latest hooks init

# 4. Continue using Agent tool for execution
# CLI provides coordination, Agent tool executes
```

### From @claude-flow/cli to Built-in

```bash
# 1. Export patterns
npx @claude-flow/cli@latest memory list --namespace patterns > patterns.txt

# 2. Create auto memory files
# Convert AgentDB entries to markdown files

# 3. Use Agent tool directly
# Remove CLI coordination layer
```

## Summary

**@claude-flow/cli**: Advanced coordination, persistent memory, performance monitoring, consensus

**Claude Code Built-in**: Simple, fast, direct agent execution

**Hybrid Approach** (Recommended):
- Use CLI for coordination and memory
- Use Agent tool for execution
- Get benefits of both systems
