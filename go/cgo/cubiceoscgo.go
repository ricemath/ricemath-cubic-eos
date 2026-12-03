//go:build cgo

package cubiceoscgo

/*
#cgo CFLAGS: -I${SRCDIR}/../../capi/include
#cgo LDFLAGS: ${SRCDIR}/../../target/release/libricemath_cubic_eos_capi.a -ldl -lpthread -lm
#include "ricemath_cubiceos.h"
// Pass mixtures by value so a Go object containing Go pointers never crosses by pointer.
static inline int32_t bridge_ln_phi(rm_cubiceos_mixture mixture, const double *x, size_t x_len, double t, double p, double z, double *out, size_t out_len, rm_cubiceos_error_detail *detail) { return rm_cubiceos_ln_phi(&mixture, x, x_len, t, p, z, out, out_len, detail); }
static inline int32_t bridge_ln_phi_f32(rm_cubiceos_mixture_f32 mixture, const float *x, size_t x_len, float t, float p, float z, float *out, size_t out_len, rm_cubiceos_error_detail *detail) { return rm_cubiceos_ln_phi_f32(&mixture, x, x_len, t, p, z, out, out_len, detail); }
static inline int32_t bridge_residual_enthalpy(rm_cubiceos_mixture mixture, const double *x, size_t x_len, double t, double p, double z, double *out, rm_cubiceos_error_detail *detail) { return rm_cubiceos_residual_enthalpy(&mixture, x, x_len, t, p, z, out, detail); }
static inline int32_t bridge_residual_enthalpy_f32(rm_cubiceos_mixture_f32 mixture, const float *x, size_t x_len, float t, float p, float z, float *out, rm_cubiceos_error_detail *detail) { return rm_cubiceos_residual_enthalpy_f32(&mixture, x, x_len, t, p, z, out, detail); }
static inline int32_t bridge_residual_entropy(rm_cubiceos_mixture mixture, const double *x, size_t x_len, double t, double p, double z, double *out, rm_cubiceos_error_detail *detail) { return rm_cubiceos_residual_entropy(&mixture, x, x_len, t, p, z, out, detail); }
static inline int32_t bridge_residual_entropy_f32(rm_cubiceos_mixture_f32 mixture, const float *x, size_t x_len, float t, float p, float z, float *out, rm_cubiceos_error_detail *detail) { return rm_cubiceos_residual_entropy_f32(&mixture, x, x_len, t, p, z, out, detail); }
static inline int32_t bridge_residual_gibbs(rm_cubiceos_mixture mixture, const double *x, size_t x_len, double t, double p, double z, double *out, rm_cubiceos_error_detail *detail) { return rm_cubiceos_residual_gibbs(&mixture, x, x_len, t, p, z, out, detail); }
static inline int32_t bridge_residual_gibbs_f32(rm_cubiceos_mixture_f32 mixture, const float *x, size_t x_len, float t, float p, float z, float *out, rm_cubiceos_error_detail *detail) { return rm_cubiceos_residual_gibbs_f32(&mixture, x, x_len, t, p, z, out, detail); }
static inline int32_t bridge_pressure(rm_cubiceos_mixture mixture, const double *x, size_t x_len, double t, double v, double *out, rm_cubiceos_error_detail *detail) { return rm_cubiceos_pressure(&mixture, x, x_len, t, v, out, detail); }
static inline int32_t bridge_pressure_f32(rm_cubiceos_mixture_f32 mixture, const float *x, size_t x_len, float t, float v, float *out, rm_cubiceos_error_detail *detail) { return rm_cubiceos_pressure_f32(&mixture, x, x_len, t, v, out, detail); }
static inline int32_t bridge_tangent_plane_distance(rm_cubiceos_mixture mixture, const double *z, size_t z_len, const double *w, size_t w_len, double t, double p, double *out, rm_cubiceos_error_detail *detail) { return rm_cubiceos_tangent_plane_distance(&mixture, z, z_len, w, w_len, t, p, out, detail); }
static inline int32_t bridge_tangent_plane_distance_f32(rm_cubiceos_mixture_f32 mixture, const float *z, size_t z_len, const float *w, size_t w_len, float t, float p, float *out, rm_cubiceos_error_detail *detail) { return rm_cubiceos_tangent_plane_distance_f32(&mixture, z, z_len, w, w_len, t, p, out, detail); }
static inline int32_t bridge_stability_test(rm_cubiceos_mixture mixture, const double *z, size_t z_len, double t, double p, double *out, size_t out_len, double *tm, rm_cubiceos_error_detail *detail) { return rm_cubiceos_stability_test(&mixture, z, z_len, t, p, out, out_len, tm, detail); }
static inline int32_t bridge_stability_test_f32(rm_cubiceos_mixture_f32 mixture, const float *z, size_t z_len, float t, float p, float *out, size_t out_len, float *tm, rm_cubiceos_error_detail *detail) { return rm_cubiceos_stability_test_f32(&mixture, z, z_len, t, p, out, out_len, tm, detail); }
static inline int32_t bridge_pt_flash(rm_cubiceos_mixture mixture, const double *z, size_t z_len, double t, double p, double *x, double *y, size_t xy_len, rm_cubiceos_flash *out, rm_cubiceos_error_detail *detail) { return rm_cubiceos_pt_flash(&mixture, z, z_len, t, p, x, y, xy_len, out, detail); }
static inline int32_t bridge_pt_flash_f32(rm_cubiceos_mixture_f32 mixture, const float *z, size_t z_len, float t, float p, float *x, float *y, size_t xy_len, rm_cubiceos_flash_f32 *out, rm_cubiceos_error_detail *detail) { return rm_cubiceos_pt_flash_f32(&mixture, z, z_len, t, p, x, y, xy_len, out, detail); }
static inline int32_t bridge_mixture_check(rm_cubiceos_mixture mixture, rm_cubiceos_error_detail *detail) { return rm_cubiceos_mixture_check(&mixture, detail); }
static inline int32_t bridge_mixture_check_f32(rm_cubiceos_mixture_f32 mixture, rm_cubiceos_error_detail *detail) { return rm_cubiceos_mixture_check_f32(&mixture, detail); }
static inline int32_t bridge_mixture_params(rm_cubiceos_mixture mixture, const double *x, size_t x_len, double t, double *work, size_t work_len, rm_cubiceos_mix_params *out, rm_cubiceos_error_detail *detail) { return rm_cubiceos_mixture_params(&mixture, x, x_len, t, work, work_len, out, detail); }
static inline int32_t bridge_mixture_params_f32(rm_cubiceos_mixture_f32 mixture, const float *x, size_t x_len, float t, float *work, size_t work_len, rm_cubiceos_mix_params_f32 *out, rm_cubiceos_error_detail *detail) { return rm_cubiceos_mixture_params_f32(&mixture, x, x_len, t, work, work_len, out, detail); }
*/
import "C"

