package cubiceoscgo

import "unsafe"

// cast reinterprets a pointer between two types of identical layout.
func cast[V, W any](v *V) *W { return (*W)(unsafe.Pointer(v)) }
