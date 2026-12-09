//go:build cgo

package cubiceoscgo

import "unsafe"

/*
#cgo CFLAGS: -I${SRCDIR}/../../capi/include
#cgo LDFLAGS: ${SRCDIR}/../../target/release/libricemath_cubic_eos_capi.a -ldl -lpthread -lm
#include "ricemath_cubiceos.h"
// Pass mixtures by value so a Go object containing Go pointers never crosses by pointer.
static inline int32_t bridge_ln_phi(rm_cubiceos_mixture mixture, const double *x, size_t x_len, double t, double p, double z, double *out, size_t out_len, rm_cubiceos_error_detail *detail) { return rm_cubiceos_ln_phi(&mixture, x, x_len, t, p, z, out, out_len, detail); }
static inline int32_t bridge_ln_phi_f32(rm_cubiceos_mixture_f32 mixture, const float *x, size_t x_len, float t, float p, float z, float *out, size_t out_len, rm_cubiceos_error_detail *detail) { return rm_cubiceos_ln_phi_f32(&mixture, x, x_len, t, p, z, out, out_len, detail); }
static inline int32_t bridge_pt_flash(rm_cubiceos_mixture mixture, const double *z, size_t z_len, double t, double p, double *x, double *y, size_t xy_len, rm_cubiceos_flash *out, rm_cubiceos_error_detail *detail) { return rm_cubiceos_pt_flash(&mixture, z, z_len, t, p, x, y, xy_len, out, detail); }
static inline int32_t bridge_pt_flash_f32(rm_cubiceos_mixture_f32 mixture, const float *z, size_t z_len, float t, float p, float *x, float *y, size_t xy_len, rm_cubiceos_flash_f32 *out, rm_cubiceos_error_detail *detail) { return rm_cubiceos_pt_flash_f32(&mixture, z, z_len, t, p, x, y, xy_len, out, detail); }
static inline int32_t bridge_mixture_check(rm_cubiceos_mixture mixture, rm_cubiceos_error_detail *detail) { return rm_cubiceos_mixture_check(&mixture, detail); }
static inline int32_t bridge_mixture_check_f32(rm_cubiceos_mixture_f32 mixture, rm_cubiceos_error_detail *detail) { return rm_cubiceos_mixture_check_f32(&mixture, detail); }
static inline int32_t bridge_mixture_params(rm_cubiceos_mixture mixture, const double *x, size_t x_len, double t, double *work, size_t work_len, rm_cubiceos_mix_params *out, rm_cubiceos_error_detail *detail) { return rm_cubiceos_mixture_params(&mixture, x, x_len, t, work, work_len, out, detail); }
static inline int32_t bridge_mixture_params_f32(rm_cubiceos_mixture_f32 mixture, const float *x, size_t x_len, float t, float *work, size_t work_len, rm_cubiceos_mix_params_f32 *out, rm_cubiceos_error_detail *detail) { return rm_cubiceos_mixture_params_f32(&mixture, x, x_len, t, work, work_len, out, detail); }
// The scalar dispatcher forwards arguments without doing numerical work.
#define DEFINE_SCALAR(S, T) \
static inline int32_t scalar##S(int op, int32_t family, const rm_cubiceos_component##S *comp, rm_cubiceos_mixture##S mix, const T *x, size_t nx, T *k, size_t nk, T a, T b, T z, T *out, rm_cubiceos_error_detail *d) { \
 switch (op) { \
 case 0: return rm_cubiceos_omega_a##S(family, out, d); \
 case 1: return rm_cubiceos_omega_b##S(family, out, d); \
 case 2: return rm_cubiceos_m_factor##S(family, a, out, d); \
 case 3: return rm_cubiceos_alpha##S(family, a, b, out, d); \
 case 4: return rm_cubiceos_pure_a##S(family, comp, a, out, d); \
 case 5: return rm_cubiceos_pure_da_dt##S(family, comp, a, out, d); \
 case 6: return rm_cubiceos_pure_b##S(family, comp, out, d); \
 case 7: return rm_cubiceos_wilson_k##S(comp, a, b, out, d); \
 case 8: return rm_cubiceos_wilson_ln_k##S(comp, a, b, out, d); \
 case 9: return rm_cubiceos_wilson_pressure##S(comp, a, out, d); \
 case 10: return rm_cubiceos_z_phase##S(family, a, b, (int32_t)z, out, d); \
 case 11: return rm_cubiceos_rachford_rice##S(x, nx, k, nk, out, d); \
 case 12: return rm_cubiceos_translated_volume##S(x, nx, k, nk, a, out, d); \
 case 13: return rm_cubiceos_ln_phi_shift##S(a, b, z, out, d); \
 case 14: return rm_cubiceos_residual_enthalpy##S(&mix, x, nx, a, b, z, out, d); \
 case 15: return rm_cubiceos_residual_entropy##S(&mix, x, nx, a, b, z, out, d); \
 case 16: return rm_cubiceos_residual_gibbs##S(&mix, x, nx, a, b, z, out, d); \
 case 17: return rm_cubiceos_pressure##S(&mix, x, nx, a, b, out, d); \
 case 18: return rm_cubiceos_tangent_plane_distance##S(&mix, x, nx, k, nk, a, b, out, d); \
 case 19: return rm_cubiceos_stability_test##S(&mix, x, nx, a, b, k, nk, out, d); \
 default: return RM_CUBICEOS_UNKNOWN_ERROR; \
 } \
}
DEFINE_SCALAR(, double)
DEFINE_SCALAR(_f32, float)
#undef DEFINE_SCALAR
*/
import "C"

