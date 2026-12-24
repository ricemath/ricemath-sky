import re, glob
have = {"julian_day","sun_position","moon_illumination","illuminated_fraction","angular_separation","delta_t"}
out = []
def emit(name, doc, pre, names, n, m, call):
    nm = ", ".join('"%s"' % x for x in names)
    out.append('propagate! { "%s", rm_sky_%s_propagate, rm_sky_%s_propagate_f32,\n[%s], [%s], %d, %d, |x, u, c| %s }'
               % (doc, name, name, pre, nm, n, m, call))
for f in sorted(glob.glob('src/*.rs')):
    s = open(f).read()
    for m in re.finditer(r'pair([12])!\(\s*"(\w+)",\s*"(\w+)",\s*(\w+),\s*(\w+),\s*(\w+),\s*(\w+),\s*(\d+),', s):
        k, mod, plain, u, p, run, inp, n = m.groups()
        if plain in have: continue
        im = re.search(r'const ' + inp + r'\b[^=]*=\s*\[(.*?)\];', s, re.S)
        names = re.findall(r'input!\(\s*"(\w+)"', im.group(1))
        if plain == "unix_from_jd": names = ["jd"]
        call = "ricemath_sky::%s::%s(x, u, c)" % (mod, p)
        if k == "1": call = "one(%s)" % call
        emit(plain, "%s with uncertain inputs." % plain.replace("_", " ").capitalize(), "", names, int(n), int(k), call)
emit("moon_position", "Moon position with an uncertain TT Julian day.", "", ["jd_tt"], 1, 7, "ricemath_sky::moon::moon_position_propagate(x, u, c)")
emit("lunar_shadow_radii", "Lunar shadow radii with an uncertain TT Julian day.", "", ["jd_tt"], 1, 2, "ricemath_sky::phases::lunar_shadow_radii_propagate(x, u, c)")
for q in ["next_moon_quarter","next_moon_apsis","next_moon_node","next_lunar_eclipse","next_solar_eclipse"]:
    emit(q, "Event time of %s with an uncertain start day." % q, "", ["jd_tt"], 1, 1, "one(ricemath_sky::phases::%s_propagate(x, u, c))" % q)
emit("next_solar_longitude", "Next solar longitude with uncertain start day and longitude.", "", ["jd_tt","longitude"], 2, 1, "one(ricemath_sky::sun_events::next_solar_longitude_propagate(x, u, c))")
emit("next_apsis_kepler", "Next apsis of a two-body orbit with uncertain elements.", "apsis: i32",
     ["jd_tt","epoch_jd_tt","mean_anomaly","mean_motion","semi_major_axis","eccentricity"], 6, 2,
     "ricemath_sky::planet_events::next_apsis_kepler_propagate(apsis_of(apsis).map_err(UncertainError::Plain)?, x, u, c)")
print("\n".join(out))
