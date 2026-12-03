/* Given the generated header, every export links and both precisions obey the C contract. */
#include "ricemath_cubiceos.h"
#include <float.h>
#include <math.h>
#include <stdio.h>
#include <string.h>
#include <stddef.h>
#include <stdint.h>

static size_t checks;
static int failed;
static void check(int ok, const char *name)
{
    ++checks;
    if (!ok) { printf("FAIL: %s\n", name); failed = 1; }
}
#define CHECK(e) check((e), #e)
#define TYPE(n, s) rm_cubiceos_##n##s
#define API(n, s) rm_cubiceos_##n##s
#define CALL(s, n, ...) CHECK(API(n, s)(__VA_ARGS__, NULL) == 0)
#define SCALAR(s, n, ...) (o = (T)NAN, CALL(s, n, __VA_ARGS__, &o), CHECK(isfinite(o)))
#define OFFSET(t, f, n) CHECK(offsetof(t, f) == (n))
/* New exports have their own smoke suite to keep each C test below the lint size limit. */
#define PART2_SUITE(Real, S) \
static void part2##S(void) \
{ \
    typedef Real T; typedef TYPE(component, S) C; typedef TYPE(mixture, S) M; \
    const C comps[2] = {{(T)190.564, (T)4.5992e6, (T)0.01142}, \
                        {(T)425.125, (T)3.796e6, (T)0.201}}; \
    M m = {comps, 2, NULL, 0, 2}; \
    const T feed[2] = {(T)0.4, (T)0.6}; \
    T o; T x[2]; T y[2]; T work[2]; \
    SCALAR(S, wilson_bubble_pressure, comps, 2, feed, 2, (T)250); \
    SCALAR(S, wilson_dew_pressure, comps, 2, feed, 2, (T)250); \
    SCALAR(S, wilson_bubble_temperature, comps, 2, feed, 2, (T)3e6); \
    SCALAR(S, wilson_dew_temperature, comps, 2, feed, 2, (T)3e6); \
    SCALAR(S, wilson_vapor_fraction, comps, 2, feed, 2, (T)250, (T)3e6, work, 2); \
    CHECK(isfinite(work[0]) && isfinite(work[1])); \
    SCALAR(S, wilson_flash, comps, 2, feed, 2, (T)250, (T)3e6, work, x, y, 2); \
    CHECK(isfinite(work[0]) && isfinite(x[0]) && isfinite(y[1])); \
    SCALAR(S, saturation_pressure, 2, &comps[1], (T)300); CHECK(o > (T)0); \
    SCALAR(S, saturation_temperature, 2, &comps[1], (T)1e5); CHECK(o > (T)0); \
    CALL(S, saturation_z, 2, &comps[1], (T)300, x); CHECK(x[0] < x[1]); \
    SCALAR(S, bubble_pressure, &m, feed, 2, (T)300, y, 2); CHECK(isfinite(y[0])); \
    SCALAR(S, dew_pressure, &m, feed, 2, (T)300, x, 2); CHECK(isfinite(x[0])); \
    CHECK(API(wilson_dew_pressure, S)(comps, 2, feed, 2, (T)-1, &o, NULL) == 1281); \
}
PART2_SUITE(double, )
PART2_SUITE(float, _f32)

