#include "ricemath_cubiceos.h"
#include <stdio.h>

int main(void)
{
    const rm_cubiceos_component c[2] = {{190.564, 4.5992e6, 0.01142}, {425.125, 3.796e6, 0.201}};
    const rm_cubiceos_mixture m = {c, 2, NULL, 0, RM_CUBICEOS_FAMILY_PR};
    const double z[2] = {0.4, 0.6};
    double a, k, work[6], x[2], y[2];
    rm_cubiceos_mix_params params;
    rm_cubiceos_flash flash;
    const rm_cubiceos_component_f32 cf[2] = {{190.564f, 4.5992e6f, 0.01142f}, {425.125f, 3.796e6f, 0.201f}};
    const rm_cubiceos_mixture_f32 mf = {cf, 2, NULL, 0, RM_CUBICEOS_FAMILY_PR};
    const float zf[2] = {0.4f, 0.6f};
    float xf[2], yf[2];
    rm_cubiceos_flash_f32 flashf;
    rm_cubiceos_error_detail detail;
    int32_t code;
    if (rm_cubiceos_pure_a(2, &c[0], 250, &a, NULL) != 0) { return 1; }
    printf("pure_a %.15g\n", a);
    if (rm_cubiceos_wilson_k(&c[0], 250, 3e6, &k, NULL) != 0) { return 1; }
    printf("wilson_k %.15g\n", k);
    if (rm_cubiceos_mixture_params(&m, z, 2, 250, work, 6, &params, NULL) != 0) { return 1; }
    printf("mixture_params %.15g %.15g %.15g\n", params.a, params.b, params.da_dt);
    if (rm_cubiceos_pt_flash(&m, z, 2, 250, 3e6, x, y, 2, &flash, NULL) != 0) { return 1; }
    printf("pt_flash %d %.15g %u %.15g %.15g\n", (int)flash.phase, flash.v, (unsigned int)flash.iterations, x[0], y[0]);
    if (rm_cubiceos_pt_flash_f32(&mf, zf, 2, 250, 3e6f, xf, yf, 2, &flashf, NULL) != 0) { return 1; }
    printf("pt_flash_f32 %.6g\n", (double)flashf.v);
    code = rm_cubiceos_pure_a(2, &c[0], -1, &a, &detail);
    printf("pure_a(t=-1) %d %d %s %d %s\n", (int)code, (int)rm_cubiceos_error_kind(code),
           rm_cubiceos_error_kind_name(code), (int)(code / 256 - 1), detail.field);
    return 0;
}
