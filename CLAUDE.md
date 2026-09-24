# Project Instructions for AI Agents

This file provides instructions and context for AI coding agents working on this project.

<!-- BEGIN BEADS INTEGRATION v:1 profile:minimal hash:ca08a54f -->
## Beads Issue Tracker

This project uses **bd (beads)** for issue tracking. Run `bd prime` to see full workflow context and commands.

### Quick Reference

```bash
bd ready              # Find available work
bd show <id>          # View issue details
bd update <id> --claim  # Claim work
bd close <id>         # Complete work
```

### Rules

- Use `bd` for ALL task tracking — do NOT use TodoWrite, TaskCreate, or markdown TODO lists
- Run `bd prime` for detailed command reference and session close protocol
- Use `bd remember` for persistent knowledge — do NOT use MEMORY.md files

## Session Completion

**When ending a work session**, you MUST complete ALL steps below. Work is NOT complete until `git push` succeeds.

**MANDATORY WORKFLOW:**

1. **File issues for remaining work** - Create issues for anything that needs follow-up
2. **Run quality gates** (if code changed) - Tests, linters, builds
3. **Update issue status** - Close finished work, update in-progress items
4. **PUSH TO REMOTE** - This is MANDATORY:
   ```bash
   git pull --rebase
   bd dolt push
   git push
   git status  # MUST show "up to date with origin"
   ```
5. **Clean up** - Clear stashes, prune remote branches
6. **Verify** - All changes committed AND pushed
7. **Hand off** - Provide context for next session

**CRITICAL RULES:**
- Work is NOT complete until `git push` succeeds
- NEVER stop before pushing - that leaves work stranded locally
- NEVER say "ready to push when you are" - YOU must push
- If push fails, resolve and retry until it succeeds
<!-- END BEADS INTEGRATION -->


## Build & Test

```bash
pnpm tauri dev                                  # run the app
pnpm test                                       # frontend unit tests (vitest)
cargo test --manifest-path src-tauri/Cargo.toml # backend tests
pnpm exec vue-tsc --noEmit                      # type check
```

## Architecture Overview

- `src-tauri/`: Rust owns the SQLite database (schema in `db.rs`, versioned by `user_version`),
  RAW decoding and caching (`images.rs`, via `rawler`) and exports. Tauri commands in `lib.rs`
  are thin, one per user action.
- `src/stores/`: Pinia mirrors the database and derives everything else. `decisions.verdictsIn` is
  the only gate on who may see whose Decisions (Blind Mode).
- `src/router/views.ts`: a `GalleryView` (Original Negatives, a Participant, or Results) is encoded
  in the route; the Gallery and Preview pages serve every view.

## Conventions & Patterns

- Use the vocabulary in `CONTEXT.md` (Kept/Rejected/Undecided, Pass, Participant, Together).