#define SUITE(Real, S, EPS, TOL) \
static void run##S(void) \
{ \
    typedef Real T; typedef TYPE(component, S) C; typedef TYPE(mixture, S) M; \
    typedef TYPE(mix_params, S) P; typedef TYPE(reduced_values, S) R; \
    typedef TYPE(roots, S) Z; typedef TYPE(flash, S) F; \
    const C comps[2] = {{(T)190.564, (T)4.5992e6, (T)0.01142}, \
                        {(T)425.125, (T)3.796e6, (T)0.201}}; \
    M m = {comps, 2, NULL, 0, 2}; C bad = comps[0]; \
    const T feed[2] = {(T)0.4, (T)0.6}; const T pure[2] = {(T)2, (T)0}; \
    const T endpoint[2] = {(T)0.75, (T)0.25}; const T k[2] = {(T)2, (T)0.5}; \
    const T shifts[2] = {(T)1e-6, (T)2e-6}; \
    T o = (T)7; T x[2] = {(T)7, (T)8}; T y[2] = {(T)9, (T)10}; T work[6]; T root; \
    P params = {0}; R reduced = {0}; Z roots = {0}; F flash = {0}; \
    CHECK(sizeof(C) == 3 * sizeof(T)); OFFSET(C, tc, 0); \
    OFFSET(C, pc, sizeof(T)); OFFSET(C, omega, 2 * sizeof(T)); \
    CHECK(sizeof(P) == 3 * sizeof(T)); OFFSET(P, a, 0); \
    OFFSET(P, b, sizeof(T)); OFFSET(P, da_dt, 2 * sizeof(T)); \
    CHECK(sizeof(R) == 2 * sizeof(T)); OFFSET(R, a, 0); OFFSET(R, b, sizeof(T)); \
    CHECK(sizeof(F) == 3 * sizeof(T) + 8); OFFSET(F, v, 0); \
    OFFSET(F, z_liquid, sizeof(T)); OFFSET(F, z_vapor, 2 * sizeof(T)); \
    OFFSET(F, phase, 3 * sizeof(T)); OFFSET(F, iterations, 3 * sizeof(T) + 4); \
    CHECK(sizeof(flash.iterations) == sizeof(uint32_t)); \
    if (sizeof(void *) == 8) { \
        CHECK(sizeof(M) == 40); OFFSET(M, comps, 0); OFFSET(M, comps_len, 8); \
        OFFSET(M, kij, 16); OFFSET(M, kij_len, 24); OFFSET(M, family, 32); \
        CHECK(sizeof(Z) == (sizeof(T) == 8 ? 32 : 24)); \
        OFFSET(Z, count, 0); OFFSET(Z, z, 8); \
    } \
    SCALAR(S, omega_a, 0); CHECK(o == (T)0.421875); \
    SCALAR(S, omega_b, 0); CHECK(o == (T)0.125); \
    SCALAR(S, m_factor, 2, (T)0); CHECK(fabs((double)o - 0.37464) <= 1e-7 * 0.37464); \
    SCALAR(S, alpha, 2, (T)0.2, (T)1); CHECK(o == (T)1); \
    SCALAR(S, wilson_k, &comps[0], comps[0].tc, comps[0].pc); CHECK(o == (T)1); \
    SCALAR(S, pure_b, 0, &comps[0]); \
    CHECK(fabs((double)o - 0.125 * RM_CUBICEOS_GAS_CONSTANT * (double)comps[0].tc / (double)comps[0].pc) \
          <= 4 * (double)(EPS) * fabs((double)o)); \
    SCALAR(S, pure_a, 2, &comps[0], (T)300); \
    SCALAR(S, pure_da_dt, 2, &comps[0], (T)300); \
    SCALAR(S, wilson_k, &comps[0], (T)300, (T)5e6); \
    SCALAR(S, wilson_ln_k, &comps[0], (T)300, (T)5e6); \
    SCALAR(S, wilson_pressure, &comps[0], (T)300); \
    CALL(S, mixture_check, &m); \
    CALL(S, mixture_params, &m, feed, 2, (T)300, work, 6, &params); \
    CHECK(isfinite(params.a) && isfinite(params.b) && isfinite(params.da_dt)); \
    SCALAR(S, mixture_d2a_dt2, &m, feed, 2, (T)300, work, 6); CHECK(isfinite(o)); \
    CALL(S, reduced, &params, (T)300, (T)5e6, &reduced); \
    CHECK(isfinite(reduced.a) && isfinite(reduced.b)); \
    CALL(S, z_roots, 2, (T)0, (T)0.01, &roots); CHECK(roots.count == 1); \
    CHECK(fabs((double)roots.z[0] - 1.01) <= 16 * (double)(EPS) * 1.01); \
    SCALAR(S, z_phase, 2, reduced.a, reduced.b, 2); root = o; \
    SCALAR(S, translated_volume, feed, 2, shifts, 2, (T)1e-3); \
    SCALAR(S, ln_phi_shift, shifts[0], (T)300, (T)5e6); \
    CALL(S, ln_phi, &m, feed, 2, (T)300, (T)5e6, root, x, 2); \
    CHECK(isfinite(x[0]) && isfinite(x[1])); \
    SCALAR(S, residual_enthalpy, &m, feed, 2, (T)300, (T)5e6, root); \
    SCALAR(S, residual_entropy, &m, feed, 2, (T)300, (T)5e6, root); \
    SCALAR(S, residual_gibbs, &m, feed, 2, (T)300, (T)5e6, root); \
    SCALAR(S, pressure, &m, feed, 2, (T)300, (T)1e-3); \
    SCALAR(S, rachford_rice, endpoint, 2, k, 2); \
    CALL(S, phase_compositions, endpoint, 2, k, 2, (T)0, x, y, 2); \
    CHECK(x[0] == endpoint[0] && x[1] == endpoint[1]); \
    CHECK(y[0] == (T)1.5 && y[1] == (T)0.125); \
    SCALAR(S, tangent_plane_distance, &m, feed, 2, feed, 2, (T)300, (T)1e6); CHECK(o == (T)0); \
    CALL(S, stability_test, &m, pure, 2, (T)300, (T)1e6, x, 2, &o); \
    CHECK(o == (T)0 && x[0] == (T)1 && x[1] == (T)0); \
    CALL(S, pt_flash, &m, feed, 2, (T)250, (T)3e6, x, y, 2, &flash); \
    CHECK(flash.phase == RM_CUBICEOS_FLASH_TWO_PHASE); CHECK(flash.v > (T)0 && flash.v < (T)1); \
    for (size_t i = 0; i < 2; ++i) { \
        CHECK(fabs((1 - (double)flash.v) * (double)x[i] + (double)flash.v * (double)y[i] - (double)feed[i]) <= (TOL)); \
    } \
    o = (T)7; CHECK(API(pure_a, S)(2, &comps[0], (T)-1, &o, NULL) == 769); CHECK(o == (T)7); \
    bad.pc = (T)0; CHECK(API(pure_a, S)(2, &bad, (T)300, &o, NULL) == 513); CHECK(o == (T)7); \
    CHECK(API(pure_a, S)(9, &comps[0], (T)300, &o, NULL) == 257); CHECK(o == (T)7); \
    CHECK(API(pure_a, S)(2, &comps[0], (T)300, NULL, NULL) == 1028); CHECK(o == (T)7); \
    m.comps_len = 65; CHECK(API(mixture_check, S)(&m, NULL) == 257); m.comps_len = 2; \
    x[0] = (T)7; x[1] = (T)8; \
    CHECK(API(ln_phi, S)(&m, feed, 2, (T)300, (T)5e6, root, x, 1, NULL) == 1793); \
    CHECK(x[0] == (T)7 && x[1] == (T)8); \
}
SUITE(double, , DBL_EPSILON, 1e-12)
SUITE(float, _f32, FLT_EPSILON, 1e-5)

