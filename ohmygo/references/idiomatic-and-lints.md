# Idiomatic Go, Lints & Safety Gates

Agents write Go that compiles but drops errors, hides panics, leaks goroutines, and ignores context. Enforce these mechanically with golangci-lint v2, `go vet`, and govulncheck. Do not rely on review alone.

## Recommended `.golangci.yml` (v2)

```yaml
version: "2"

linters:
  default: none
  enable:
    - bodyclose      # HTTP response bodies get closed
    - contextcheck   # ctx is passed down, not replaced
    - errcheck       # returned errors are handled
    - errorlint      # %w, errors.Is / errors.As
    - gocritic       # common bug and style patterns
    - gosec          # security (SQL strings, weak crypto, file perms, int overflow)
    - govet          # go vet analyzers
    - ineffassign    # assignments that are never read
    - nilerr         # returns nil error after checking err != nil
    - noctx          # HTTP requests carry a context
    - revive         # exported API documentation and naming
    - staticcheck    # broad correctness and simplification checks
    - unused         # dead code
  settings:
    errcheck:
      check-type-assertions: true
  exclusions:
    rules:
      - path: _test\.go
        linters: [errcheck, gosec]

formatters:
  enable:
    - gofmt
    - goimports
```

Notes:
- In v2, formatters live under `formatters:`, not `linters:`.
- `default: none` plus an explicit list keeps the set reviewable. `standard` is the smaller default set (errcheck, govet, ineffassign, staticcheck, unused).
- Keep test exclusions narrow. Do not exclude whole linters for the repo.

## Why Each Linter

| Linter | What it catches |
|---|---|
| `errcheck` | `f.Close()` and `json.Unmarshal` results silently dropped |
| `staticcheck` | Deprecated APIs, impossible conditions, wrong `time` usage |
| `govet` | Printf verb mismatches, copied locks, unreachable code |
| `gosec` | `sql.Query` built with `fmt.Sprintf`, `0777` file modes, unchecked int conversions (G115) |
| `revive` | Exported names without doc comments, stutter (`http.HTTPServer`) |
| `errorlint` | `err == ErrX` instead of `errors.Is`, `%v` where `%w` is needed |
| `contextcheck` | A function that takes `ctx` but calls a helper with `context.Background()` |
| `gocritic` | Suspicious constructs such as self-assignment and `append` to a different slice |
| `nilerr` | `if err != nil { return nil }`, which swallows the error |
| `noctx` | `http.Get` and `http.NewRequest` without a context |
| `bodyclose` | Leaked response bodies and connections |
| `ineffassign` | Work that is computed and discarded |

## Other Gates

```bash
go vet ./...                              # ships with Go; always run it
gofmt -l . && goimports -l .              # empty output means formatted
go mod tidy && git diff --exit-code go.mod go.sum
go install golang.org/x/vuln/cmd/govulncheck@latest
govulncheck ./...                         # reports only vulnerable symbols you call
go test -race ./...                       # needs CGO_ENABLED=1 on most platforms
```

Install `goimports` from `golang.org/x/tools/cmd/goimports`. Use `goimports` instead of `gofmt` alone so import groups stay tidy.

Notes:
- `govulncheck` is the right vulnerability tool for Go. It checks reachable code, so it has fewer false positives than a plain dependency scan.
- `-race` requires cgo. A `CGO_ENABLED=0` build cannot run race tests.
- Run `go mod verify` in CI to confirm downloaded modules match `go.sum`.

## Suppressions

Every suppression states the linter and the reason:

```go
//nolint:gosec // G304: path is validated against the allowed root above
data, err := os.ReadFile(clean)
```

A bare `//nolint` is a finding. `ohmygo audit` flags it.

## Style Rules That Lint Does Not Enforce

- Accept interfaces where you consume, return concrete types where you produce.
- Keep interfaces small (one to three methods). Define them in the consuming package.
- Use `errors.New` for sentinel errors. Name them `ErrX`.
- Document every exported identifier, starting with its name.
- Prefer table-driven tests with `t.Run` subtests.
