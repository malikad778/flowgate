# Flowgate Implementation Notes (`laravel-rust = "=0.1.5"`)

Verified framework APIs and platform notes discovered during implementation:

- **Workflows (`laravel::workflow`)**:
  - `#[workflow(name = "flows.run")]` on `pub struct RunFlow;` with `async fn handle(&self, run: &mut WorkflowRun, input: RunFlowInput) -> laravel::Result<RunOutcome>`.
  - `run.step("name", || async { ... }).await?` for durable steps.
  - `run.sleep(Duration::from_secs(...)).await?` for durable delays.
  - `run.wait_for(Wait::new(token).timeout(Duration::from_secs(...))).await?` returns `WaitOutcome::Resumed(payload)` or `WaitOutcome::TimedOut`.
  - `Wait::resume_url(token, payload)` generates signed single-use resume URLs; `workflow::webhook_url(token)` generates signed webhook wait URLs.
  - `workflow::resume(token, payload)` returns `ResumeOutcome` (`Resumed`, `AlreadyDecided`, `NotFound`).
  - `workflow::find(&workflow_id)` returns `Option<RunInfo>` with `status`, `output`, `error`, `attributes`, and `steps`.
  - `workflow::cancel(&workflow_id)` cancels an active workflow run.
- **Auth & Route Model Binding**:
  - Handlers requiring the logged-in user extract `user: Authenticated<User>` (not `user: User`, which triggers route model binding for `{user}`).
  - Mark the login handler with `#[laravel::auth::page(login)]` and home handler with `#[laravel::auth::page(home)]` so `Authenticate` redirects guests to `/login`.
- **Testing on Windows (`sqlx-sqlite 0.9.1`)**:
  - `TestApp::refresh_database()` panics on Windows paths in `sqlx-sqlite 0.9.1` (`InvalidPort`). Omitted `.refresh_database()` in `src/testing.rs` and used unique random emails in `UserFactory` so `cargo test` is idempotent across repeated runs.
  - `APP_URL=http://localhost` is set in `src/testing.rs` so `Wait::resume_url` and `workflow::webhook_url` generate valid URLs in tests.
