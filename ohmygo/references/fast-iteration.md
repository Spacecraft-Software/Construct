# Fast Inner-Loop Iteration & Testing

Shorten the edit -> compile -> test loop. Most of the time goes to running too much, not to compiling.

## Tool Choices

| Tool | Use for | Notes |
|---|---|---|
| `go test` flags | Default loop | Built in. Covers most cases. |
| `air` (`github.com/air-verse/air`) | Rebuild and restart a running service on save | Generate config with `air init` |
| `gow` (`github.com/mitranim/gow`) | Re-run any `go` command on file change | Lighter than air for CLIs and tests |
| `gotestsum` (`gotest.tools/gotestsum`) | Readable test output, JUnit XML for CI | Wraps `go test`, same flags |
| `go work` | Multi-module development | See the section below |
| `dlv` (Delve) | Debugging | Build with `-gcflags='all=-N -l'` |

## `go test` Flags

```bash
go test -run '^TestParse$/empty_input' ./internal/parse   # one case
go test -short ./...                                      # skip tests that call testing.Short()
go test -count=1 ./...                                    # bypass the test result cache
go test -shuffle=on ./...                                 # randomize order; prints the seed
go test -shuffle=1234567 ./...                            # replay a failing order
go test -race -failfast ./...                             # race detector, stop at first failure
go test -run '^$' -bench . -benchmem ./...                # benchmarks only
go test -fuzz=FuzzParse -fuzztime=30s ./internal/parse    # fuzzing
```

Rules:
- Use `-run` with a precise regex. Anchor it (`^TestName$`) so it does not match siblings.
- Use `-count=1` when a result looks suspicious, and always in CI. The cache is keyed on inputs, not on environment variables or files the test reads.
- Mark slow tests with `if testing.Short() { t.Skip("slow") }` so `-short` gives a fast loop.
- Use `t.Parallel()` only for tests that share no mutable globals and no environment variables (`t.Setenv` disables parallel).
- Run `-shuffle=on` in CI. It catches order-dependent tests early.

## Watchers

`air` for a service:

```bash
air init                 # writes .air.toml
air                      # rebuilds and restarts on change
```

Key `.air.toml` lines:

```toml
[build]
cmd = "go build -o ./tmp/app ./cmd/app"
bin = "./tmp/app"
exclude_dir = ["tmp", "vendor", "testdata"]
```

`gow` for tests on save:

```bash
gow -c test -short ./...
```

Add `tmp/` to `.gitignore`.

## Test Output

```bash
gotestsum --format pkgname -- -short ./...
gotestsum --junitfile report.xml -- -count=1 -race ./...
```

Use `gotestsum` in CI when you want a JUnit report. Plain `go test` is enough locally.

## Debugging Builds

Optimizations and inlining make debugging hard. Turn them off only for the package under debug:

```bash
go build -gcflags='all=-N -l' -o ./tmp/app ./cmd/app
dlv exec ./tmp/app
```

Use `all=` only when you need every package unoptimized. For one package, use `-gcflags='github.com/you/mod/internal/parse=-N -l'`.

## Multi-Module Work (`go work`)

When you edit a library and its consumer side by side:

```bash
go work init ./apps/api ./libs/core
go work use ./apps/api ./libs/core   # add more later
go test ./apps/api/... ./libs/core/...   # ./... fails at a root with no go.mod
```

Rules:
- Commit `go.work` only in a workspace repo that owns all its modules. Keep it out of a library repo, because it hides version mismatches.
- Test published-module behavior with `GOWORK=off go test ./...`. This is the check that matters before you release.
- Do not commit a `go.work.sum` you did not mean to produce.
