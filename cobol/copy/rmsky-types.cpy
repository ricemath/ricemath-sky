      *> Structs of ricemath_sky.h, with the C padding as filler.
       01  rm-sky-error-detail.
           05  error-detail-code usage binary-long signed.
           05  error-detail-set usage binary-long unsigned.
           05  error-detail-expected usage binary-double unsigned.
           05  error-detail-found usage binary-double unsigned.
           05  error-detail-index usage binary-double unsigned.
           05  error-detail-expected-value usage comp-2.
           05  error-detail-found-value usage comp-2.
           05  error-detail-field pic x(32).
           05  error-detail-reason pic x(128).
       01  rm-sky-equatorial.
           05  equatorial-right-ascension usage comp-2.
           05  equatorial-declination usage comp-2.
       01  rm-sky-horizontal.
           05  horizontal-azimuth usage comp-2.
           05  horizontal-altitude usage comp-2.
       01  rm-sky-nutation-values.
           05  nutation-longitude usage comp-2.
           05  nutation-obliquity usage comp-2.
       01  rm-sky-calendar-date-values.
           05  calendar-date-year usage binary-long signed.
           05  calendar-date-month usage binary-long unsigned.
           05  calendar-date-day usage comp-2.
       01  rm-sky-sun-position-values.
           05  sun-position-true-longitude usage comp-2.
           05  sun-position-apparent-longitude usage comp-2.
           05  sun-position-distance usage comp-2.
           05  sun-position-right-ascension usage comp-2.
           05  sun-position-declination usage comp-2.
       01  rm-sky-moon-position-values.
           05  moon-position-longitude usage comp-2.
           05  moon-position-latitude usage comp-2.
           05  moon-position-distance usage comp-2.
           05  moon-position-parallax usage comp-2.
           05  moon-position-apparent-longitude usage comp-2.
           05  moon-position-right-ascension usage comp-2.
           05  moon-position-declination usage comp-2.
       01  rm-sky-observer-position.
           05  observer-position-rho-sin usage comp-2.
           05  observer-position-rho-cos usage comp-2.
       01  rm-sky-moon-illumination-values.
           05  moon-illumination-elongation usage comp-2.
           05  moon-illumination-phase-angle usage comp-2.
           05  moon-illumination-illuminated-fraction usage comp-2.
       01  rm-sky-moon-quarter.
           05  moon-quarter-quarter usage binary-long signed.
           05  filler pic x(4).
           05  moon-quarter-jd-tt usage comp-2.
       01  rm-sky-body-state.
           05  body-state-right-ascension usage comp-2.
           05  body-state-declination usage comp-2.
           05  body-state-standard-altitude usage comp-2.
       01  rm-sky-day-events.
           05  day-events-rise usage comp-2.
           05  day-events-transit usage comp-2.
           05  day-events-set usage comp-2.
           05  day-events-has-rise usage binary-long signed.
           05  day-events-has-transit usage binary-long signed.
           05  day-events-has-set usage binary-long signed.
           05  filler pic x(4).
       01  rm-sky-ecliptic.
           05  ecliptic-longitude usage comp-2.
           05  ecliptic-latitude usage comp-2.
       01  rm-sky-hour-angle-declination.
           05  hour-angle-declination-hour-angle usage comp-2.
           05  hour-angle-declination-declination usage comp-2.
       01  rm-sky-galactic.
           05  galactic-longitude usage comp-2.
           05  galactic-latitude usage comp-2.
       01  rm-sky-sky-position.
           05  sky-position-right-ascension usage comp-2.
           05  sky-position-declination usage comp-2.
           05  sky-position-distance usage comp-2.
       01  rm-sky-apsis-event.
           05  apsis-event-jd-tt usage comp-2.
           05  apsis-event-distance usage comp-2.
       01  rm-sky-transit.
           05  transit-has-transit usage binary-long signed.
           05  transit-has-interior usage binary-long signed.
           05  transit-exterior-ingress usage comp-2.
           05  transit-interior-ingress usage comp-2.
           05  transit-greatest usage comp-2.
           05  transit-interior-egress usage comp-2.
           05  transit-exterior-egress usage comp-2.
           05  transit-min-separation usage comp-2.
       01  rm-sky-moon-apsis.
           05  moon-apsis-perigee usage binary-long signed.
           05  filler pic x(4).
           05  moon-apsis-jd-tt usage comp-2.
           05  moon-apsis-distance usage comp-2.
       01  rm-sky-moon-node.
           05  moon-node-ascending usage binary-long signed.
           05  filler pic x(4).
           05  moon-node-jd-tt usage comp-2.
       01  rm-sky-lunar-eclipse.
           05  lunar-eclipse-kind usage binary-long signed.
           05  filler pic x(4).
           05  lunar-eclipse-jd-tt usage comp-2.
           05  lunar-eclipse-separation usage comp-2.
           05  lunar-eclipse-umbral-magnitude usage comp-2.
           05  lunar-eclipse-penumbral-magnitude usage comp-2.
       01  rm-sky-solar-eclipse.
           05  solar-eclipse-kind usage binary-long signed.
           05  filler pic x(4).
           05  solar-eclipse-jd-tt usage comp-2.
           05  solar-eclipse-axis-distance usage comp-2.
       01  rm-sky-constellation-boundary.
           05  boundary-ra-low usage comp-2.
           05  boundary-ra-high usage comp-2.
           05  boundary-dec-low usage comp-2.
           05  boundary-abbreviation pic x(3).
           05  filler pic x(5).
       01  rm-sky-constellation.
           05  constellation-has-match usage binary-long signed.
           05  constellation-abbreviation pic x(3).
           05  filler pic x(1).
       01  rm-sky-local-eclipse.
           05  local-eclipse-has-eclipse usage binary-long signed.
           05  local-eclipse-has-second usage binary-long signed.
           05  local-eclipse-has-third usage binary-long signed.
           05  local-eclipse-kind usage binary-long signed.
           05  local-eclipse-maximum-jd-tt usage comp-2.
           05  local-eclipse-maximum-altitude usage comp-2.
           05  local-eclipse-magnitude usage comp-2.
           05  local-eclipse-moon-sun-ratio usage comp-2.
           05  local-eclipse-first-jd-tt usage comp-2.
           05  local-eclipse-first-altitude usage comp-2.
           05  local-eclipse-second-jd-tt usage comp-2.
           05  local-eclipse-second-altitude usage comp-2.
           05  local-eclipse-third-jd-tt usage comp-2.
           05  local-eclipse-third-altitude usage comp-2.
           05  local-eclipse-fourth-jd-tt usage comp-2.
           05  local-eclipse-fourth-altitude usage comp-2.