import (
	"fmt"

	cubiceos "github.com/ricemath/ricemath-cubic-eos-rust/go"
)
// cast is confined to pointer-free Go/C boundary values with identical field layouts.
func cast[V, W any](v *V) *W { return (*W)(unsafe.Pointer(v)) }

func pointer[V, W any](s []V) *W {
	if len(s) == 0 {
		return cast[V, W](new(V))
	}
	return cast[V, W](&s[0])
}

func failure(code C.int32_t, d *C.rm_cubiceos_error_detail) error {
	if code == 0 {
		return nil
	}
	name, reason := C.GoString(&d.field[0]), C.GoString(&d.reason[0])
	switch C.rm_cubiceos_error_kind(code) {
	case C.RM_CUBICEOS_INVALID_INPUT:
		return &cubiceos.InvalidInputError{Name: name, Reason: reason}
	case C.RM_CUBICEOS_NO_VALUE:
		return &cubiceos.NoValueError{Reason: reason}
	case C.RM_CUBICEOS_NO_CONVERGENCE:
		return &cubiceos.NoConvergenceError{Reason: reason}
	default:
		return fmt.Errorf("cubiceoscgo: C status %s (%d): %s", C.GoString(C.rm_cubiceos_error_kind_name(code)), code, reason)
	}
}

func invoke[T cubiceos.Float](op int, f cubiceos.Family, comp *cubiceos.Component[T], m *cubiceos.Mixture[T], x, k []T, a, b, z T, work []T) (T, error) {
	if m != nil && op >= 14 && len(work) < [6]int{3, 3, 3, 3, 5, 6}[op-14]*m.Count() {
		switch op {
		case 14, 15, 16:
			return [3]func(*cubiceos.Mixture[T], []T, T, T, T, []T) (T, error){cubiceos.ResidualEnthalpy[T], cubiceos.ResidualEntropy[T], cubiceos.ResidualGibbs[T]}[op-14](m, x, a, b, z, work)
		case 17:
			return cubiceos.Pressure(m, x, a, b, work)
		case 18:
			return cubiceos.TangentPlaneDistance(m, x, k, a, b, work)
		case 19:
			return cubiceos.StabilityTest(m, x, a, b, work, k)
		}
	}

	var d C.rm_cubiceos_error_detail
	if T(1)+T(0x1p-24) == T(1) {
		var out C.float
		code := C.scalar_f32(C.int(op), C.int32_t(f), cast[cubiceos.Component[T], C.rm_cubiceos_component_f32](comp), mixture32(m), pointer[T, C.float](x), C.size_t(len(x)), pointer[T, C.float](k), C.size_t(len(k)), C.float(a), C.float(b), C.float(z), &out, &d)
		return T(out), failure(code, &d)
	}
	var out C.double
	code := C.scalar(C.int(op), C.int32_t(f), cast[cubiceos.Component[T], C.rm_cubiceos_component](comp), mixture64(m), pointer[T, C.double](x), C.size_t(len(x)), pointer[T, C.double](k), C.size_t(len(k)), C.double(a), C.double(b), C.double(z), &out, &d)
	return T(out), failure(code, &d)
}