static void detail_checks(void)
{
    typedef rm_cubiceos_error_detail E;
    const rm_cubiceos_component comp = {190.564, 4.5992e6, 0.01142};
    E d;
    unsigned char bytes[sizeof(E)];
    const unsigned char zero[sizeof(E)] = {0};
    double o = 7;
    CHECK(sizeof(E) == 208);
    OFFSET(E, code, 0); OFFSET(E, set, 4); OFFSET(E, expected, 8); OFFSET(E, found, 16);
    OFFSET(E, index, 24); OFFSET(E, expected_value, 32); OFFSET(E, found_value, 40);
    OFFSET(E, field, 48); OFFSET(E, reason, 80);
    memset(&d, 0xA5, sizeof d);
    CHECK(rm_cubiceos_pure_a(2, &comp, -1, &o, &d) == 769);
    CHECK(d.code == 769 && d.set == 0 && strcmp(d.field, "t") == 0);
    CHECK(strcmp(d.reason, "must be finite and greater than 0") == 0);
    memset(&d, 0xA5, sizeof d);
    CHECK(rm_cubiceos_pure_a(2, &comp, 300, NULL, &d) == 1028);
    CHECK(d.code == 1028 && d.set == 0 && strcmp(d.field, "out") == 0);
    CHECK(strcmp(d.reason, "the pointer is null") == 0);
    CHECK(rm_cubiceos_pure_a(2, &comp, 300, NULL, NULL) == 1028);
    CHECK(rm_cubiceos_pure_a(2, &comp, 300, &o, &d) == 0);
    memcpy(bytes, &d, sizeof bytes);
    CHECK(memcmp(bytes, zero, sizeof bytes) == 0);
}

int main(void)
{
    const char *names[] = {"ok", "invalid_input", "no_value", "no_convergence", "null_pointer", "panic", "unknown_error"};
    run(); run_f32(); part2(); part2_f32(); detail_checks();
    CHECK(rm_cubiceos_error_kind(1 + 256 * 3) == 1);
    for (size_t i = 0; i < 7; ++i) { CHECK(strcmp(rm_cubiceos_error_kind_name((int32_t)i), names[i]) == 0); }
    CHECK(strcmp(rm_cubiceos_error_kind_name(769), "invalid_input") == 0);
    CHECK(strcmp(rm_cubiceos_error_kind_name(99), "unknown") == 0);
    CHECK(strlen(rm_cubiceos_version()) > 0);
    printf("%zu checks\n", checks);
    return failed;
}