01 rm-sky-sun-times-values.
   05 sun-times-sunrise usage comp-2.
   05 sun-times-noon usage comp-2.
   05 sun-times-sunset usage comp-2.
   05 sun-times-civil-dawn usage comp-2.
   05 sun-times-civil-dusk usage comp-2.
   05 sun-times-nautical-dawn usage comp-2.
   05 sun-times-nautical-dusk usage comp-2.
   05 sun-times-astronomical-dawn usage comp-2.
   05 sun-times-astronomical-dusk usage comp-2.
   05 sun-times-has-sunrise usage binary-long signed.
   05 sun-times-has-noon usage binary-long signed.
   05 sun-times-has-sunset usage binary-long signed.
   05 sun-times-has-civil-dawn usage binary-long signed.
   05 sun-times-has-civil-dusk usage binary-long signed.
   05 sun-times-has-nautical-dawn usage binary-long signed.
   05 sun-times-has-nautical-dusk usage binary-long signed.
   05 sun-times-has-astronomical-dawn usage binary-long signed.
   05 sun-times-has-astronomical-dusk usage binary-long signed.
   05 filler pic x(4).
   05 sun-times-day-length usage comp-2.
   05 sun-times-kind usage binary-long signed.
   05 filler pic x(4).
   05 sun-times-delta-t usage comp-2.
