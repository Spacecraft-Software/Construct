# Porting to Go

Do not rewrite blindly. Measure first, port the parts that matter, and prove parity before switching callers.

## 1. Profile First

Find the hot path before writing any Go.

```bash
# Benchmark the Go side, with CPU and memory profiles
go test -run '^$' -bench BenchmarkRender -benchmem -cpuprofile cpu.out -memprofile mem.out ./internal/render
go tool pprof -http=:8080 cpu.out

# Profile a running Go service (pprof on a separate debug listener only)
go tool pprof 'http://127.0.0.1:6060/debug/pprof/profile?seconds=30'
```

For a service, serve pprof on `127.0.0.1:6060`, not on the public mux. Import `net/http/pprof` only in the debug build path.

Read the profile before deciding:
- Time spent in the business logic you would port: port it.
- Time in I/O, locks, syscalls, or GC from allocation churn: fix the design first. A port keeps the same design.

Also tune GC before a rewrite. Setting `GOMEMLIMIT` and `GOGC` often removes most of the gap.

## 2. Pick a Strategy

| Situation | Approach |
|---|---|
| A few hot functions in an otherwise fine app | Port those functions. Call them from the existing app through a small boundary. |
| A whole module or service must move | Strangler fig. Build the Go version beside the old one. Route traffic or calls to Go one case at a time, behind a flag. |
| Batch or CLI tool | Port end to end. Compare outputs on a corpus of real inputs. |

Keep one clear seam per port. Define the Go function signature to match the old one, so callers change by one line.

## 3. Parity Tests

Prove the new code behaves like the old code before you switch.

### Golden files

Record the old output once, then compare.

Record the goldens from the old implementation: run `-update` while `Render` still calls it, then switch `Render` to the port. Goldens written by the port only prove it agrees with itself.

```go
package render

import (
    "bytes"
    "flag"
    "os"
    "path/filepath"
    "testing"
)

var update = flag.Bool("update", false, "rewrite golden files from current output")

func TestRender(t *testing.T) {
    for _, name := range []string{"simple", "nested", "unicode"} {
        t.Run(name, func(t *testing.T) {
            in, err := os.ReadFile(filepath.Join("testdata", name+".in"))
            if err != nil {
                t.Fatal(err)
            }
            got := Render(in)

            golden := filepath.Join("testdata", name+".golden")
            if *update {
                if err := os.WriteFile(golden, got, 0o644); err != nil {
                    t.Fatal(err)
                }
            }
            want, err := os.ReadFile(golden)
            if err != nil {
                t.Fatal(err)
            }
            if !bytes.Equal(got, want) {
                t.Fatalf("output differs from %s:\n got: %q\nwant: %q", golden, got, want)
            }
        })
    }
}
```

Run `go test ./internal/render -update` once to record, then `go test` without the flag to verify. Review golden diffs in code review. Do not update them to make a failing test pass.

### Differential tests

When the old implementation can still run, call both on the same inputs and compare. Record real inputs from production logs or traces, not only hand-written cases.

### Fuzzing and properties

Parsers and encoders get `FuzzX` tests. Fuzz the old and new side by side in CI for a fixed time budget.

```go
func FuzzRender(f *testing.F) {
    f.Add([]byte("simple"))
    f.Fuzz(func(t *testing.T, in []byte) {
        if !bytes.Equal(Render(in), legacyRender(in)) {
            t.Fatalf("mismatch for %q", in)
        }
    })
}
```

## 4. cgo Caveats

- Set `CGO_ENABLED=0` by default. It gives static binaries and easy cross-compilation.
- cgo costs per call (tens of nanoseconds at least). Hot loops that cross the boundary often get slower, not faster.
- A blocking C call pins an OS thread. Many blocking calls at once can starve the runtime.
- cross-compiling with cgo needs a C toolchain for each target.
- `-race` needs cgo enabled.
- Prefer a pure-Go library when one exists. Check pkg.go.dev before wrapping a C library.
- Wrap C only when the library is essential and has no Go equivalent. Keep the `import "C"` code in one small package with a clear Go API.

## 5. When NOT to Rewrite

Stop and reconsider when any of these holds:

- The time is spent waiting on I/O, a database, or the network. Go will not help.
- The code is cold. It runs rarely and the profile barely shows it.
- There is no way to get reference outputs or record real inputs, so parity cannot be proven.
- The old code is still changing quickly. Port after it stabilizes, or the port chases a moving target.
- A maintained Go library already does the job. Adopt it rather than port.
- The performance target is already met. Record the numbers and stop.
- The team cannot maintain the result. A slower system that people understand beats a faster one nobody can change.

Write down the measured gain before the port starts, and check it after. If the number did not move, say so and stop.
