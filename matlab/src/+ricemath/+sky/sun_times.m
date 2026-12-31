function varargout = sun_times(year, month, day, utc_offset_hours, latitude_deg, longitude_deg)
    % SUN_TIMES Return local clock hours for the Sun events of one calendar day.
    % Copyright (c) 2026 Kevin J. Rice
    % Offset includes summer time (-14..14 hours); latitude and longitude are
    % degrees north (-90..90) and east (-180..180). Missing events have flag 0.
    % Example: out = ricemath.sky.sun_times(2026, 6, 21, 1, 51.5, -0.1);
    [varargout{1:nargout}] = ricemath_sky_call('sun_times', year, month, day, ...
                                               utc_offset_hours, latitude_deg, longitude_deg);
end