func constant[T cubiceos.Float](out T, err error) T {
	if err != nil {
		panic(err)
	}
	return out
}

func mixtureData[T cubiceos.Float](m *cubiceos.Mixture[T]) (cubiceos.Family, []cubiceos.Component[T], []T) {
	if m == nil {
		return 0, nil, nil
	}
	n := m.Count()
	kij := make([]T, n*n)
	for i := range n {
		for j := range n {
			kij[i*n+j] = m.Kij(i, j)
		}
	}
	return m.Family(), m.Components(), kij
}

func mixture64[T cubiceos.Float](m *cubiceos.Mixture[T]) C.rm_cubiceos_mixture {
	f, comps, kij := mixtureData(m)
	return C.rm_cubiceos_mixture{comps: pointer[cubiceos.Component[T], C.rm_cubiceos_component](comps), comps_len: C.size_t(len(comps)), kij: pointer[T, C.double](kij), kij_len: C.size_t(len(kij)), family: C.int32_t(f)}
}

// OmegaA returns the Rust constant; an invalid family panics.
func OmegaA(f cubiceos.Family) float64 {
	return constant(invoke[float64](0, f, nil, nil, nil, nil, 0, 0, 0, nil))
}

// OmegaB returns the Rust constant; an invalid family panics.
func OmegaB(f cubiceos.Family) float64 {
	return constant(invoke[float64](1, f, nil, nil, nil, nil, 0, 0, 0, nil))
}

// MFactor calls the C MFactor operation; see package cubiceos for units and validation.
func MFactor(f cubiceos.Family, w float64) (float64, error) {
	return invoke[float64](2, f, nil, nil, nil, nil, w, 0, 0, nil)
}

// Alpha calls the C Alpha operation; see package cubiceos for units and validation.
func Alpha(f cubiceos.Family, w, tr float64) (float64, error) {
	return invoke[float64](3, f, nil, nil, nil, nil, w, tr, 0, nil)
}

// PureA calls the C PureA operation; see package cubiceos for units and validation.
func PureA(f cubiceos.Family, comp *cubiceos.Component[float64], t float64) (float64, error) {
	return invoke[float64](4, f, comp, nil, nil, nil, t, 0, 0, nil)
}

// PureDaDt calls the C PureDaDt operation; see package cubiceos for units and validation.
func PureDaDt(f cubiceos.Family, comp *cubiceos.Component[float64], t float64) (float64, error) {
	return invoke[float64](5, f, comp, nil, nil, nil, t, 0, 0, nil)
}

// PureB calls the C PureB operation; see package cubiceos for units and validation.
func PureB(f cubiceos.Family, comp *cubiceos.Component[float64]) (float64, error) {
	return invoke[float64](6, f, comp, nil, nil, nil, 0, 0, 0, nil)
}

// WilsonK calls the C WilsonK operation; see package cubiceos for units and validation.
func WilsonK(comp *cubiceos.Component[float64], t, p float64) (float64, error) {
	return invoke[float64](7, 0, comp, nil, nil, nil, t, p, 0, nil)
}

// WilsonLnK calls the C WilsonLnK operation; see package cubiceos for units and validation.
func WilsonLnK(comp *cubiceos.Component[float64], t, p float64) (float64, error) {
	return invoke[float64](8, 0, comp, nil, nil, nil, t, p, 0, nil)
}

