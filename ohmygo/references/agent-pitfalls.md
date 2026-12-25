# Go Pitfalls for AI Agents

AI agents write Go that compiles but fails under load, on errors, or during shutdown. Check each item before a gate run. `ohmygo audit` flags the mechanical ones.

## 1. Ignored Errors

- **Pitfall:** Dropping an error to make the code shorter.
- **Rule:** Handle it, or return it wrapped with context.

```go
// Bad
data, _ := json.Marshal(cfg)
os.WriteFile(path, data, 0o600)

// Good
data, err := json.Marshal(cfg)
if err != nil {
    return fmt.Errorf("encode config: %w", err)
}
if err := os.WriteFile(path, data, 0o600); err != nil {
    return fmt.Errorf("write %s: %w", path, err)
}
```

## 2. `panic` in Library Code

- **Pitfall:** Panicking on bad input, so one caller's bad data crashes the whole service.
- **Rule:** Libraries return errors. Panic only for programmer errors that cannot be recovered, and never on input.

```go
// Bad
func Parse(s string) Config {
    if s == "" {
        panic("empty config")
    }
    // ...
}

// Good
var ErrEmpty = errors.New("empty config")

func Parse(s string) (Config, error) {
    if s == "" {
        return Config{}, ErrEmpty
    }
    // ...
}
```

## 3. `context.Background()` in Request Paths

- **Pitfall:** A handler starts work with a fresh context. Cancellation and deadlines from the client are lost, so work continues after the client leaves.
- **Rule:** Pass the request's context down. `context.Background()` belongs in `main`, tests, and background roots.

```go
// Bad
func (h *Handler) list(w http.ResponseWriter, r *http.Request) {
    rows, err := h.db.QueryContext(context.Background(), listSQL)
    // ...
}

// Good
func (h *Handler) list(w http.ResponseWriter, r *http.Request) {
    rows, err := h.db.QueryContext(r.Context(), listSQL)
    // ...
}
```

## 4. Leaked Goroutines

- **Pitfall:** A goroutine waits on a channel that nothing will ever close or send to.
- **Rule:** Every goroutine selects on `ctx.Done()` and has a clear owner that waits for it.

```go
// Bad
go func() {
    for v := range jobs { // never ends if jobs is never closed
        process(v)
    }
}()

// Good
go func() {
    for {
        select {
        case <-ctx.Done():
            return
        case v, ok := <-jobs:
            if !ok {
                return
            }
            process(v)
        }
    }
}()
```

## 5. `defer` Inside Loops

- **Pitfall:** Deferred calls pile up until the function returns. In a loop over many files, that means many open file descriptors.
- **Rule:** Move the body into a function, or close explicitly.

```go
// Bad
for _, p := range paths {
    f, err := os.Open(p)
    if err != nil {
        return err
    }
    defer f.Close() // all files stay open until return
    process(f)
}

// Good
for _, p := range paths {
    if err := processFile(p); err != nil {
        return err
    }
}

func processFile(p string) error {
    f, err := os.Open(p)
    if err != nil {
        return err
    }
    defer f.Close()
    return process(f)
}
```

## 6. Copied `sync` Values

- **Pitfall:** A value receiver or a plain assignment copies a `sync.Mutex`. The copy has its own lock, so the code is not safe.
- **Rule:** Use pointer receivers for types that hold a lock. `go vet` (copylocks) reports this.

```go
// Bad
type Counter struct {
    mu sync.Mutex
    n  int
}

func (c Counter) Inc() { // copies the mutex
    c.mu.Lock()
    defer c.mu.Unlock()
    c.n++
}

// Good
func (c *Counter) Inc() {
    c.mu.Lock()
    defer c.mu.Unlock()
    c.n++
}
```

## 7. `%v` Instead of `%w`

- **Pitfall:** `%v` formats the error into text. `errors.Is` and `errors.As` can no longer see the cause.
- **Rule:** Use `%w` when wrapping. Use `%v` only when you intend to drop the cause.

```go
// Bad
return fmt.Errorf("load user: %v", err)

// Good
return fmt.Errorf("load user %d: %w", id, err)
```

## 8. Side Effects in `init()`

- **Pitfall:** `init()` reads env vars, opens connections, or starts goroutines. Importing the package then has hidden effects, and tests cannot control them.
- **Rule:** `init()` only registers values. Wire dependencies through explicit constructors called from `main`.

```go
// Bad
var db *sql.DB

func init() {
    db = connect(os.Getenv("DATABASE_URL")) // runs on every import
}

// Good
func New(cfg Config) (*Store, error) {
    db, err := sql.Open("pgx", cfg.DatabaseURL)
    if err != nil {
        return nil, fmt.Errorf("open db: %w", err)
    }
    return &Store{db: db}, nil
}
```

## 9. Overusing `any` and `interface{}`

- **Pitfall:** Passing `map[string]interface{}` or `any` everywhere. The compiler can no longer check anything, and callers type-assert.
- **Rule:** Use concrete types first. Use generics when the logic is the same across types. Use `any` only at real boundaries, such as decoding unknown JSON.

```go
// Bad
func Get(m map[string]interface{}, k string) interface{} { return m[k] }

// Good
func Get[V any](m map[string]V, k string) (V, bool) {
    v, ok := m[k]
    return v, ok
}
```

## 10. Loop Variable Capture

- **Pitfall:** Closures capture one shared loop variable. Pre-Go 1.22 code often showed every goroutine the last value.
- **Rule:** Since Go 1.22, each iteration gets its own variable when `go.mod` declares `go 1.22` or later. Check that line before you rely on it. If in doubt, copy the value explicitly.

```go
// Safe only when go.mod says go 1.22 or later
for _, id := range ids {
    go fetch(ctx, id)
}

// Explicit copy works everywhere
for _, id := range ids {
    id := id
    go func() { fetch(ctx, id) }()
}
```

## 11. Writing to a Nil Map

- **Pitfall:** A `var m map[K]V` is nil. Writing to it panics.
- **Rule:** Initialize with `make` or a literal.

```go
// Bad
var counts map[string]int
counts["x"]++ // panic: assignment to entry in nil map

// Good
counts := make(map[string]int)
counts["x"]++
```

## 12. `time.After` in Loops

- **Pitfall:** Each loop iteration creates a new timer. In hot loops this allocates on every pass. Timers are only reclaimed after they fire, or once unreferenced in Go 1.23+.
- **Rule:** Create one `time.Timer` outside the loop and `Reset` it. Stop it when you are done.

```go
// Bad
for {
    select {
    case msg := <-in:
        handle(msg)
    case <-time.After(5 * time.Second):
        return errTimeout
    }
}

// Good
timer := time.NewTimer(5 * time.Second)
defer timer.Stop()
for {
    select {
    case msg := <-in:
        handle(msg)
        if !timer.Stop() {
            <-timer.C
        }
        timer.Reset(5 * time.Second)
    case <-timer.C:
        return errTimeout
    }
}
```

## 13. Unbounded Goroutines

- **Pitfall:** One goroutine per item with no limit. Ten thousand items means ten thousand concurrent requests or file handles.
- **Rule:** Bound concurrency with `errgroup.SetLimit` or a semaphore channel. Stop on the first error with the group's context.

```go
// Bad
for _, j := range jobs {
    go handle(j)
}

// Good
g, ctx := errgroup.WithContext(ctx)
g.SetLimit(8)
for _, j := range jobs {
    j := j // needed when go.mod declares a version below 1.22
    g.Go(func() error { return handle(ctx, j) })
}
if err := g.Wait(); err != nil {
    return err
}
```

`errgroup` lives in `golang.org/x/sync/errgroup`.