import (
	"fmt"
	"unsafe"

	c "github.com/ricemath/ricemath-cubic-eos-rust/go"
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
		return &c.InvalidInputError{Name: name, Reason: reason}
	case C.RM_CUBICEOS_NO_VALUE:
		return &c.NoValueError{Reason: reason}
	case C.RM_CUBICEOS_NO_CONVERGENCE:
		return &c.NoConvergenceError{Reason: reason}
	default:
		return fmt.Errorf("cubiceoscgo: C status %s (%d): %s", C.GoString(C.rm_cubiceos_error_kind_name(code)), code, reason)
	}
}

func scalar[T, V c.Float](call func(*V, *C.rm_cubiceos_error_detail) C.int32_t) (T, error) {
	var out V
	var d C.rm_cubiceos_error_detail
	code := call(&out, &d)
	return T(out), failure(code, &d)
}
func constant[T c.Float](out T, err error) T {
	if err != nil {
		panic(err)
	}
	return out
}

func mixture64(m *c.Mixture[float64]) C.rm_cubiceos_mixture {
	n := m.Count()
	kij := make([]float64, n*n)
	for i := range n {
		for j := range n {
			kij[i*n+j] = m.Kij(i, j)
		}
	}
	return C.rm_cubiceos_mixture{comps: pointer[c.Component[float64], C.rm_cubiceos_component](m.Components()), comps_len: C.size_t(n), kij: pointer[float64, C.double](kij), kij_len: C.size_t(len(kij)), family: C.int32_t(m.Family())}
}

// OmegaA returns the Rust constant; an invalid family panics.
func OmegaA(f c.Family) float64 {
	return constant(scalar[float64](func(out *C.double, d *C.rm_cubiceos_error_detail) C.int32_t {
		return C.rm_cubiceos_omega_a(C.int32_t(f), out, d)
	}))
}

// OmegaB returns the Rust constant; an invalid family panics.
func OmegaB(f c.Family) float64 {
	return constant(scalar[float64](func(out *C.double, d *C.rm_cubiceos_error_detail) C.int32_t {
		return C.rm_cubiceos_omega_b(C.int32_t(f), out, d)
	}))
}

// MFactor calls the C MFactor operation; see package cubiceos for units and validation.
func MFactor(f c.Family, w float64) (float64, error) {
	return scalar[float64](func(value *C.double, d *C.rm_cubiceos_error_detail) C.int32_t {
		return C.rm_cubiceos_m_factor(C.int32_t(f), C.double(w), value, d)
	})
}

// Alpha calls the C Alpha operation; see package cubiceos for units and validation.
func Alpha(f c.Family, w, tr float64) (float64, error) {
	return scalar[float64](func(value *C.double, d *C.rm_cubiceos_error_detail) C.int32_t {
		return C.rm_cubiceos_alpha(C.int32_t(f), C.double(w), C.double(tr), value, d)
	})
}

