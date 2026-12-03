// Package cubiceoscgo calls the Rust cubic EOS implementation through its C API.
// It needs cgo, a C compiler, and target/release/libricemath_cubic_eos_capi.a;
// build the static library with cargo build --release -p ricemath-cubic-eos-capi.
// The pure Go package cubiceos is the default and supplies all argument/result
// types: Family, Phase, Component, Mixture, MixParams, Reduced, Roots and Flash.
// Unsuffixed functions use float64; F32 functions use float32. Reduced is the
// checked C form of the pure Go method. Each call owns its error detail record.
// Mixtures support at most 64 components. C keeps scratch on its stack except
// for MixtureParams; other work arguments retain Go validation but are scratch
// with unspecified contents. Inputs, work and outputs must not overlap.
//
// Functions without C exports remain available only in cubiceos:
// MixtureD2aDt2, SaturationPressure, SaturationZ, SaturationTemperature,
// BubblePressure, DewPressure, WilsonBubblePressure, WilsonDewPressure,
// WilsonBubbleTemperature, WilsonDewTemperature, WilsonVaporFraction, WilsonFlash.
// Reduced.LogTerm and Reduced.LnZMinusB also remain pure Go methods.
package cubiceoscgo
