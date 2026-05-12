# Observability

## OTLP logs + traces

Narbuto can export tracing logs and spans over OTLP when an endpoint is configured.

Behavior:
- `--otlp-endpoint <url>` provided: OTLP export is enabled for logs and traces.
- no endpoint provided: OTLP export is disabled (local structured logging still works).

Accepted config inputs (precedence already follows `CLI > ENV > config.toml > defaults`):
- CLI: `--otlp-endpoint`
- Env: `OTLP_ENDPOINT` (also accepts `OTEL_EXPORTER_OTLP_ENDPOINT`)
- Config file:

```toml
[logging]
otlp_endpoint = "http://otel-collector:4318"
```

Notes:
- Empty OTLP endpoint values are treated as not set.
- Current implementation uses OTLP/HTTP exporter wiring for both logs and traces.

## Probe diagnostics

Use these checks during rollout/debugging:

```bash
curl -i http://<host>:<port>/livez
curl -i http://<host>:<port>/readyz
curl -i http://<host>:<port>/health
```

Interpretation:
- `livez=200` + `readyz=503`: process healthy, startup sync not completed yet.
- `livez=200` + `readyz=200`: pod ready to receive traffic.
- repeated refresh warnings in logs + `readyz=200`: serving stale cache safely; investigate upstream content source.

## Examples

Local run (collector on localhost):

```bash
cd app
cargo run -- --otlp-endpoint http://127.0.0.1:4318
```

Kubernetes/Helm (without chart key changes):
- set endpoint via `extraEnv` in values:

```yaml
extraEnv:
  - name: OTLP_ENDPOINT
    value: http://otel-collector.observability.svc:4318
```