// WilsonPressure calls the C WilsonPressure operation; see package cubiceos for units and validation.
func WilsonPressure(comp *cubiceos.Component[float64], t float64) (float64, error) {
	return invoke[float64](9, 0, comp, nil, nil, nil, t, 0, 0, nil)
}

// NewMixture calls the C NewMixture operation; see package cubiceos for units and validation.
func NewMixture(f cubiceos.Family, comps []cubiceos.Component[float64], kij []float64) (*cubiceos.Mixture[float64], error) {
	m := C.rm_cubiceos_mixture{comps: pointer[cubiceos.Component[float64], C.rm_cubiceos_component](comps), comps_len: C.size_t(len(comps)), kij: pointer[float64, C.double](kij), kij_len: C.size_t(len(kij)), family: C.int32_t(f)}
	var d C.rm_cubiceos_error_detail
	err := failure(C.bridge_mixture_check(m, &d), &d)
	if err != nil {
		return nil, err
	}
	return cubiceos.NewMixture(f, comps, kij)
}

// MixtureParams calls the C MixtureParams operation; see package cubiceos for units and validation.
func MixtureParams(m *cubiceos.Mixture[float64], x []float64, t float64, work []float64) (cubiceos.MixParams[float64], error) {
	var out C.rm_cubiceos_mix_params
	var d C.rm_cubiceos_error_detail
	code := C.bridge_mixture_params(mixture64(m), pointer[float64, C.double](x), C.size_t(len(x)), C.double(t), pointer[float64, C.double](work), C.size_t(len(work)), &out, &d)
	return cubiceos.MixParams[float64]{A: float64(out.a), B: float64(out.b), DaDt: float64(out.da_dt)}, failure(code, &d)
}

// Reduced is the C form of MixParams.Reduced, in dimensionless units.
func Reduced(params cubiceos.MixParams[float64], t, p float64) (cubiceos.Reduced[float64], error) {
	v := C.rm_cubiceos_mix_params{a: C.double(params.A), b: C.double(params.B), da_dt: C.double(params.DaDt)}
	var out C.rm_cubiceos_reduced_values
	var d C.rm_cubiceos_error_detail
	code := C.rm_cubiceos_reduced(&v, C.double(t), C.double(p), &out, &d)
	return cubiceos.Reduced[float64]{A: float64(out.a), B: float64(out.b)}, failure(code, &d)
}

// ZRoots calls the C ZRoots operation; see package cubiceos for units and validation.
func ZRoots(f cubiceos.Family, a, b float64) (cubiceos.Roots[float64], error) {
	var out C.rm_cubiceos_roots
	var d C.rm_cubiceos_error_detail
	code := C.rm_cubiceos_z_roots(C.int32_t(f), C.double(a), C.double(b), &out, &d)
	return cubiceos.Roots[float64]{Count: int(out.count), Z: [3]float64{float64(out.z[0]), float64(out.z[1]), float64(out.z[2])}}, failure(code, &d)
}

// ZPhase calls the C ZPhase operation; see package cubiceos for units and validation.
func ZPhase(f cubiceos.Family, a, b float64, phase cubiceos.Phase) (float64, error) {
	return invoke[float64](10, f, nil, nil, nil, nil, a, b, float64(phase), nil)
}

// RachfordRice calls the C RachfordRice operation; see package cubiceos for units and validation.
func RachfordRice(z, k []float64) (float64, error) {
	return invoke[float64](11, 0, nil, nil, z, k, 0, 0, 0, nil)
}

// TranslatedVolume calls the C TranslatedVolume operation; see package cubiceos for units and validation.
func TranslatedVolume(x, shifts []float64, v float64) (float64, error) {
	return invoke[float64](12, 0, nil, nil, x, shifts, v, 0, 0, nil)
}

