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
        printf("%s unavailable\n", label);
        return 0;
    }
    if ((o->note & 255) == RM_CUBICEOS_NOTE_NEAR_LIMIT) {
        printf("%s near_limit, input %d: %.9g +- %.4g\n", label, o->note / 256 - 1, o->value, o->std_dev);
        return 1;
    }
    printf("%s %.9g +- %.4g\n", label, o->value, o->std_dev);
    return 1;
}

int main(void)
{
    rm_cubiceos_error_detail detail;
    int32_t code;
    double alpha_plain;
    const double alpha_value[2] = {0.2, 0.9};
    const double alpha_sd[2] = {0.01, 0.02};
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
    int r;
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
    for (r = 0; r < 3; r++) {
        char label[16];
        (void)sprintf(label, "z root %d", r);
        (void)usable(label, code, &zr[r]);
    }
    code = rm_cubiceos_alpha_propagate(RM_CUBICEOS_FAMILY_PR, alpha_value, alpha_sd, NULL, &alpha_out, &alpha_sd_out,
                                       alpha_grad, &alpha_note, &detail);
    if (code != 0) { return 1; }
    printf("alpha propagate %.9g +- %.4g note %" PRId32 " grad %.6g %.6g\n", alpha_out, alpha_sd_out, alpha_note,
           alpha_grad[0], alpha_grad[1]);
    return 0;
}