// PureA calls the C PureA operation; see package cubiceos for units and validation.
func PureA(f c.Family, comp *c.Component[float64], t float64) (float64, error) {
	return scalar[float64](func(value *C.double, d *C.rm_cubiceos_error_detail) C.int32_t {
		return C.rm_cubiceos_pure_a(C.int32_t(f), cast[c.Component[float64], C.rm_cubiceos_component](comp), C.double(t), value, d)
	})
}

// PureDaDt calls the C PureDaDt operation; see package cubiceos for units and validation.
func PureDaDt(f c.Family, comp *c.Component[float64], t float64) (float64, error) {
	return scalar[float64](func(value *C.double, d *C.rm_cubiceos_error_detail) C.int32_t {
		return C.rm_cubiceos_pure_da_dt(C.int32_t(f), cast[c.Component[float64], C.rm_cubiceos_component](comp), C.double(t), value, d)
	})
}

// PureB calls the C PureB operation; see package cubiceos for units and validation.
func PureB(f c.Family, comp *c.Component[float64]) (float64, error) {
	return scalar[float64](func(value *C.double, d *C.rm_cubiceos_error_detail) C.int32_t {
		return C.rm_cubiceos_pure_b(C.int32_t(f), cast[c.Component[float64], C.rm_cubiceos_component](comp), value, d)
	})
}

// WilsonK calls the C WilsonK operation; see package cubiceos for units and validation.
func WilsonK(comp *c.Component[float64], t, p float64) (float64, error) {
	return scalar[float64](func(value *C.double, d *C.rm_cubiceos_error_detail) C.int32_t {
		return C.rm_cubiceos_wilson_k(cast[c.Component[float64], C.rm_cubiceos_component](comp), C.double(t), C.double(p), value, d)
	})
}

// WilsonLnK calls the C WilsonLnK operation; see package cubiceos for units and validation.
func WilsonLnK(comp *c.Component[float64], t, p float64) (float64, error) {
	return scalar[float64](func(value *C.double, d *C.rm_cubiceos_error_detail) C.int32_t {
		return C.rm_cubiceos_wilson_ln_k(cast[c.Component[float64], C.rm_cubiceos_component](comp), C.double(t), C.double(p), value, d)
	})
}

// WilsonPressure calls the C WilsonPressure operation; see package cubiceos for units and validation.
func WilsonPressure(comp *c.Component[float64], t float64) (float64, error) {
	return scalar[float64](func(value *C.double, d *C.rm_cubiceos_error_detail) C.int32_t {
		return C.rm_cubiceos_wilson_pressure(cast[c.Component[float64], C.rm_cubiceos_component](comp), C.double(t), value, d)
	})
}

// NewMixture calls the C NewMixture operation; see package cubiceos for units and validation.
func NewMixture(f c.Family, comps []c.Component[float64], kij []float64) (*c.Mixture[float64], error) {
	m := C.rm_cubiceos_mixture{comps: pointer[c.Component[float64], C.rm_cubiceos_component](comps), comps_len: C.size_t(len(comps)), kij: pointer[float64, C.double](kij), kij_len: C.size_t(len(kij)), family: C.int32_t(f)}
	var d C.rm_cubiceos_error_detail
	if err := failure(C.bridge_mixture_check(m, &d), &d); err != nil {
		return nil, err
	}
	return c.NewMixture(f, comps, kij)
}

// MixtureParams calls the C MixtureParams operation; see package cubiceos for units and validation.
func MixtureParams(m *c.Mixture[float64], x []float64, t float64, work []float64) (c.MixParams[float64], error) {
	var out C.rm_cubiceos_mix_params
	var d C.rm_cubiceos_error_detail
	code := C.bridge_mixture_params(mixture64(m), pointer[float64, C.double](x), C.size_t(len(x)), C.double(t), pointer[float64, C.double](work), C.size_t(len(work)), &out, &d)
	return c.MixParams[float64]{A: float64(out.a), B: float64(out.b), DaDt: float64(out.da_dt)}, failure(code, &d)
}

// Reduced is the checked C form of MixParams.Reduced, in dimensionless units.
func Reduced(params c.MixParams[float64], t, p float64) (c.Reduced[float64], error) {
	v := C.rm_cubiceos_mix_params{a: C.double(params.A), b: C.double(params.B), da_dt: C.double(params.DaDt)}
	var out C.rm_cubiceos_reduced_values
	var d C.rm_cubiceos_error_detail
	code := C.rm_cubiceos_reduced(&v, C.double(t), C.double(p), &out, &d)
	return c.Reduced[float64]{A: float64(out.a), B: float64(out.b)}, failure(code, &d)
}