// LnPhiShift calls the C LnPhiShift operation; see package cubiceos for units and validation.
func LnPhiShift(shift, t, p float64) (float64, error) {
	return invoke[float64](13, 0, nil, nil, nil, nil, shift, t, p, nil)
}

// PhaseCompositions calls the C PhaseCompositions operation; see package cubiceos for units and validation.
func PhaseCompositions(z, k []float64, v float64, x, y []float64) error {
	if len(x) < len(z) || len(y) < len(z) {
		return cubiceos.PhaseCompositions(z, k, v, x, y)
	}
	var d C.rm_cubiceos_error_detail
	return failure(C.rm_cubiceos_phase_compositions(pointer[float64, C.double](z), C.size_t(len(z)), pointer[float64, C.double](k), C.size_t(len(k)), C.double(v), pointer[float64, C.double](x), pointer[float64, C.double](y), C.size_t(min(len(x), len(y))), &d), &d)
}

// ResidualEnthalpy calls the C ResidualEnthalpy operation; see package cubiceos for units and validation.
func ResidualEnthalpy(m *cubiceos.Mixture[float64], x []float64, t, p, z float64, work []float64) (float64, error) {
	return invoke[float64](14, 0, nil, m, x, nil, t, p, z, work)
}

// ResidualEntropy calls the C ResidualEntropy operation; see package cubiceos for units and validation.
func ResidualEntropy(m *cubiceos.Mixture[float64], x []float64, t, p, z float64, work []float64) (float64, error) {
	return invoke[float64](15, 0, nil, m, x, nil, t, p, z, work)
}

// ResidualGibbs calls the C ResidualGibbs operation; see package cubiceos for units and validation.
func ResidualGibbs(m *cubiceos.Mixture[float64], x []float64, t, p, z float64, work []float64) (float64, error) {
	return invoke[float64](16, 0, nil, m, x, nil, t, p, z, work)
}

// Pressure calls the C Pressure operation; see package cubiceos for units and validation.
func Pressure(m *cubiceos.Mixture[float64], x []float64, t, v float64, work []float64) (float64, error) {
	return invoke[float64](17, 0, nil, m, x, nil, t, v, 0, work)
}

// LnPhi calls the C LnPhi operation; see package cubiceos for units and validation.
func LnPhi(m *cubiceos.Mixture[float64], x []float64, t, p, z float64, work, out []float64) error {
	if len(work) < 3*m.Count() {
		return cubiceos.LnPhi(m, x, t, p, z, work, out)
	}
	var d C.rm_cubiceos_error_detail
	return failure(C.bridge_ln_phi(mixture64(m), pointer[float64, C.double](x), C.size_t(len(x)), C.double(t), C.double(p), C.double(z), pointer[float64, C.double](out), C.size_t(len(out)), &d), &d)
}

// TangentPlaneDistance calls the C TangentPlaneDistance operation; see package cubiceos for units and validation.
func TangentPlaneDistance(m *cubiceos.Mixture[float64], z, w []float64, t, p float64, work []float64) (float64, error) {
	return invoke[float64](18, 0, nil, m, z, w, t, p, 0, work)
}

// StabilityTest calls the C StabilityTest operation; see package cubiceos for units and validation.
func StabilityTest(m *cubiceos.Mixture[float64], z []float64, t, p float64, work, out []float64) (float64, error) {
	return invoke[float64](19, 0, nil, m, z, out, t, p, 0, work)
}

// PtFlash calls the C PtFlash operation; see package cubiceos for units and validation.
func PtFlash(m *cubiceos.Mixture[float64], z []float64, t, p float64, work, x, y []float64) (cubiceos.Flash[float64], error) {
	if len(work) < 6*m.Count() || len(x) < m.Count() || len(y) < m.Count() {
		return cubiceos.PtFlash(m, z, t, p, work, x, y)
	}
	var out C.rm_cubiceos_flash
	var d C.rm_cubiceos_error_detail
	code := C.bridge_pt_flash(mixture64(m), pointer[float64, C.double](z), C.size_t(len(z)), C.double(t), C.double(p), pointer[float64, C.double](x), pointer[float64, C.double](y), C.size_t(min(len(x), len(y))), &out, &d)
	return cubiceos.Flash[float64]{Phase: cubiceos.FlashPhase(out.phase), V: float64(out.v), ZLiquid: float64(out.z_liquid), ZVapor: float64(out.z_vapor), Iterations: uint32(out.iterations)}, failure(code, &d)
}

