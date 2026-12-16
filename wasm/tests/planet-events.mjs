// Given each built planet function, when called through the wasm wrapper, then it agrees with the
// closed forms that tests/planet_events.rs uses for the Rust functions.
// Usage: node wasm/tests/planet-events.mjs <module.wasm>
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { APSIS, SkyError, load } from '../js/sky.js';

const sky = await load(readFileSync(process.argv[2]));
const J2000 = 2451545;
const close = (got, want, tolerance) => assert.ok(Math.abs(got - want) <= tolerance, `${got} != ${want}`);

const orbit = { epochJdTt: J2000, meanAnomaly: 0, meanMotion: 2 * Math.PI / 100, semiMajorAxis: 2, eccentricity: 0.5 };
const far = sky.nextApsisKepler(J2000, APSIS.APHELION, orbit);
close(far.jdTt, J2000 + 50, 1e-8);
assert.equal(far.distance, 3);

const near = sky.nextApsisSearch(J2000, APSIS.PERIHELION, 5, t => 1 + 0.001 * (t - J2000 - 30) ** 2);
close(near.jdTt, J2000 + 30, 1e-4);
close(near.distance, 1, 1e-9);

const query = { jdTtStart: J2000, jdTtEnd: J2000 + 1, sunRadiusKm: 700000, planetRadiusKm: 6000 };
const place = (rightAscension, distance) => ({ rightAscension, declination: 0, distance });
const sun = () => place(1, 1);
const transit = sky.planetTransitSearch(query, sun, t => place(1 + 0.02 * (t - J2000 - 0.5), 0.3));
close(transit.greatest, J2000 + 0.5, 1e-4);
assert.ok(transit.exteriorIngress < transit.interior[0] && transit.interior[1] < transit.exteriorEgress);
assert.equal(sky.planetTransitSearch(query, sun, () => place(2, 0.3)), null);

const cause = new Error('no ephemeris');
assert.throws(() => sky.nextApsisSearch(J2000, APSIS.PERIHELION, 5, () => { throw cause; }),
  error => error instanceof SkyError && error.field === 'distance_au' && error.cause === cause);
assert.throws(() => sky.nextApsisKepler(J2000, 2, orbit), error => error instanceof SkyError && error.field === 'apsis');
console.log('planet-events.mjs: ok');
