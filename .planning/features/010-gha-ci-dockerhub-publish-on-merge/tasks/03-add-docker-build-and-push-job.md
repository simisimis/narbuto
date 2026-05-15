---
type: task
task_id: 03
feature_id: 010
feature_slug: gha-ci-dockerhub-publish-on-merge
status: completed
created: 2026-05-15
updated: 2026-05-15
---

# Task 03: Add Docker Hub login and image build/push job

## Objective
Add a publish job that runs only after successful CI, then builds and pushes Docker images to Docker Hub with `<version>` and `latest` tags.

## Context links
- `../prd.md`
- `../tasks.md`

## Scope
### In scope
- Add separate `publish` job depending on CI success.
- Docker Hub login using repository secrets.
- Build and push tags:
  - `docker.io/<org-or-user>/<repo>:<version>`
  - `docker.io/<org-or-user>/<repo>:latest`

### Out of scope
- Multi-arch builds.
- Registry-side tag conflict policies.

## Step checklist
- [x] Add `publish` job with `needs: ci`.
- [x] Add Docker login step using `DOCKERHUB_USERNAME` and `DOCKERHUB_TOKEN`.
- [x] Add Docker build/push step(s) with both required tags.
- [x] Ensure publish job does not run on CI failure.

## Acceptance criteria
- Publish job runs only when CI passes.
- Image is pushed with `<version>` and `latest` tags.
- Secrets are referenced from repository secrets.

## Implementation notes
- Prefer `docker/login-action` and `docker/build-push-action`.
- Keep image name pieces configurable via env variables.

## Completion notes
- Added `publish` job in `.github/workflows/ci.yml` with `needs: ci`, so publish runs only after successful build/test.
- Implemented Docker Hub login using repository secrets `DOCKERHUB_USERNAME` and `DOCKERHUB_TOKEN`.
- Implemented Nix-based image build (`nix build .#image`), image load via `docker load`, then tag+push to:
  - `docker.io/${DOCKERHUB_USERNAME}/${{ github.event.repository.name }}:${APP_VERSION}`
  - `docker.io/${DOCKERHUB_USERNAME}/${{ github.event.repository.name }}:latest`
- Added explicit failure if `APP_VERSION` is empty.
