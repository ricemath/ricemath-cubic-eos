#include "ricemath_cubic_eos_uncertain.h"
#include <stdio.h>
#include <inttypes.h>

/* Checks the status and the note of one measured output. Returns 1 when the value may be used. */
static int usable(const char *label, int32_t code, const rm_measured_out *o)
{
    if (code != 0) {
        printf("%s status %" PRId32 " %s\n", label, code, ((code & 255) == RM_CUBICEOS_BAD_STD_DEV) ? "bad_std_dev" : rm_cubiceos_error_kind_name(code));
        return 0;
    }
    /* The note can be set on status 0: always inspect it. */
    if ((o->note & 255) == RM_CUBICEOS_NOTE_UNAVAILABLE) {
        printf("%s unavailable, input %d\n", label, (int)(o->note / 256 - 1));
        return 0;
    }
    if ((o->note & 255) == RM_CUBICEOS_NOTE_NEAR_LIMIT) {
        printf("%s near_limit, input %d: %.9g +- %.4g\n", label, (int)(o->note / 256 - 1), o->value, o->std_dev);
        return 1;
    }
    printf("%s %.9g +- %.4g\n", label, o->value, o->std_dev);
    return 1;
}

int main(void)
{
    const rm_cubiceos_component c[2] = {{190.564, 4.5992e6, 0.01142}, {425.125, 3.796e6, 0.201}};
    const rm_cubiceos_mixture m = {c, 2, NULL, 0, RM_CUBICEOS_FAMILY_PR};
    const double z[2] = {0.4, 0.6};
    double a;
    double k;
    double work[6];
    double x[2];
    double y[2];
    rm_cubiceos_mix_params params;
    rm_cubiceos_flash flash;
    const rm_cubiceos_component_f32 cf[2] = {{190.564f, 4.5992e6f, 0.01142f}, {425.125f, 3.796e6f, 0.201f}};
    const rm_cubiceos_mixture_f32 mf = {cf, 2, NULL, 0, RM_CUBICEOS_FAMILY_PR};
    const float zf[2] = {0.4f, 0.6f};
    float xf[2];
    float yf[2];
    rm_cubiceos_flash_f32 flashf;
    rm_cubiceos_error_detail detail;
    int32_t code;
    double alpha_plain;
    double alpha_value[2] = {0.2, 0.9};
    double alpha_sd[2] = {0.01, 0.02};
    double alpha_out;
    double alpha_sd_out;
    double alpha_grad[2];
    int32_t alpha_note;
    rm_measured omega = {0.2, 0.01};
    rm_measured tr = {0.9, 0.02};
    rm_measured tr_wide = {0.9, 0.6};
    rm_measured tr_bad = {0.9, -1.0};
    rm_measured_out alpha_u;
    rm_measured za = {0.05, 1e-4};
    rm_measured zb = {0.01, 1e-4};
    rm_measured_out zr[3];
    int k;
    if (rm_cubiceos_pure_a(2, &c[0], 250, &a, NULL) != 0) { return 1; }
    printf("pure_a %.15g\n", a);
    if (rm_cubiceos_wilson_k(&c[0], 250, 3e6, &k, NULL) != 0) { return 1; }
    printf("wilson_k %.15g\n", k);
    if (rm_cubiceos_mixture_params(&m, z, 2, 250, work, 6, &params, NULL) != 0) { return 1; }
    printf("mixture_params %.15g %.15g %.15g\n", params.a, params.b, params.da_dt);
    if (rm_cubiceos_pt_flash(&m, z, 2, 250, 3e6, x, y, 2, &flash, NULL) != 0) { return 1; }
    printf("pt_flash %" PRId32 " %.15g %" PRIu32 " %.15g %.15g\n", flash.phase, flash.v, flash.iterations, x[0], y[0]);
    if (rm_cubiceos_pt_flash_f32(&mf, zf, 2, 250, 3e6f, xf, yf, 2, &flashf, NULL) != 0) { return 1; }
    printf("pt_flash_f32 %.6g\n", (double)flashf.v);
    code = rm_cubiceos_pure_a(2, &c[0], -1, &a, &detail);
    printf("pure_a(t=-1) %" PRId32 " %" PRId32 " %s %" PRId32 " %s\n", code, rm_cubiceos_error_kind(code),
           rm_cubiceos_error_kind_name(code), (code / 256 - 1), detail.field);
    if (rm_cubiceos_alpha(RM_CUBICEOS_FAMILY_PR, 0.2, 0.9, &alpha_plain, NULL) != 0) { return 1; }
    printf("alpha plain %.9g\n", alpha_plain);
    code = rm_cubiceos_alpha_u(RM_CUBICEOS_FAMILY_PR, omega, tr, &alpha_u, &detail);
    if (!usable("alpha measured", code, &alpha_u)) { return 1; }
    code = rm_cubiceos_alpha_u(RM_CUBICEOS_FAMILY_PR, omega, tr_wide, &alpha_u, &detail);
    (void)usable("alpha wide tr", code, &alpha_u);
    code = rm_cubiceos_alpha_u(RM_CUBICEOS_FAMILY_PR, omega, tr_bad, &alpha_u, &detail);
    (void)usable("alpha bad std_dev", code, &alpha_u);
    code = rm_cubiceos_z_roots_u(RM_CUBICEOS_FAMILY_PR, za, zb, zr, &detail);
    if (code != 0) { return 1; }
    for (k = 0; k < 3; k++) {
        char label[16];
        (void)sprintf(label, "z root %d", k);
        (void)usable(label, code, &zr[k]);
    }
    code = rm_cubiceos_alpha_propagate(RM_CUBICEOS_FAMILY_PR, alpha_value, alpha_sd, NULL, &alpha_out, &alpha_sd_out,
                                       alpha_grad, &alpha_note, &detail);
    if (code != 0) { return 1; }
    printf("alpha propagate %.9g +- %.4g note %" PRId32 " grad %.6g %.6g\n", alpha_out, alpha_sd_out, alpha_note,
           alpha_grad[0], alpha_grad[1]);
    return 0;
}
