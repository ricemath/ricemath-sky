#include "ricemath_sky_uncertain.h"
#include <stdio.h>

int main(void) {
    rm_measured day = {1.0, 0.2};
    rm_measured_out out = {0.0, 0.0, 0};
    rm_sky_error_detail detail = {0};
    double plain = 0.0;
    int32_t code;
    if (rm_sky_julian_day(2000, 1, 1.0, &plain, NULL) != 0) { return 1; }
    code = rm_sky_julian_day_u(2000, 1, day, &out, &detail);
    if (code != 0) { return 1; }
    (void)printf("plain %.3f\nmeasured %.3f +- %.3f\n", plain, out.value, out.std_dev);
    if (out.note != 0) {
        (void)printf("note %d: %s\n", (int)out.note, rm_sky_note_text(out.note));
        (void)printf("kind %d, input %d\n", (int)(out.note % 256), (int)(out.note / 256));
    }
    return 0;
}