// ZRoots calls the C ZRoots operation; see package cubiceos for units and validation.
func ZRoots(f c.Family, a, b float64) (c.Roots[float64], error) {
	var out C.rm_cubiceos_roots
	var d C.rm_cubiceos_error_detail
	code := C.rm_cubiceos_z_roots(C.int32_t(f), C.double(a), C.double(b), &out, &d)
	return c.Roots[float64]{Count: int(out.count), Z: [3]float64{float64(out.z[0]), float64(out.z[1]), float64(out.z[2])}}, failure(code, &d)
}

// ZPhase calls the C ZPhase operation; see package cubiceos for units and validation.
func ZPhase(f c.Family, a, b float64, phase c.Phase) (float64, error) {
	return scalar[float64](func(value *C.double, d *C.rm_cubiceos_error_detail) C.int32_t {
		return C.rm_cubiceos_z_phase(C.int32_t(f), C.double(a), C.double(b), C.int32_t(phase), value, d)
	})
}

// RachfordRice calls the C RachfordRice operation; see package cubiceos for units and validation.
func RachfordRice(z, k []float64) (float64, error) {
	return scalar[float64](func(value *C.double, d *C.rm_cubiceos_error_detail) C.int32_t {
		return C.rm_cubiceos_rachford_rice(pointer[float64, C.double](z), C.size_t(len(z)), pointer[float64, C.double](k), C.size_t(len(k)), value, d)
	})
}

// TranslatedVolume calls the C TranslatedVolume operation; see package cubiceos for units and validation.
func TranslatedVolume(x, shifts []float64, v float64) (float64, error) {
	return scalar[float64](func(value *C.double, d *C.rm_cubiceos_error_detail) C.int32_t {
		return C.rm_cubiceos_translated_volume(pointer[float64, C.double](x), C.size_t(len(x)), pointer[float64, C.double](shifts), C.size_t(len(shifts)), C.double(v), value, d)
	})
}

// LnPhiShift calls the C LnPhiShift operation; see package cubiceos for units and validation.
func LnPhiShift(shift, t, p float64) (float64, error) {
	return scalar[float64](func(value *C.double, d *C.rm_cubiceos_error_detail) C.int32_t {
		return C.rm_cubiceos_ln_phi_shift(C.double(shift), C.double(t), C.double(p), value, d)
	})
}

// PhaseCompositions calls the C PhaseCompositions operation; see package cubiceos for units and validation.
func PhaseCompositions(z, k []float64, v float64, x, y []float64) error {
	if len(x) < len(z) || len(y) < len(z) {
		return c.PhaseCompositions(z, k, v, x, y)
	}
	var d C.rm_cubiceos_error_detail
	return failure(C.rm_cubiceos_phase_compositions(pointer[float64, C.double](z), C.size_t(len(z)), pointer[float64, C.double](k), C.size_t(len(k)), C.double(v), pointer[float64, C.double](x), pointer[float64, C.double](y), C.size_t(min(len(x), len(y))), &d), &d)
}

// ResidualEnthalpy calls the C ResidualEnthalpy operation; see package cubiceos for units and validation.
func ResidualEnthalpy(m *c.Mixture[float64], x []float64, t, p, z float64, work []float64) (float64, error) {
	if len(work) < 3*m.Count() {
		return c.ResidualEnthalpy(m, x, t, p, z, work)
	}
	return scalar[float64](func(value *C.double, d *C.rm_cubiceos_error_detail) C.int32_t {
		return C.bridge_residual_enthalpy(mixture64(m), pointer[float64, C.double](x), C.size_t(len(x)), C.double(t), C.double(p), C.double(z), value, d)
	})
}

// ResidualEntropy calls the C ResidualEntropy operation; see package cubiceos for units and validation.
func ResidualEntropy(m *c.Mixture[float64], x []float64, t, p, z float64, work []float64) (float64, error) {
	if len(work) < 3*m.Count() {
		return c.ResidualEntropy(m, x, t, p, z, work)
	}
	return scalar[float64](func(value *C.double, d *C.rm_cubiceos_error_detail) C.int32_t {
		return C.bridge_residual_entropy(mixture64(m), pointer[float64, C.double](x), C.size_t(len(x)), C.double(t), C.double(p), C.double(z), value, d)
	})
}

// ResidualGibbs calls the C ResidualGibbs operation; see package cubiceos for units and validation.
func ResidualGibbs(m *c.Mixture[float64], x []float64, t, p, z float64, work []float64) (float64, error) {
	if len(work) < 3*m.Count() {
		return c.ResidualGibbs(m, x, t, p, z, work)
	}
	return scalar[float64](func(value *C.double, d *C.rm_cubiceos_error_detail) C.int32_t {
		return C.bridge_residual_gibbs(mixture64(m), pointer[float64, C.double](x), C.size_t(len(x)), C.double(t), C.double(p), C.double(z), value, d)
	})
}

