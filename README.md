# Flowgate

[![CI](https://github.com/malikad778/flowgate/actions/workflows/ci.yml/badge.svg)](https://github.com/malikad778/flowgate/actions/workflows/ci.yml)
![Rust](https://img.shields.io/badge/Rust-stable-orange?logo=rust)
![Laravel for Rust](https://img.shields.io/badge/laravel--rust-0.1.5-red)
![SQLite](https://img.shields.io/badge/SQLite-durable%20state-003B57?logo=sqlite)
![React + TypeScript](https://img.shields.io/badge/Inertia%20%2B%20React%2019-TypeScript-3178C6?logo=react)

**Self-hosted durable workflow automation engine in a single Rust binary.**

Flowgate is a lightweight, self-hosted workflow automation and durable execution engine built with [Laravel for Rust](https://laravel.com/rust) (`laravel-rust 0.1.5`), SQLite, and Inertia + React + TypeScript. Define linear workflows with HTTP requests, durable delays, conditional branching, human-in-the-loop approval links, and webhook waits - all backed by a single SQLite database with zero external message brokers or Redis required.

![Flowgate Live Run Inspector](docs/images/run-inspector.jpg)

## Why Flowgate?

- **Single Binary, Zero External Brokers**: Runs on Rust + SQLite. No Temporal cluster, no Redis, no RabbitMQ.
- **Durable Execution**: Sleeps, human approvals, and webhook waits survive process restarts and deployments.
- **Immutable Flow Versioning**: Editing a draft never mutates in-flight runs; publishing snapshots an immutable `FlowVersion`.
- **Human-in-the-Loop Approvals**: Generates cryptographically signed, single-use `approve_url` and `reject_url` links with configurable timeouts.
- **Signed Webhook Triggers**: Every flow gets a dedicated secret and `POST /api/hooks/{slug}` endpoint verified with constant-time HMAC-SHA256 (`X-Flowgate-Signature: sha256=<hex>`).
- **Live Run Inspector**: Step-by-step execution timeline, trigger payload viewer, active wait links, and automatic live polling.

![Flowgate Flow Builder](docs/images/flow-builder.jpg)

## Supported Step Types

- `http_request` - `GET`/`POST`/`PUT`/`PATCH`/`DELETE` with custom JSON headers, `{{trigger.*}}` / `{{steps.<id>.*}}` template interpolation, and SSRF protection.
- `delay` - Durable sleep (`seconds`, `minutes`, `hours`, `days`) that survives server restarts.
- `condition` - Expression evaluation (`eq`, `neq`, `gt`, `lt`, `contains`, `exists`) to continue or stop a run.
- `approval` - Generates signed single-use `approve_url` and `reject_url` links, optionally notifies a webhook, and pauses until clicked or timed out.
- `wait_webhook` - Generates a signed callback URL and pauses until an external system POSTs JSON to it.

## Quick Start

### Prerequisites

- Rust (stable)
- Node.js 22+

### Setup & Run

```bash
# 1. Install frontend dependencies & build assets
npm install
npm run build

# 2. Configure environment & run database migrations
cp .env.example .env
cargo run -- migrate

# 3. Start the web server and queue worker (in two terminals)
cargo run
cargo run -- queue:work
```

Open `http://127.0.0.1:8000/register` to create an account, pick a starter template (`Expense approval`, `Webhook to Slack`, or `Trial follow-up`), publish, and trigger it via signed webhook:

```bash
BODY='{"amount":1500,"requester":"alice@acme.com"}'
SIG="sha256=$(printf '%s' "$BODY" | openssl dgst -sha256 -hmac '<your-webhook-secret>' | awk '{print $2}')"
curl -X POST 'http://127.0.0.1:8000/api/hooks/<your-flow-slug>' \
  -H 'Content-Type: application/json' -H "X-Flowgate-Signature: $SIG" -d "$BODY"
```

## Running Tests

```bash
# Unit tests (graph validation, templates, conditions, HMAC signatures)
cargo test --lib

# Durable workflow interpreter tests (sleeps, approvals, timeouts, webhook waits)
cargo test --test flows_workflow

# HTTP & authorization feature tests
cargo test --test flows_http

# Frontend typecheck & production build
npm run types:check && npm run build
```

## Architecture

- `src/engine/` - Pure, framework-free graph schema, template renderer, condition evaluator, HMAC signer, and starter templates.
- `src/models/` - `Flow`, `FlowPolicy`, `FlowVersion`, `FlowRun`, and `User`.
- `src/workflows/run_flow.rs` - `RunFlow` (`flows.run`) durable workflow interpreter.
- `src/http/handlers/` - Resource handlers for flows, runs, webhooks, approvals, and auth.
- `resources/js/` - Inertia v3 + React 19 + TypeScript + Tailwind CSS v4 UI.
