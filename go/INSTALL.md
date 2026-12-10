# Install

## Requirements

- Go 1.24 or newer (the `go` line of go.mod).
- No C compiler. The package is pure Go.

## Install

```sh
go get ricemath.com/cubic-eos@latest
```

For a fixed version, use `go get ricemath.com/cubic-eos@v0.1.1`.

Import the package:

```go
import "ricemath.com/cubic-eos"
```

## Check

```go
package main

import (
	"fmt"

	cubiceos "ricemath.com/cubic-eos"
)

func main() { fmt.Println(cubiceos.Version) }
```

Run it with `go run .`. It prints the version.

## GOPROXY=direct

With `GOPROXY=direct`, use Go 1.25 or later. The ricemath.com go-import page names the go/ folder of the repository. Go reads this from version 1.25.

## Offline builds

Run `go mod vendor` in your application when the network is on. Then build with `go build -mod=vendor`.

## Work from a clone

```sh
git clone https://github.com/ricemath/ricemath-cubic-eos
cd ricemath-cubic-eos/go
go test ./...
```

Some tests read the files of the repository. They run only in a clone.

## For maintainers

The folder cgo holds an optional package that calls the Rust C library. It builds only with the tag `ricemath_capi`, cgo and a C compiler. Build the C library first with `cargo build --release -p ricemath-cubic-eos-capi`. Then run `go test -tags ricemath_capi ./cgo/...`.
