% EXAMPLE Compute a date, Sun position, Moon illumination and refraction.
% Copyright (c) 2026 Kevin J. Rice
jd = ricemath.sky.julian_day(2024, 3, 20.5);
sun = ricemath.sky.sun_position(jd);
moon = ricemath.sky.moon_illumination(jd);
correction = ricemath.sky.refraction_from_true(0.1, 1010, 10);
[unused, err] = ricemath.sky.julian_day(2024, 13, 1);
fprintf('Julian day: %.12g\n', jd);
fprintf('Sun right ascension (rad): %.12g\n', sun.right_ascension);
fprintf('Moon illuminated fraction: %.12g\n', moon.illuminated_fraction);
fprintf('Refraction (rad): %.12g\n', correction);
fprintf('Invalid month: %s, status %.12g, field %s\n', err.kind_name, err.status, err.field);
