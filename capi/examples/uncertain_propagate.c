#include "ricemath_sky_uncertain.h"
#include <stdio.h>

int main(void) {
    const double value[4] = {1.0, 0.5, 1.2, 0.4};
    const double std_dev[4] = {1e-4, 1e-4, 1e-4, 1e-4};
    double out_value[1] = {0.0};
    double out_std_dev[1] = {0.0};
    int32_t out_note[1] = {0};
    double out_grad[4] = {0.0, 0.0, 0.0, 0.0};
    rm_measured ra1 = {1.0, 1e-4};
    rm_measured dec1 = {0.5, 1e-4};
    rm_measured ra2 = {1.2, 1e-4};
    rm_measured dec2 = {0.4, 1e-4};
    rm_measured_out out = {0.0, 0.0, 0};
    if (rm_sky_angular_separation_propagate(value, std_dev, NULL, out_value, out_std_dev,
                                            out_note, out_grad, NULL) != 0) { return 1; }
    if (rm_sky_angular_separation_u(ra1, dec1, ra2, dec2, &out, NULL) != 0) { return 1; }
    (void)printf("propagate %.9f +- %.3e note %d\n", out_value[0], out_std_dev[0], (int)out_note[0]);
    (void)printf("measured  %.9f +- %.3e note %d\n", out.value, out.std_dev, (int)out.note);
    (void)printf("gradient %.6f %.6f %.6f %.6f\n", out_grad[0], out_grad[1], out_grad[2], out_grad[3]);
    return 0;
}