// Pressure calls the C Pressure operation; see package cubiceos for units and validation.
func Pressure(m *c.Mixture[float64], x []float64, t, v float64, work []float64) (float64, error) {
	if len(work) < 3*m.Count() {
		return c.Pressure(m, x, t, v, work)
	}
	return scalar[float64](func(value *C.double, d *C.rm_cubiceos_error_detail) C.int32_t {
		return C.bridge_pressure(mixture64(m), pointer[float64, C.double](x), C.size_t(len(x)), C.double(t), C.double(v), value, d)
	})
}

// LnPhi calls the C LnPhi operation; see package cubiceos for units and validation.
func LnPhi(m *c.Mixture[float64], x []float64, t, p, z float64, work, out []float64) error {
	if len(work) < 3*m.Count() {
		return c.LnPhi(m, x, t, p, z, work, out)
	}
	var d C.rm_cubiceos_error_detail
	return failure(C.bridge_ln_phi(mixture64(m), pointer[float64, C.double](x), C.size_t(len(x)), C.double(t), C.double(p), C.double(z), pointer[float64, C.double](out), C.size_t(len(out)), &d), &d)
}

// TangentPlaneDistance calls the C TangentPlaneDistance operation; see package cubiceos for units and validation.
func TangentPlaneDistance(m *c.Mixture[float64], z, w []float64, t, p float64, work []float64) (float64, error) {
	if len(work) < 5*m.Count() {
		return c.TangentPlaneDistance(m, z, w, t, p, work)
	}
	return scalar[float64](func(value *C.double, d *C.rm_cubiceos_error_detail) C.int32_t {
		return C.bridge_tangent_plane_distance(mixture64(m), pointer[float64, C.double](z), C.size_t(len(z)), pointer[float64, C.double](w), C.size_t(len(w)), C.double(t), C.double(p), value, d)
	})
}

// StabilityTest calls the C StabilityTest operation; see package cubiceos for units and validation.
func StabilityTest(m *c.Mixture[float64], z []float64, t, p float64, work, out []float64) (float64, error) {
	if len(work) < 6*m.Count() {
		return c.StabilityTest(m, z, t, p, work, out)
	}
	return scalar[float64](func(value *C.double, d *C.rm_cubiceos_error_detail) C.int32_t {
		return C.bridge_stability_test(mixture64(m), pointer[float64, C.double](z), C.size_t(len(z)), C.double(t), C.double(p), pointer[float64, C.double](out), C.size_t(len(out)), value, d)
	})
}

// PtFlash calls the C PtFlash operation; see package cubiceos for units and validation.
func PtFlash(m *c.Mixture[float64], z []float64, t, p float64, work, x, y []float64) (c.Flash[float64], error) {
	if len(work) < 6*m.Count() || len(x) < m.Count() || len(y) < m.Count() {
		return c.PtFlash(m, z, t, p, work, x, y)
	}
	var out C.rm_cubiceos_flash
	var d C.rm_cubiceos_error_detail
	code := C.bridge_pt_flash(mixture64(m), pointer[float64, C.double](z), C.size_t(len(z)), C.double(t), C.double(p), pointer[float64, C.double](x), pointer[float64, C.double](y), C.size_t(min(len(x), len(y))), &out, &d)
	return c.Flash[float64]{Phase: c.FlashPhase(out.phase), V: float64(out.v), ZLiquid: float64(out.z_liquid), ZVapor: float64(out.z_vapor), Iterations: uint32(out.iterations)}, failure(code, &d)
}

func mixture32(m *c.Mixture[float32]) C.rm_cubiceos_mixture_f32 {
	n := m.Count()
	kij := make([]float32, n*n)
	for i := range n {
		for j := range n {
			kij[i*n+j] = m.Kij(i, j)
		}
	}
	return C.rm_cubiceos_mixture_f32{comps: pointer[c.Component[float32], C.rm_cubiceos_component_f32](m.Components()), comps_len: C.size_t(n), kij: pointer[float32, C.float](kij), kij_len: C.size_t(len(kij)), family: C.int32_t(m.Family())}
}

// OmegaAF32 returns the Rust constant; an invalid family panics.
func OmegaAF32(f c.Family) float32 {
	return constant(scalar[float32](func(out *C.float, d *C.rm_cubiceos_error_detail) C.int32_t {
		return C.rm_cubiceos_omega_a_f32(C.int32_t(f), out, d)
	}))
}

// OmegaBF32 returns the Rust constant; an invalid family panics.
func OmegaBF32(f c.Family) float32 {
	return constant(scalar[float32](func(out *C.float, d *C.rm_cubiceos_error_detail) C.int32_t {
		return C.rm_cubiceos_omega_b_f32(C.int32_t(f), out, d)
	}))
}

