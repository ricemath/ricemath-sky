#!/usr/bin/env python3
# vulture whitelist: public stub parameters (owner 2026-12-02)
# Copyright (c) 2026 Kevin J. Rice
"""Name stub-only parameters for static unused-name analysis."""

from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from types import SimpleNamespace

    _stub = SimpleNamespace()
    _ = (_stub.year, _stub.month, _stub.day, _stub.longitude, _stub.latitude, _stub.obliquity)
    _ = (_stub.right_ascension, _stub.declination, _stub.azimuth, _stub.altitude, _stub.jd_ut1)
    _ = (_stub.jd_tt, _stub.jd, _stub.delta_t, _stub.hour_angle, _stub.ra1, _stub.dec1)
    _ = (_stub.ra2, _stub.dec2)
    # setuptools calls has_ext_modules; standard_altitude is a public BodyState field.
    _ = (_stub.has_ext_modules, _stub.standard_altitude)
    # Public LocalContact and LocalSolarEclipse fields that callers read.
    _ = (_stub.sun_altitude, _stub.first_contact, _stub.second_contact)
    _ = (_stub.third_contact, _stub.fourth_contact)
