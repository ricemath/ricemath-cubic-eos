# Contributing

The Go code is a port. Its behaviour comes from the Rust crate and from spec/ of this repository. A change starts there. Then change the Go code to match.

## Test

- In go/, run `go test ./...`.
- For everything, run `tools/gate.sh` from the repository root. The last line must be `GATE GREEN`.

## Format and lint

The gate runs `go vet`, `gofumpt`, `goimports`, `staticcheck` and `golangci-lint`. The rules of golangci-lint are in `.golangci.yml`. The code uses the standard library only: no `require` line and no go.sum.

## Fixtures

The files in testdata/fixtures are copies of tests/fixtures. The gate checks this. Do not edit them by hand.

## Problems

Report problems at https://github.com/ricemath/ricemath-cubic-eos/issues.
