# Repository Guidelines

## Team Rules

<!-- team-rules:start -->
<!-- Generated from team-rules.md in the clidey workspace, the same in every repository. Don't edit between these markers; rules for this repository alone go after the end marker. -->
These apply in every clidey repository, for people and agents alike.

- **Commits:** ask once before the first commit. Once the user says yes, keep committing that work without asking again; push only when they've asked for it. Commit messages are one short subject line in the style of the repo's log, with no body.
- **No AI attribution, anywhere:** commits, PRs, issues, comments and releases carry no `Co-Authored-By:` for Claude, Codex or any other agent, and no "Generated with" lines.
- **External posts:** before posting anything outside this machine (GitHub issues, PRs, comments and reviews, advisory comments or edits, chat or email), show the user the exact text and wait for a yes.
- **Never, whatever the instruction:** publish packages or releases, push images, deploy to UAT or production, or change anything in production. Build images and run build scripts only locally, to test. Prepare the command and hand it to the user.
- **Cluster and cloud commands:** read-only `kubectl`, `helm` and `gcloud` commands run without asking. In UAT so do `kubectl` changes (`apply`, `patch`, `set`, `edit`, rollbacks, restarting a rollout, scaling, deleting pods, config maps and jobs, `exec`, `cp` and port-forwarding) and writes to a WhoDB organisation on UAT that delete nothing. Against production, only read-only commands, and only after showing the exact command and getting a yes. Anything else that writes, deletes or shows secret values (in UAT: other deletes, in the cluster or in an organisation, and changes to secrets or nodes), and anything that writes to a production WhoDB organisation, to Stripe or to the team's OpenDesign: show the exact command or call and wait for a yes. Stripe's MCP server is for the UAT test account only; never use it against the live account. Local stacks, disposable test organisations and e2e runs on this machine need no approval.
- **Branches and worktrees:** never create a branch or worktree, or switch branches, unless the user asked. If the work seems to need one, ask first; this is a required question.
- **Clean up after yourself:** put scratch files in `$TMPDIR`, not in the repos, and before you finish delete the scratch files, logs and build output you made. Keep verification output the user should look at, and say what you kept.
- **Untracked files:** ask before deleting untracked or gitignored files; they often hold secrets or local state.
- **pnpm only:** never npm, npx, yarn or bun.
- **Stay in the workspace:** use only the clones in the workspace; never read or run checkouts elsewhere, such as old ones in `~/Documents`.
- **The machine:** don't keep it awake or change power settings (`caffeinate`, `pmset`); recommend it to the user instead.
- **Agent replies:** lead with the answer or result. No preamble, no restating the question, no recap unless asked. Keep it short and explain only what isn't obvious; if you need something from the user, ask in one line.
- **Delegation:** Do the work in the current session. Launch subagents only when the user explicitly requests delegation or parallel agent work, or approves your proposal. If delegation or parallel agents would help, briefly explain what each agent would do and ask first. Continue without subagents if the user declines.
- **Clarify first:** before starting, ask about anything where a different answer would change the work: scope, behaviour, which repo or environment, or anything hard to undo. Ask all your questions at once, then wait. Don't ask what the code or docs already answer; for small choices that are easy to change later, pick one and say which in your reply.
- **Answers that raise questions:** if any of the user's answers to your questions is itself a question or a follow-up, answer it and wait. Don't start any of the work, including the parts they already answered, until every answer is settled and they're happy with it.
- **Stateful work:** when designing something with a state machine, lease, retry, queue or concurrent writer, offer to model-check the design first (a TLA+ spec checked with TLC), and do it only if the user says yes. When you change code that a spec under `specs/` covers, say so and offer to update and re-check the spec.
- **Work that grows with data:** when designing or changing something whose work grows with the amount of data (a backup, restore, import, export, migration, job, list or report), offer to check its cost first: what it holds in memory, how many statements it runs and which indexes they use, measured at the size it has to handle. Do it only if the user says yes. Where nothing bounds the size, don't read a whole file, response or table into memory, and don't page with `OFFSET`: stream, or page by key. Where something does bound it, say what in a comment on that line: `// bounded: <what limits the size>`.
- **Security review before "done":** after a commit or push, wait for its background security review to finish before telling the user the work is done or ready to build, release or deploy, and fix or answer what it finds first. For security-sensitive changes, review the diff yourself before committing.
<!-- team-rules:end -->

## Layout

Shared specification assets live in `specs/` (CPDS YAML definitions, `specs/fixtures/compatibility.json`, JSON Schemas, docs). Implementations live in `packages/js/` (npm `@clidey/connparse`, CLI in `bin/`), `packages/go/`, `packages/python/`, `packages/rust/`, and `packages/java/`. Keep implementation code inside its package and reusable specs and fixtures in `specs/`.

## Commands

Run from the repository root:

- `pnpm install`
- `pnpm generate:definitions`: regenerate every package's built-in definitions from `specs/definitions/*.yaml`.
- `pnpm test`: JS, Go, Python, Rust, and Java suites (`pnpm test:js|go|python|rust|java` for one; Java needs a JDK 17+ `javac`).
- `pnpm run check`: versions, strict definition verification, schemas, conformance, generated-file drift, and per-language checks (including `cargo fmt --check`).
- `pnpm check:package`: pack and consume the published packages from temp projects.
- `node packages/js/bin/connparse.js --provider postgres 'host=db.example.com dbname=app'`: CLI smoke test.
- `cd packages/go && go test -run '^$' -fuzz FuzzParse -fuzztime 30s` (or `-fuzz FuzzSafeHidesPassword`): search for inputs that break the parser's invariants. The normal suites run the fuzz seeds and the Rust property tests (`packages/rust/tests/property_test.rs`).
- `cd packages/rust && cargo kani`: the Kani proof in `src/proofs.rs`, a few seconds. Optional: it needs Kani installed, and nothing else runs it. Keep proofs there small; ones over helpers that allocate ran for minutes and used gigabytes of memory.

CI runs `pnpm run check`, `pnpm test`, `pnpm check:package`, and `pnpm --filter @clidey/connparse pack --dry-run`. The agent Stop hook runs the suite of each language you changed; run `pnpm run check` before handing off.

## Rules

- Definition IDs and YAML filenames match provider IDs (`postgres.yaml`).
- Behavior that must stay stable across implementations gets a fixture in `specs/fixtures/compatibility.json`. Package tests consume shared fixtures and definitions from `specs/`, never package-local copies.
- The Go consumer fixture in `tools/package-consumption-test.mjs` (a temp module with a local `replace` for `packages/go`) takes its `go` directive and `go.sum` from `packages/go/go.mod`/`go.sum` and runs `go mod tidy`; never pin a toolchain or dependency in the fixture. CI's Go setup also reads `go-version-file: packages/go/go.mod`.
- Package versions move together (`pnpm sync:versions`, checked by `pnpm check:versions`); the Go version is the release tag.
- Every implementation returns the same JSON-shaped result contract. Public API naming follows each language: JS/Go `parse`/`Parse`, Python and Rust snake case (`parse_normalize`, `parse_or_throw`), Java `Connparse.parse`.
- JS is ESM with explicit `.js` import extensions; prefer small provider adapters (kebab-case files such as `postgres-compatible.js`) over broad conditionals. Python uses the standard library unless a dependency is clearly justified.
- Never log `credentials` by default. Use `safe` output or `mask()` for display. When adding sensitive query or config keys, update redaction tests as well as provider fixtures.
- Pull requests list affected providers/formats, fixture or CPDS changes, and the verification commands run.