func mixture32[T cubiceos.Float](m *cubiceos.Mixture[T]) C.rm_cubiceos_mixture_f32 {
	f, comps, kij := mixtureData(m)
	return C.rm_cubiceos_mixture_f32{comps: pointer[cubiceos.Component[T], C.rm_cubiceos_component_f32](comps), comps_len: C.size_t(len(comps)), kij: pointer[T, C.float](kij), kij_len: C.size_t(len(kij)), family: C.int32_t(f)}
}

// OmegaAF32 returns the Rust constant; an invalid family panics.
func OmegaAF32(f cubiceos.Family) float32 {
	return constant(invoke[float32](0, f, nil, nil, nil, nil, 0, 0, 0, nil))
}

// OmegaBF32 returns the Rust constant; an invalid family panics.
func OmegaBF32(f cubiceos.Family) float32 {
	return constant(invoke[float32](1, f, nil, nil, nil, nil, 0, 0, 0, nil))
}

// MFactorF32 calls the C MFactor operation; see package cubiceos for units and validation.
func MFactorF32(f cubiceos.Family, w float32) (float32, error) {
	return invoke[float32](2, f, nil, nil, nil, nil, w, 0, 0, nil)
}

// AlphaF32 calls the C Alpha operation; see package cubiceos for units and validation.
func AlphaF32(f cubiceos.Family, w, tr float32) (float32, error) {
	return invoke[float32](3, f, nil, nil, nil, nil, w, tr, 0, nil)
}

// PureAF32 calls the C PureA operation; see package cubiceos for units and validation.
func PureAF32(f cubiceos.Family, comp *cubiceos.Component[float32], t float32) (float32, error) {
	return invoke[float32](4, f, comp, nil, nil, nil, t, 0, 0, nil)
}

// PureDaDtF32 calls the C PureDaDt operation; see package cubiceos for units and validation.
func PureDaDtF32(f cubiceos.Family, comp *cubiceos.Component[float32], t float32) (float32, error) {
	return invoke[float32](5, f, comp, nil, nil, nil, t, 0, 0, nil)
}

// PureBF32 calls the C PureB operation; see package cubiceos for units and validation.
func PureBF32(f cubiceos.Family, comp *cubiceos.Component[float32]) (float32, error) {
	return invoke[float32](6, f, comp, nil, nil, nil, 0, 0, 0, nil)
}

// WilsonKF32 calls the C WilsonK operation; see package cubiceos for units and validation.
func WilsonKF32(comp *cubiceos.Component[float32], t, p float32) (float32, error) {
	return invoke[float32](7, 0, comp, nil, nil, nil, t, p, 0, nil)
}

// WilsonLnKF32 calls the C WilsonLnK operation; see package cubiceos for units and validation.
func WilsonLnKF32(comp *cubiceos.Component[float32], t, p float32) (float32, error) {
	return invoke[float32](8, 0, comp, nil, nil, nil, t, p, 0, nil)
}

// WilsonPressureF32 calls the C WilsonPressure operation; see package cubiceos for units and validation.
func WilsonPressureF32(comp *cubiceos.Component[float32], t float32) (float32, error) {
	return invoke[float32](9, 0, comp, nil, nil, nil, t, 0, 0, nil)
}

