// Prints the same lines as capi/examples/example.c. Usage: node example.mjs <module.wasm>
import { readFileSync } from 'node:fs';
import { load, TWILIGHT } from './sky.js';

const sky = await load(readFileSync(process.argv[2]));
const f9 = (x) => x.toFixed(9);
const g15 = (x) => String(Number(x.toPrecision(15)));
const event = (name, jd) => console.log(`${name} ${jd === null ? 'none' : f9(jd)}`);
const events = (prefix, e) => {
  event(`${prefix}_rise`, e.rise);
  event(`${prefix}_transit`, e.transit);
  event(`${prefix}_set`, e.set);
};

const latitude = 51.48 * (3.141592653589793 / 180.0);
const jd = sky.julianDay(2024, 6, 21);
console.log(`julian_day ${f9(jd)}`);
const delta = sky.deltaT(2024.5);
console.log(`delta_t ${f9(delta)}`);
const tt = sky.ttFromUt1(jd, delta);
console.log(`tt_from_ut1 ${f9(tt)}`);
const sun = sky.sunPosition(tt);
console.log(`sun_position ${g15(sun.rightAscension)} ${g15(sun.declination)} ${g15(sun.distance)}`);
events('sun', sky.sunRiseSet(jd, delta, latitude, 0.0));
events('twilight', sky.twilight(jd, delta, latitude, 0.0, TWILIGHT.ASTRONOMICAL));
const quarter = sky.nextMoonQuarter(tt);
console.log(`next_moon_quarter ${quarter.quarter} ${f9(quarter.jdTt)}`);
try {
  sky.julianDay(2024, 13, 1);
} catch (e) {
  console.log(`error ${e.code} ${e.kind} ${e.kindName} ${e.position} ${e.field}`);
}
