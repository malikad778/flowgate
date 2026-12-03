---
name: flowgate-flows
description: How Flowgate flows, step types, and the interpreter work. Read before touching src/engine or src/workflows.
---
- A flow is a linear JSON graph (src/engine/graph.rs). Step ids are durable step names: never rename ids of published versions.
- The only workflow is `flows.run` (src/workflows/run_flow.rs). It loads the graph in the first step and interprets nodes in order.
- Determinism: no awaiting outside run.step/sleep/wait/wait_for after the first step; no clock or randomness outside a step; never overlap waits.
- New step type = add a `NodeKind` variant + validate() rule + interpreter arm + TS type + form + test with `.with_step(...)`.
- Approval links: `Wait::resume_url`. Webhook waits: `workflow::webhook_url(token)`. Token for waits: `flowrun.<flow_run_id>.<node id>`.
- Tests stub HTTP steps with `.with_step("<node id>", output)`; use `app.travel(...)` + `run.advance()` for sleeps and timeouts.
- Pin `laravel-rust` exactly; read the local docs via `.agents/skills/writing-laravel-rust-apps/scripts/docs-path.sh`.