// MFactorF32 calls the C MFactor operation; see package cubiceos for units and validation.
func MFactorF32(f c.Family, w float32) (float32, error) {
	return scalar[float32](func(value *C.float, d *C.rm_cubiceos_error_detail) C.int32_t {
		return C.rm_cubiceos_m_factor_f32(C.int32_t(f), C.float(w), value, d)
	})
}

// AlphaF32 calls the C Alpha operation; see package cubiceos for units and validation.
func AlphaF32(f c.Family, w, tr float32) (float32, error) {
	return scalar[float32](func(value *C.float, d *C.rm_cubiceos_error_detail) C.int32_t {
		return C.rm_cubiceos_alpha_f32(C.int32_t(f), C.float(w), C.float(tr), value, d)
	})
}

// PureAF32 calls the C PureA operation; see package cubiceos for units and validation.
func PureAF32(f c.Family, comp *c.Component[float32], t float32) (float32, error) {
	return scalar[float32](func(value *C.float, d *C.rm_cubiceos_error_detail) C.int32_t {
		return C.rm_cubiceos_pure_a_f32(C.int32_t(f), cast[c.Component[float32], C.rm_cubiceos_component_f32](comp), C.float(t), value, d)
	})
}

// PureDaDtF32 calls the C PureDaDt operation; see package cubiceos for units and validation.
func PureDaDtF32(f c.Family, comp *c.Component[float32], t float32) (float32, error) {
	return scalar[float32](func(value *C.float, d *C.rm_cubiceos_error_detail) C.int32_t {
		return C.rm_cubiceos_pure_da_dt_f32(C.int32_t(f), cast[c.Component[float32], C.rm_cubiceos_component_f32](comp), C.float(t), value, d)
	})
}

// PureBF32 calls the C PureB operation; see package cubiceos for units and validation.
func PureBF32(f c.Family, comp *c.Component[float32]) (float32, error) {
	return scalar[float32](func(value *C.float, d *C.rm_cubiceos_error_detail) C.int32_t {
		return C.rm_cubiceos_pure_b_f32(C.int32_t(f), cast[c.Component[float32], C.rm_cubiceos_component_f32](comp), value, d)
	})
}

// WilsonKF32 calls the C WilsonK operation; see package cubiceos for units and validation.
func WilsonKF32(comp *c.Component[float32], t, p float32) (float32, error) {
	return scalar[float32](func(value *C.float, d *C.rm_cubiceos_error_detail) C.int32_t {
		return C.rm_cubiceos_wilson_k_f32(cast[c.Component[float32], C.rm_cubiceos_component_f32](comp), C.float(t), C.float(p), value, d)
	})
}

// WilsonLnKF32 calls the C WilsonLnK operation; see package cubiceos for units and validation.
func WilsonLnKF32(comp *c.Component[float32], t, p float32) (float32, error) {
	return scalar[float32](func(value *C.float, d *C.rm_cubiceos_error_detail) C.int32_t {
		return C.rm_cubiceos_wilson_ln_k_f32(cast[c.Component[float32], C.rm_cubiceos_component_f32](comp), C.float(t), C.float(p), value, d)
	})
}

// WilsonPressureF32 calls the C WilsonPressure operation; see package cubiceos for units and validation.
func WilsonPressureF32(comp *c.Component[float32], t float32) (float32, error) {
	return scalar[float32](func(value *C.float, d *C.rm_cubiceos_error_detail) C.int32_t {
		return C.rm_cubiceos_wilson_pressure_f32(cast[c.Component[float32], C.rm_cubiceos_component_f32](comp), C.float(t), value, d)
	})
}

// NewMixtureF32 calls the C NewMixture operation; see package cubiceos for units and validation.
func NewMixtureF32(f c.Family, comps []c.Component[float32], kij []float32) (*c.Mixture[float32], error) {
	m := C.rm_cubiceos_mixture_f32{comps: pointer[c.Component[float32], C.rm_cubiceos_component_f32](comps), comps_len: C.size_t(len(comps)), kij: pointer[float32, C.float](kij), kij_len: C.size_t(len(kij)), family: C.int32_t(f)}
	var d C.rm_cubiceos_error_detail
	if err := failure(C.bridge_mixture_check_f32(m, &d), &d); err != nil {
		return nil, err
	}
	return c.NewMixture(f, comps, kij)
}

// MixtureParamsF32 calls the C MixtureParams operation; see package cubiceos for units and validation.
func MixtureParamsF32(m *c.Mixture[float32], x []float32, t float32, work []float32) (c.MixParams[float32], error) {
	var out C.rm_cubiceos_mix_params_f32
	var d C.rm_cubiceos_error_detail
	code := C.bridge_mixture_params_f32(mixture32(m), pointer[float32, C.float](x), C.size_t(len(x)), C.float(t), pointer[float32, C.float](work), C.size_t(len(work)), &out, &d)
	return c.MixParams[float32]{A: float32(out.a), B: float32(out.b), DaDt: float32(out.da_dt)}, failure(code, &d)
}

