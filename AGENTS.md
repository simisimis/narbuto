# Project Agent Guardrails

## Execution-First Rule
- After explicit user approval (`go`, `yes`, `proceed`, `implement`), execute immediately.
- Do not send intent-only updates (for example: "I’ll do it now") without making changes.

## Evidence-Only Progress Updates
- Any progress response must include at least one of:
  - changed file paths, or
  - verification command(s) run and result(s), or
  - one concrete blocker question.
- If no code/docs changed in a turn, ask exactly one focused unblock question.

## Anti-Loop Rule
- Do not repeat the same non-action response pattern more than once.
- If a previous turn had no edits, next turn must either:
  - apply edits, or
  - provide a blocker with required input.
