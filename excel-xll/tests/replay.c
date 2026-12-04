/* Included by the harness: the gate links one test translation unit. */
#include <stdlib.h>
#include <inttypes.h>
static const char *const replay_names[] = {
"omega_a", "omega_b", "m_factor", "alpha", "pure_a", "pure_da_dt", "pure_b", "mixture_params", "mixture_d2a_dt2", "rachford_rice", "phase_compositions", "residual_enthalpy", "residual_entropy", "residual_gibbs", "z_roots", "z_phase", "pressure", "translated_volume", "ln_phi_shift", "wilson_k", "wilson_ln_k", "wilson_pressure", "wilson_bubble_pressure", "wilson_dew_pressure", "wilson_bubble_temperature", "wilson_dew_temperature", "wilson_vapor_fraction", "wilson_flash", "ln_phi", "tangent_plane_distance", "stability_test", "saturation_pressure", "saturation_z", "saturation_temperature", "bubble_pressure", "dew_pressure", "pt_flash"};

static size_t unpack(char *text, double *values, size_t capacity) {
    if (strcmp(text, "-") == 0) { return 0; }
    size_t n = 0; char *end = text;
    while (*end != '\0' && n < capacity) {
        char *start = end; uint64_t bits = strtoull(start, &end, 16);
        if (end - start != 16 || (*end != ',' && *end != '\0')) { return capacity + 1; }
        memcpy(&values[n++], &bits, sizeof bits);
        if (*end == ',') { ++end; }
    }
    return *end == '\0' ? n : capacity + 1;
}
