Go toolchain present now; run golangci-lint in go/ and fix gocritic/govet findings in listed files without changing arithmetic.
Fixed sloppyReassign/shadow/unnamedResult/dupImport (moved cast to go/cgo/cast.go); go tests+golangci-lint pass.
Reverted cast move (gosec/baseline conflict); dupImport in cgo/cubiceoscgo.go left (cgo false positive). Done.
