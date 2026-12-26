# Methods: whole_task (src/whole_task.rs)

## sun_times

Calculates sunrise, solar noon, sunset, civil, nautical and astronomical dawn and dusk, and the length of
the day, for one calendar date and place, in local clock hours. Steps: the start of the clock day in UT is
`julian_day(year, month, day) - utc_offset_hours / 24`; delta T is `delta_t(year + (month - 0.5) / 12)`;
`sun_rise_set` and `twilight` (civil, nautical, astronomical) are called with the latitude and longitude
in radians (degrees times `pi / 180`); a time in hours is `(event - start) * 24`. UTC is used as UT1: the
difference is less than 1 second. The day length is `sunset - sunrise` when both exist and the sunset is
later. With no sunrise and no sunset it is 24 hours when the altitude of the Sun at noon (`pi/2` minus the
distance between latitude and declination) is above `SUN_RISE_SET_ALTITUDE`, and 0 hours if not. With one
event only, or a sunset before the sunrise, it is the time with the Sun up in the clock day from the
events, 0 h and 24 h. Range: `utc_offset_hours` in `[-14, 14]`, `latitude_deg` in `[-90, 90]`,
`longitude_deg` in `[-180, 180]`, a real date; the horizon is flat and the refraction is normal. 
Definition: `sun_times` is defined as the composition of `julian_day`, `delta_t`, `sun_rise_set` and
`twilight` stated above, with the hours `(event - start) * 24` and the day-length rule above. It adds no
formula; no source is named.