// NewMixtureF32 calls the C NewMixture operation; see package cubiceos for units and validation.
func NewMixtureF32(f cubiceos.Family, comps []cubiceos.Component[float32], kij []float32) (*cubiceos.Mixture[float32], error) {
	m := C.rm_cubiceos_mixture_f32{comps: pointer[cubiceos.Component[float32], C.rm_cubiceos_component_f32](comps), comps_len: C.size_t(len(comps)), kij: pointer[float32, C.float](kij), kij_len: C.size_t(len(kij)), family: C.int32_t(f)}
	var d C.rm_cubiceos_error_detail
	err := failure(C.bridge_mixture_check_f32(m, &d), &d)
	if err != nil {
		return nil, err
	}
	return cubiceos.NewMixture(f, comps, kij)
}

// MixtureParamsF32 calls the C MixtureParams operation; see package cubiceos for units and validation.
func MixtureParamsF32(m *cubiceos.Mixture[float32], x []float32, t float32, work []float32) (cubiceos.MixParams[float32], error) {
	var out C.rm_cubiceos_mix_params_f32
	var d C.rm_cubiceos_error_detail
	code := C.bridge_mixture_params_f32(mixture32(m), pointer[float32, C.float](x), C.size_t(len(x)), C.float(t), pointer[float32, C.float](work), C.size_t(len(work)), &out, &d)
	return cubiceos.MixParams[float32]{A: float32(out.a), B: float32(out.b), DaDt: float32(out.da_dt)}, failure(code, &d)
}

// ReducedF32 is the C form of MixParams.Reduced, in dimensionless units.
func ReducedF32(params cubiceos.MixParams[float32], t, p float32) (cubiceos.Reduced[float32], error) {
	v := C.rm_cubiceos_mix_params_f32{a: C.float(params.A), b: C.float(params.B), da_dt: C.float(params.DaDt)}
	var out C.rm_cubiceos_reduced_values_f32
	var d C.rm_cubiceos_error_detail
	code := C.rm_cubiceos_reduced_f32(&v, C.float(t), C.float(p), &out, &d)
	return cubiceos.Reduced[float32]{A: float32(out.a), B: float32(out.b)}, failure(code, &d)
}

// ZRootsF32 calls the C ZRoots operation; see package cubiceos for units and validation.
func ZRootsF32(f cubiceos.Family, a, b float32) (cubiceos.Roots[float32], error) {
	var out C.rm_cubiceos_roots_f32
	var d C.rm_cubiceos_error_detail
	code := C.rm_cubiceos_z_roots_f32(C.int32_t(f), C.float(a), C.float(b), &out, &d)
	return cubiceos.Roots[float32]{Count: int(out.count), Z: [3]float32{float32(out.z[0]), float32(out.z[1]), float32(out.z[2])}}, failure(code, &d)
}

// ZPhaseF32 calls the C ZPhase operation; see package cubiceos for units and validation.
func ZPhaseF32(f cubiceos.Family, a, b float32, phase cubiceos.Phase) (float32, error) {
	return invoke[float32](10, f, nil, nil, nil, nil, a, b, float32(phase), nil)
}

// RachfordRiceF32 calls the C RachfordRice operation; see package cubiceos for units and validation.
func RachfordRiceF32(z, k []float32) (float32, error) {
	return invoke[float32](11, 0, nil, nil, z, k, 0, 0, 0, nil)
}

// TranslatedVolumeF32 calls the C TranslatedVolume operation; see package cubiceos for units and validation.
func TranslatedVolumeF32(x, shifts []float32, v float32) (float32, error) {
	return invoke[float32](12, 0, nil, nil, x, shifts, v, 0, 0, nil)
}

// LnPhiShiftF32 calls the C LnPhiShift operation; see package cubiceos for units and validation.
func LnPhiShiftF32(shift, t, p float32) (float32, error) {
	return invoke[float32](13, 0, nil, nil, nil, nil, shift, t, p, nil)
}

// PhaseCompositionsF32 calls the C PhaseCompositions operation; see package cubiceos for units and validation.
func PhaseCompositionsF32(z, k []float32, v float32, x, y []float32) error {
	if len(x) < len(z) || len(y) < len(z) {
		return cubiceos.PhaseCompositions(z, k, v, x, y)
	}
	var d C.rm_cubiceos_error_detail
	return failure(C.rm_cubiceos_phase_compositions_f32(pointer[float32, C.float](z), C.size_t(len(z)), pointer[float32, C.float](k), C.size_t(len(k)), C.float(v), pointer[float32, C.float](x), pointer[float32, C.float](y), C.size_t(min(len(x), len(y))), &d), &d)
}

