package cubiceoscgo

import "unsafe"

// cast is confined to pointer-free Go/C boundary values with identical field layouts.
func cast[V, W any](v *V) *W { return (*W)(unsafe.Pointer(v)) } //nolint:gosec // layout-identical Go/C boundary values only