// ReducedF32 is the checked C form of MixParams.Reduced, in dimensionless units.
func ReducedF32(params c.MixParams[float32], t, p float32) (c.Reduced[float32], error) {
	v := C.rm_cubiceos_mix_params_f32{a: C.float(params.A), b: C.float(params.B), da_dt: C.float(params.DaDt)}
	var out C.rm_cubiceos_reduced_values_f32
	var d C.rm_cubiceos_error_detail
	code := C.rm_cubiceos_reduced_f32(&v, C.float(t), C.float(p), &out, &d)
	return c.Reduced[float32]{A: float32(out.a), B: float32(out.b)}, failure(code, &d)
}

// ZRootsF32 calls the C ZRoots operation; see package cubiceos for units and validation.
func ZRootsF32(f c.Family, a, b float32) (c.Roots[float32], error) {
	var out C.rm_cubiceos_roots_f32
	var d C.rm_cubiceos_error_detail
	code := C.rm_cubiceos_z_roots_f32(C.int32_t(f), C.float(a), C.float(b), &out, &d)
	return c.Roots[float32]{Count: int(out.count), Z: [3]float32{float32(out.z[0]), float32(out.z[1]), float32(out.z[2])}}, failure(code, &d)
}

// ZPhaseF32 calls the C ZPhase operation; see package cubiceos for units and validation.
func ZPhaseF32(f c.Family, a, b float32, phase c.Phase) (float32, error) {
	return scalar[float32](func(value *C.float, d *C.rm_cubiceos_error_detail) C.int32_t {
		return C.rm_cubiceos_z_phase_f32(C.int32_t(f), C.float(a), C.float(b), C.int32_t(phase), value, d)
	})
}

// RachfordRiceF32 calls the C RachfordRice operation; see package cubiceos for units and validation.
func RachfordRiceF32(z, k []float32) (float32, error) {
	return scalar[float32](func(value *C.float, d *C.rm_cubiceos_error_detail) C.int32_t {
		return C.rm_cubiceos_rachford_rice_f32(pointer[float32, C.float](z), C.size_t(len(z)), pointer[float32, C.float](k), C.size_t(len(k)), value, d)
	})
}

// TranslatedVolumeF32 calls the C TranslatedVolume operation; see package cubiceos for units and validation.
func TranslatedVolumeF32(x, shifts []float32, v float32) (float32, error) {
	return scalar[float32](func(value *C.float, d *C.rm_cubiceos_error_detail) C.int32_t {
		return C.rm_cubiceos_translated_volume_f32(pointer[float32, C.float](x), C.size_t(len(x)), pointer[float32, C.float](shifts), C.size_t(len(shifts)), C.float(v), value, d)
	})
}

// LnPhiShiftF32 calls the C LnPhiShift operation; see package cubiceos for units and validation.
func LnPhiShiftF32(shift, t, p float32) (float32, error) {
	return scalar[float32](func(value *C.float, d *C.rm_cubiceos_error_detail) C.int32_t {
		return C.rm_cubiceos_ln_phi_shift_f32(C.float(shift), C.float(t), C.float(p), value, d)
	})
}

// PhaseCompositionsF32 calls the C PhaseCompositions operation; see package cubiceos for units and validation.
func PhaseCompositionsF32(z, k []float32, v float32, x, y []float32) error {
	if len(x) < len(z) || len(y) < len(z) {
		return c.PhaseCompositions(z, k, v, x, y)
	}
	var d C.rm_cubiceos_error_detail
	return failure(C.rm_cubiceos_phase_compositions_f32(pointer[float32, C.float](z), C.size_t(len(z)), pointer[float32, C.float](k), C.size_t(len(k)), C.float(v), pointer[float32, C.float](x), pointer[float32, C.float](y), C.size_t(min(len(x), len(y))), &d), &d)
}

// ResidualEnthalpyF32 calls the C ResidualEnthalpy operation; see package cubiceos for units and validation.
func ResidualEnthalpyF32(m *c.Mixture[float32], x []float32, t, p, z float32, work []float32) (float32, error) {
	if len(work) < 3*m.Count() {
		return c.ResidualEnthalpy(m, x, t, p, z, work)
	}
	return scalar[float32](func(value *C.float, d *C.rm_cubiceos_error_detail) C.int32_t {
		return C.bridge_residual_enthalpy_f32(mixture32(m), pointer[float32, C.float](x), C.size_t(len(x)), C.float(t), C.float(p), C.float(z), value, d)
	})
}

