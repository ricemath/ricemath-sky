#include "ricemath_sky_uncertain.h"
#include <stdio.h>

int main(void) {
    rm_measured year = {1986.0, 0.5};
    rm_measured_out out = {0.0, 0.0, 0};
    rm_sky_error_detail detail = {0};
    double plain = 0.0;
    int32_t code = rm_sky_delta_t_u(year, &out, &detail);
    if (rm_sky_delta_t(1986.0, &plain, NULL) != 0) { return 1; }
    if (code != 0) { return 1; }
    (void)printf("plain %.6f\nmeasured %.6f +- %.6f\n", plain, out.value, out.std_dev);
    if (out.note != 0) {
        (void)printf("note %d: %s\n", (int)out.note, rm_sky_note_text(out.note));
        (void)printf("kind %d, input %d\n", (int)(out.note % 256), (int)(out.note / 256));
    }
    return 0;
}
