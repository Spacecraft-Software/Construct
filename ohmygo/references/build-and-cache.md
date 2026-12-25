# Build Cache & Disk Hygiene

Go's build cache is content-addressed and safe to share across worktrees on one machine. Most "slow build" problems come from cache misses caused by flag churn, not from the compiler.

## Inspect First

```bash
go version
go env GOCACHE GOMODCACHE GOPATH GOFLAGS GOMAXPROCS
du -sh "$(go env GOCACHE)" "$(go env GOMODCACHE)"
```

Defaults:
- `GOCACHE`: `~/Library/Caches/go-build` on macOS, `$XDG_CACHE_HOME/go-build` or `~/.cache/go-build` on Linux.
- `GOMODCACHE`: `$GOPATH/pkg/mod` (usually `~/go/pkg/mod`).

## Cleaning

| Command | Effect | Use when |
|---|---|---|
| `go clean -testcache` | Drops cached test results only | A test result looks stale |
| `go clean -cache` | Deletes GOCACHE; next build is cold | Cache is corrupt or huge |
| `go clean -modcache` | Deletes downloaded modules | Module cache is corrupt; costs a re-download |

Go trims unused GOCACHE entries automatically (entries untouched for about five days are removed). Do not run `go clean -cache` in a loop. It only makes the next build slow.

Prefer `ohmygo clean` over ad hoc deletes: run it bare to preview sizes, then `ohmygo clean --apply` to delete.

## Flags That Matter

- **`-trimpath`**: removes local filesystem paths from binaries. Use it for release builds and CI artifacts. Put it in `GOFLAGS` only when every build needs it, because it changes the cache key.
- **`-mod=readonly`**: the default since Go 1.16. A build fails instead of silently rewriting `go.mod`. Setting it in CI makes the intent explicit.
- **`-p N`**: package-level build parallelism. Defaults to `GOMAXPROCS`.
- **Avoid `-a`**: it rebuilds the standard library and every dependency, ignoring the cache.
- **Keep flag sets small**: each distinct `-tags`, `-gcflags`, or `-race` combination creates its own cache entries. Standardize on one or two combinations per repo.

```bash
export GOFLAGS="-trimpath"   # only if every build in this repo should use it
```

## Parallelism

- Go 1.25+ sets `GOMAXPROCS` from the container CPU limit. On older versions, set it yourself when running in a CPU-limited container or several agents share a machine:

```bash
GOMAXPROCS=4 go test ./...
```

- Running several agents on one machine: they can share GOCACHE safely. Cap parallelism with `GOMAXPROCS` so they do not thrash each other.

## Bounding Disk Use

Go has no `./target` directory. Growth comes from three places:

1. **GOCACHE**: bounded by automatic trimming. Check with `du -sh`.
2. **GOMODCACHE**: grows with every new dependency version. Prune it occasionally with `go clean -modcache` when disk is tight.
3. **Build outputs**: keep them in a gitignored `bin/` directory. Do not leave stray binaries in the repo root.

In long agent loops, check `du -sh "$(go env GOCACHE)"` after each milestone. If it exceeds your disk budget, run `ohmygo clean` to preview, then `ohmygo clean --apply`.

## CI Caching

`actions/setup-go` caches GOCACHE and GOMODCACHE by default (v4 and later), keyed on `go.sum`. Read the Go version from `go.mod` so one source of truth controls it.

```yaml
steps:
  - uses: actions/checkout@v4
  - uses: actions/setup-go@v5
    with:
      go-version-file: go.mod
      cache: true
  - run: go build ./...
  - run: go test -race ./...
```

Do not add a second cache step on top of `setup-go` for the same directories. Two caches with different keys fight each other.

For a workspace with several modules, point `cache-dependency-path` at every `go.sum`:

```yaml
  with:
    go-version-file: go.mod
    cache-dependency-path: |
      apps/*/go.sum
      libs/*/go.sum
```