// ResidualEntropyF32 calls the C ResidualEntropy operation; see package cubiceos for units and validation.
func ResidualEntropyF32(m *c.Mixture[float32], x []float32, t, p, z float32, work []float32) (float32, error) {
	if len(work) < 3*m.Count() {
		return c.ResidualEntropy(m, x, t, p, z, work)
	}
	return scalar[float32](func(value *C.float, d *C.rm_cubiceos_error_detail) C.int32_t {
		return C.bridge_residual_entropy_f32(mixture32(m), pointer[float32, C.float](x), C.size_t(len(x)), C.float(t), C.float(p), C.float(z), value, d)
	})
}

// ResidualGibbsF32 calls the C ResidualGibbs operation; see package cubiceos for units and validation.
func ResidualGibbsF32(m *c.Mixture[float32], x []float32, t, p, z float32, work []float32) (float32, error) {
	if len(work) < 3*m.Count() {
		return c.ResidualGibbs(m, x, t, p, z, work)
	}
	return scalar[float32](func(value *C.float, d *C.rm_cubiceos_error_detail) C.int32_t {
		return C.bridge_residual_gibbs_f32(mixture32(m), pointer[float32, C.float](x), C.size_t(len(x)), C.float(t), C.float(p), C.float(z), value, d)
	})
}

// PressureF32 calls the C Pressure operation; see package cubiceos for units and validation.
func PressureF32(m *c.Mixture[float32], x []float32, t, v float32, work []float32) (float32, error) {
	if len(work) < 3*m.Count() {
		return c.Pressure(m, x, t, v, work)
	}
	return scalar[float32](func(value *C.float, d *C.rm_cubiceos_error_detail) C.int32_t {
		return C.bridge_pressure_f32(mixture32(m), pointer[float32, C.float](x), C.size_t(len(x)), C.float(t), C.float(v), value, d)
	})
}

// LnPhiF32 calls the C LnPhi operation; see package cubiceos for units and validation.
func LnPhiF32(m *c.Mixture[float32], x []float32, t, p, z float32, work, out []float32) error {
	if len(work) < 3*m.Count() {
		return c.LnPhi(m, x, t, p, z, work, out)
	}
	var d C.rm_cubiceos_error_detail
	return failure(C.bridge_ln_phi_f32(mixture32(m), pointer[float32, C.float](x), C.size_t(len(x)), C.float(t), C.float(p), C.float(z), pointer[float32, C.float](out), C.size_t(len(out)), &d), &d)
}

// TangentPlaneDistanceF32 calls the C TangentPlaneDistance operation; see package cubiceos for units and validation.
func TangentPlaneDistanceF32(m *c.Mixture[float32], z, w []float32, t, p float32, work []float32) (float32, error) {
	if len(work) < 5*m.Count() {
		return c.TangentPlaneDistance(m, z, w, t, p, work)
	}
	return scalar[float32](func(value *C.float, d *C.rm_cubiceos_error_detail) C.int32_t {
		return C.bridge_tangent_plane_distance_f32(mixture32(m), pointer[float32, C.float](z), C.size_t(len(z)), pointer[float32, C.float](w), C.size_t(len(w)), C.float(t), C.float(p), value, d)
	})
}

// StabilityTestF32 calls the C StabilityTest operation; see package cubiceos for units and validation.
func StabilityTestF32(m *c.Mixture[float32], z []float32, t, p float32, work, out []float32) (float32, error) {
	if len(work) < 6*m.Count() {
		return c.StabilityTest(m, z, t, p, work, out)
	}
	return scalar[float32](func(value *C.float, d *C.rm_cubiceos_error_detail) C.int32_t {
		return C.bridge_stability_test_f32(mixture32(m), pointer[float32, C.float](z), C.size_t(len(z)), C.float(t), C.float(p), pointer[float32, C.float](out), C.size_t(len(out)), value, d)
	})
}

// PtFlashF32 calls the C PtFlash operation; see package cubiceos for units and validation.
func PtFlashF32(m *c.Mixture[float32], z []float32, t, p float32, work, x, y []float32) (c.Flash[float32], error) {
	if len(work) < 6*m.Count() || len(x) < m.Count() || len(y) < m.Count() {
		return c.PtFlash(m, z, t, p, work, x, y)
	}
	var out C.rm_cubiceos_flash_f32
	var d C.rm_cubiceos_error_detail
	code := C.bridge_pt_flash_f32(mixture32(m), pointer[float32, C.float](z), C.size_t(len(z)), C.float(t), C.float(p), pointer[float32, C.float](x), pointer[float32, C.float](y), C.size_t(min(len(x), len(y))), &out, &d)
	return c.Flash[float32]{Phase: c.FlashPhase(out.phase), V: float32(out.v), ZLiquid: float32(out.z_liquid), ZVapor: float32(out.z_vapor), Iterations: uint32(out.iterations)}, failure(code, &d)
}
