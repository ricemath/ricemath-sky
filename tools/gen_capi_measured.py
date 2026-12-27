"""Generates capi/src/uncertain_u.rs and the measured block of the optional C header.

Run: python3 -I tools/gen_capi_measured.py
The table lists each in-scope C function whose inputs and outputs are all real numbers (after
the leading integer inputs). One measured value for each real input; one measured output for
each field.
"""

import pathlib

ROOT = pathlib.Path(__file__).resolve().parent.parent
# (module, name, [(pre_c_type, pre_name)], [real inputs], [output fields] or None for one output)
T = [
    ("time", "julian_day", [("int32_t", "year"), ("uint32_t", "month")], ["day"], None),
    ("time", "delta_t", [], ["year"], None),
    ("time", "tt_from_ut1", [], ["jd_ut1", "delta_t"], None),
    ("time", "ut1_from_tt", [], ["jd_tt", "delta_t"], None),
    ("time", "jd_from_unix", [], ["seconds"], None),
    ("time", "unix_from_jd", [], ["jd"], None),
    ("frames", "mean_obliquity", [], ["jd_tt"], None),
    ("frames", "nutation", [], ["jd_tt"], ["longitude", "obliquity"]),
    (
        "frames",
        "ecliptic_to_equatorial",
        [],
        ["longitude", "latitude", "obliquity"],
        ["right_ascension", "declination"],
    ),
    (
        "frames",
        "equatorial_to_horizontal",
        [],
        ["hour_angle", "declination", "latitude"],
        ["azimuth", "altitude"],
    ),
    (
        "frames",
        "horizontal_to_equatorial",
        [],
        ["azimuth", "altitude", "latitude"],
        ["hour_angle", "declination"],
    ),
    (
        "frames",
        "parallactic_angle",
        [],
        ["hour_angle", "declination", "latitude"],
        None,
    ),
    ("frames", "greenwich_mean_sidereal_time", [], ["jd_ut1"], None),
    ("frames", "greenwich_apparent_sidereal_time", [], ["jd_ut1", "jd_tt"], None),
    ("frames", "angular_separation", [], ["ra1", "dec1", "ra2", "dec2"], None),
    (
        "frames",
        "precess_equatorial",
        [],
        ["right_ascension", "declination", "jd_tt_from", "jd_tt_to"],
        ["right_ascension", "declination"],
    ),
    (
        "frames",
        "equatorial_to_ecliptic",
        [],
        ["right_ascension", "declination", "obliquity"],
        ["longitude", "latitude"],
    ),
    (
        "frames",
        "equatorial_to_galactic",
        [],
        ["right_ascension", "declination"],
        ["longitude", "latitude"],
    ),
    (
        "frames",
        "galactic_to_equatorial",
        [],
        ["longitude", "latitude"],
        ["right_ascension", "declination"],
    ),
    (
        "sun",
        "sun_position",
        [],
        ["jd_tt"],
        [
            "true_longitude",
            "apparent_longitude",
            "distance",
            "right_ascension",
            "declination",
        ],
    ),
    ("sun", "equation_of_time", [], ["jd_tt"], None),
    ("sun", "sun_hour_angle", [], ["jd_ut1", "delta_t", "longitude"], None),
    (
        "sun",
        "sun_horizontal",
        [],
        ["jd_ut1", "delta_t", "latitude", "longitude"],
        ["azimuth", "altitude"],
    ),
    (
        "moon",
        "moon_position",
        [],
        ["jd_tt"],
        [
            "longitude",
            "latitude",
            "distance",
            "parallax",
            "apparent_longitude",
            "right_ascension",
            "declination",
        ],
    ),
    (
        "moon",
        "moon_topocentric",
        [],
        ["jd_ut1", "delta_t", "latitude", "longitude", "height_m"],
        ["right_ascension", "declination"],
    ),
    (
        "moon",
        "moon_horizontal",
        [],
        ["jd_ut1", "delta_t", "latitude", "longitude", "height_m"],
        ["azimuth", "altitude"],
    ),
    (
        "parallax",
        "geocentric_observer",
        [],
        ["latitude", "height_m"],
        ["rho_sin", "rho_cos"],
    ),
    (
        "parallax",
        "topocentric_equatorial",
        [],
        [
            "right_ascension",
            "declination",
            "distance_km",
            "latitude",
            "height_m",
            "local_sidereal_time",
        ],
        ["right_ascension", "declination"],
    ),
    (
        "refraction",
        "refraction_from_apparent",
        [],
        ["altitude", "pressure_hpa", "temperature_c"],
        None,
    ),
    (
        "refraction",
        "refraction_from_true",
        [],
        ["altitude", "pressure_hpa", "temperature_c"],
        None,
    ),
    (
        "illumination",
        "phase_angle",
        [],
        ["elongation", "sun_distance_km", "moon_distance_km"],
        None,
    ),
    ("illumination", "illuminated_fraction", [], ["phase_angle"], None),
    (
        "illumination",
        "bright_limb_angle",
        [],
        [
            "sun_right_ascension",
            "sun_declination",
            "moon_right_ascension",
            "moon_declination",
        ],
        None,
    ),
    (
        "phases",
        "moon_illumination",
        [],
        ["jd_tt"],
        ["elongation", "phase_angle", "illuminated_fraction"],
    ),
    ("phases", "lunar_shadow_radii", [], ["jd_tt"], ["umbra", "penumbra"]),
    ("sun_events", "next_solar_longitude", [], ["jd_tt", "longitude"], None),
]