// ResidualEnthalpyF32 calls the C ResidualEnthalpy operation; see package cubiceos for units and validation.
func ResidualEnthalpyF32(m *cubiceos.Mixture[float32], x []float32, t, p, z float32, work []float32) (float32, error) {
	return invoke[float32](14, 0, nil, m, x, nil, t, p, z, work)
}

// ResidualEntropyF32 calls the C ResidualEntropy operation; see package cubiceos for units and validation.
func ResidualEntropyF32(m *cubiceos.Mixture[float32], x []float32, t, p, z float32, work []float32) (float32, error) {
	return invoke[float32](15, 0, nil, m, x, nil, t, p, z, work)
}

// ResidualGibbsF32 calls the C ResidualGibbs operation; see package cubiceos for units and validation.
func ResidualGibbsF32(m *cubiceos.Mixture[float32], x []float32, t, p, z float32, work []float32) (float32, error) {
	return invoke[float32](16, 0, nil, m, x, nil, t, p, z, work)
}

// PressureF32 calls the C Pressure operation; see package cubiceos for units and validation.
func PressureF32(m *cubiceos.Mixture[float32], x []float32, t, v float32, work []float32) (float32, error) {
	return invoke[float32](17, 0, nil, m, x, nil, t, v, 0, work)
}

// LnPhiF32 calls the C LnPhi operation; see package cubiceos for units and validation.
func LnPhiF32(m *cubiceos.Mixture[float32], x []float32, t, p, z float32, work, out []float32) error {
	if len(work) < 3*m.Count() {
		return cubiceos.LnPhi(m, x, t, p, z, work, out)
	}
	var d C.rm_cubiceos_error_detail
	return failure(C.bridge_ln_phi_f32(mixture32(m), pointer[float32, C.float](x), C.size_t(len(x)), C.float(t), C.float(p), C.float(z), pointer[float32, C.float](out), C.size_t(len(out)), &d), &d)
}

// TangentPlaneDistanceF32 calls the C TangentPlaneDistance operation; see package cubiceos for units and validation.
func TangentPlaneDistanceF32(m *cubiceos.Mixture[float32], z, w []float32, t, p float32, work []float32) (float32, error) {
	return invoke[float32](18, 0, nil, m, z, w, t, p, 0, work)
}

// StabilityTestF32 calls the C StabilityTest operation; see package cubiceos for units and validation.
func StabilityTestF32(m *cubiceos.Mixture[float32], z []float32, t, p float32, work, out []float32) (float32, error) {
	return invoke[float32](19, 0, nil, m, z, out, t, p, 0, work)
}

// PtFlashF32 calls the C PtFlash operation; see package cubiceos for units and validation.
func PtFlashF32(m *cubiceos.Mixture[float32], z []float32, t, p float32, work, x, y []float32) (cubiceos.Flash[float32], error) {
	if len(work) < 6*m.Count() || len(x) < m.Count() || len(y) < m.Count() {
		return cubiceos.PtFlash(m, z, t, p, work, x, y)
	}
	var out C.rm_cubiceos_flash_f32
	var d C.rm_cubiceos_error_detail
	code := C.bridge_pt_flash_f32(mixture32(m), pointer[float32, C.float](z), C.size_t(len(z)), C.float(t), C.float(p), pointer[float32, C.float](x), pointer[float32, C.float](y), C.size_t(min(len(x), len(y))), &out, &d)
	return cubiceos.Flash[float32]{Phase: cubiceos.FlashPhase(out.phase), V: float32(out.v), ZLiquid: float32(out.z_liquid), ZVapor: float32(out.z_vapor), Iterations: uint32(out.iterations)}, failure(code, &d)
}
