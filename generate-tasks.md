# Rule: Generating a Task List from Requirements

## Goal

Guide an AI assistant to create a clear, implementation-ready task list in Markdown based on user requirements, PRD content, and architecture docs for this repository. The task list should guide a developer through implementation.

## Output

- **Format:** Markdown (`.md`)
- **Location:** `/tasks/`
- **Filename:** `tasks-[feature-name].md` (example: `tasks-content-ingestion.md`)

## Inputs to Use

When available, the assistant should use and reconcile:
- User request in the current prompt
- `tasks/prd-*.md` (product scope)
- `tasks/arch-*.md` (implementation structure)

If inputs conflict, ask user which instruction should be preferred.

## Process

1. **Receive Requirements:** User provides a feature request, task, or points to docs.
2. **Analyze Requirements:** The AI analyzes the functional requirements, user needs, and implementation scope from the provided information
3.  **Phase 1: Generate Parent Tasks:** Based on the requirements analysis, create the file and generate the main, high-level tasks required to implement the feature. **IMPORTANT: Always include task 0.0 "Create feature change (jj)" as the first task, unless the user specifically requests not to create a new change.** Use your judgement on how many additional high-level tasks to use. It's likely to be about 5. Present these tasks to the user in the specified format (without sub-tasks yet). Inform the user: "I have generated the high-level tasks based on your requirements. Ready to generate the sub-tasks? Respond with 'Go' to proceed."
4.  **Wait for Confirmation:** Pause and wait for the user to respond with "Go".
5.  **Phase 2: Generate Sub-Tasks:** Once the user confirms, break down each parent task into smaller, actionable sub-tasks necessary to complete the parent task. Ensure sub-tasks logically follow from the parent task and cover the implementation details implied by the requirements.
6.  **Identify Relevant Files:** Based on the tasks and requirements, identify potential files that will need to be created or modified. List these under the `Relevant Files` section, including corresponding test files if applicable.
7.  **Generate Final Output:** Combine the parent tasks, sub-tasks, relevant files, and notes into the final Markdown structure.
8.  **Save Task List:** Save the generated document in the `/tasks/` directory with the filename `tasks-[feature-name].md`, where `[feature-name]` describes the main feature or task being implemented (e.g., if the request was about user profile editing, the output is `tasks-user-profile-editing.md`).

## Repository-Specific Expectations

- Keep tasks aligned with Rust-only implementation.
- Keep Rust package metadata, source, and integration tests under `app/` unless the user explicitly asks for a different structure.
- Prefer Jujutsu (jj) terminology and workflows over git branch workflows.
- Treat work as changes/commits in jj; use bookmarks only when needed for remote integration.
- Use single-line jj change descriptions by default (avoid multiline descriptions unless explicitly requested).
- Reflect Nix requirements (`flake.nix`, fenix toolchain usage) when relevant.
- Include testing tasks (`app/tests/` integration + module-level unit tests).
- Include documentation tasks (`docs/` updates) for non-trivial features.
- Put Helm/deployment assets under `infra/` when the feature impacts runtime behavior.
- Include container/deployment tasks (layered image/Helm updates) when the feature impacts runtime behavior.

## Output Format

Use this structure:

```markdown
## Relevant Files

- `app/src/some_module.rs` - Why this file is relevant.
- `app/src/some_module_test.rs` - Unit tests for `file.rs` (if applicable).
- `app/tests/feature_flow.rs` - Integration tests for the feature flow.
- `docs/some-doc.md` - Documentation updates for this feature.

### Notes

- Keep unit tests close to implementation modules when practical.
- Run Rust commands from `app/`, or use `cargo --manifest-path app/Cargo.toml ...` from the repo root.
- If build/tooling changes are involved, validate with relevant `nix` commands.

## Instructions for Completing Tasks

**IMPORTANT:** As each sub-task is completed, update this file by changing `- [ ]` to `- [x]` immediately.

Example:
- `- [ ] 1.1 Implement parser` -> `- [x] 1.1 Implement parser`

## Tasks

- [ ] 0.0 Create feature change (jj)
  - [ ] 0.1 Create a new jj change for the feature (example: `jj new -m "feat: <feature-name>"`)
- [ ] 1.0 Parent Task Title
  - [ ] 1.1 Sub-task description
  - [ ] 1.2 Sub-task description
- [ ] 2.0 Parent Task Title
  - [ ] 2.1 Sub-task description
- [ ] 3.0 Parent Task Title
```

## Interaction Model

The assistant must pause after Phase 1 and wait for explicit **"Go"** before generating sub-tasks.

## Target Audience

Assume the primary reader is a **junior developer** implementing the work step by step.