rs = [
    "// Generated by python3 -I tools/gen_capi_measured.py. Do not edit by hand.",
    (
        "//! The measured calls `rm_sky_<name>_u` and `rm_sky_<name>_f32_u`: "
        "one measured value for each"
    ),
    "//! real input, one measured output for each field, error detail last.",
    "",
    "use crate::RmSkyErrorDetail;",
    "use crate::uncertain::{",
    "    MOut, RmMeasured, RmMeasuredF32, RmMeasuredOut, RmMeasuredOutF32, one, run_u,",
    "};",
    "",
    "macro_rules! measured {",
    (
        "    ($doc:literal, $n64:ident, $n32:ident, [$($pre:ident: "
        "$pty:ty),*], [$($a:ident),+], $m:literal,"
    ),
    "     |$x:ident, $u:ident| $call:expr) => {",
    "        #[doc = $doc]",
    "        ///",
    "        /// # Safety",
    (
        "        /// `out` holds the outputs; `detail` is null or writable. "
        "Outputs are written only on status 0."
    ),
    "        #[unsafe(no_mangle)]",
    (
        '        pub unsafe extern "C" fn $n64($($pre: $pty,)* $($a: '
        "RmMeasured,)+ out: *mut RmMeasuredOut,"
    ),
    "            detail: *mut RmSkyErrorDetail) -> i32 {",
    "            let names = [$(stringify!($a)),+];",
    "            let xs = [$($a.value),+];",
    "            let us = [$($a.std_dev),+];",
    "            // SAFETY: the contract is the `# Safety` section above; the layouts match.",
    (
        "            unsafe { run_u::<f64, { 0 $(+ { let _ = stringify!($a); 1 })+ }, $m>("
        "&names, xs, us, out.cast::<MOut<f64>>(), detail, |$x, $u| $call) }"
    ),
    "        }",
    "        #[doc = $doc]",
    "        ///",
    "        /// Single precision: the inputs are widened, the result is rounded.",
    "        ///",
    "        /// # Safety",
    "        /// As the double precision form, with `float` members.",
    "        #[unsafe(no_mangle)]",
    (
        '        pub unsafe extern "C" fn $n32($($pre: $pty,)* $($a: '
        "RmMeasuredF32,)+ out: *mut RmMeasuredOutF32,"
    ),
    "            detail: *mut RmSkyErrorDetail) -> i32 {",
    "            let names = [$(stringify!($a)),+];",
    "            let xs = [$($a.value),+];",
    "            let us = [$($a.std_dev),+];",
    "            // SAFETY: the contract is the `# Safety` section above; the layouts match.",
    (
        "            unsafe { run_u::<f32, { 0 $(+ { let _ = stringify!($a); 1 })+ }, $m>(&names, xs, us, "
        "out.cast::<MOut<f32>>(), detail, |$x, $u| $call) }"
    ),
    "        }",
    "    };",
    "}",
    "",
]
hd = [
    "/* measured calls: begin generated block (python3 -I tools/gen_capi_measured.py) */"
]
for mod, name, pre, ins, outs in T:
    m = 1 if outs is None else len(outs)
    prop = f"ricemath_sky::{mod}::{name}_propagate"
    args = "year, month, x, u, None" if name == "julian_day" else "x, u, None"
    call = f"{prop}({args})"
    if outs is None:
        call = f"one({call})"
    pre_rs = ", ".join(f"{p[1]}: {'i32' if p[0] == 'int32_t' else 'u32'}" for p in pre)
    rs.extend(
        (
            f'measured! {{ "Measured form of `{name}`.", rm_sky_{name}_u, rm_sky_{name}_f32_u,',
            f"[{pre_rs}], [{', '.join(ins)}], {m}, |x, u| {call} }}",
        )
    )
    for suf, ot in (("", "rm_measured_out"), ("_f32", "rm_measured_out_f32")):
        if outs is not None:
            fields = " ".join(f"{ot} {f};" for f in outs)
            hd.append(f"typedef struct {{ {fields} }} rm_sky_{name}_measured{suf};")
    for suf, mt, ot in (
        ("", "rm_measured", "rm_measured_out"),
        ("_f32", "rm_measured_f32", "rm_measured_out_f32"),
    ):
        ot_t = ot if outs is None else f"rm_sky_{name}_measured{suf}"
        params = [f"{t} {nme}" for t, nme in pre] + [f"{mt} {i}" for i in ins]
        params += [f"{ot_t} *out", "rm_sky_error_detail *detail"]
        hd.append(f"int32_t rm_sky_{name}{suf}_u({', '.join(params)});")
hd.append("/* measured calls: end generated block */")

(ROOT / "capi/src/uncertain_u.rs").write_text("\n".join(rs) + "\n")
h = ROOT / "capi/include/ricemath_sky_uncertain.h"
t = h.read_text()
b, e = "/* measured calls: begin", "/* measured calls: end generated block */"
if b in t:
    i = t.index(b)
    j = t.index(e) + len(e)
    t = t[:i] + "\n".join(hd) + t[j:]
else:
    k = t.index("#ifdef __cplusplus\n}")
    t = t[:k] + "\n".join(hd) + "\n" + t[k:]
h.write_text(t)
