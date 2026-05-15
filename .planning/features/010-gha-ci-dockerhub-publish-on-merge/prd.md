---
type: prd
feature_id: 010
feature_slug: gha-ci-dockerhub-publish-on-merge
status: completed
change_type: internal
version_bump: none
version_targets:
  - app/Cargo.toml (read image version tag source)
created: 2026-05-15
updated: 2026-05-15
---

# Product Requirements Document (PRD): GitHub Actions CI and Docker Hub Publish on Merge

## 1. Introduction / Overview
Set up a GitHub Actions workflow that runs when a pull request is merged into `main`.

The workflow must:
1. Build and test the Rust app (`cargo build`, `cargo test`).
2. Only if those steps pass, build a Docker image.
3. Tag the image using the app version from `app/Cargo.toml`.
4. Push the image to Docker Hub.

This is internal delivery automation work.

## 2. Goals
- Ensure merged code is validated automatically.
- Prevent Docker image publishing when build/test fails.
- Publish a versioned Docker image to Docker Hub after successful validation.
- Keep version source consistent by using `app/Cargo.toml`.

## 3. User Stories
- As a maintainer, I want CI to run automatically on merge to `main` so I do not run checks manually.
- As a maintainer, I want image publishing to happen only after successful build and test so broken images are not released.
- As a maintainer, I want tags to come from `app/Cargo.toml` so runtime artifact version matches app version.

## 4. Functional Requirements
1. A GitHub Actions workflow file exists under `.github/workflows/`.
2. The workflow triggers on `push` to `main` (PR merge result).
3. The workflow has a CI job that runs:
   - `cargo build`
   - `cargo test`
4. The Docker build/push job runs only if CI job succeeds.
5. Docker image name format is:
   - `docker.io/<org-or-user>/<repo>:<version>`
   - `docker.io/<org-or-user>/<repo>:latest`
6. `<version>` is read from `app/Cargo.toml`.
7. Docker Hub auth uses repository secrets:
   - `DOCKERHUB_USERNAME`
   - `DOCKERHUB_TOKEN`
8. If build or tests fail, the workflow stops and does not build or push Docker image.

## 5. Technical Requirements
- Use GitHub-hosted runner (Linux).
- Install Rust toolchain required by the project.
- Parse version from `app/Cargo.toml` in a deterministic way.
- Use official Docker login/build actions where practical.
- Ensure workflow permissions are minimal and explicit.
- Log key steps clearly for troubleshooting.

## 6. Non-Goals (Out of Scope)
- Multi-arch image builds.
- Deployment to Kubernetes or other runtime targets.
- Automatic semantic version bumping in `Cargo.toml`.
- Release notes generation.

## 7. Design Considerations
- Keep workflow easy to read for junior developers (clear job names and comments).
- Keep CI and publish responsibilities separated (distinct jobs).
- Prefer standard GitHub Actions over custom scripts when possible.

## 8. Technical Considerations
- If the same app version is reused across merges, pushing the same `<version>` tag may fail or overwrite depending on registry behavior.
- The project may need a policy that app version must be updated before merge when publishing is expected.
- Secrets must be configured before enabling the publish step.

## 9. Release / Versioning Impact
- Change type: internal
- Required version bump: none
- Likely version targets:
  - app/Cargo.toml (source of Docker image tag)

## 10. Success Metrics
- On merge to `main`, workflow starts automatically.
- `cargo build` and `cargo test` execute in CI.
- On success, Docker image is pushed to Docker Hub with both `<version>` and `latest` tags.
- On failure, no image is pushed.

## 11. Open Questions
- Should publish be skipped when a Docker tag for the same version already exists, or should it overwrite?
- Confirm final Docker Hub namespace (`<org-or-user>`) and repository name (`<repo>`).
