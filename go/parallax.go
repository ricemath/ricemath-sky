package sky

import "math"

// ObserverPosition holds rho*sin(phiPrime) and rho*cos(phiPrime), in Earth equatorial radii.
// GeocentricObserver computes phiPrime from geodetic latitude and height, and returns
// InvalidInputError for invalid latitude or height before constructing this value.
type ObserverPosition struct {
	// RhoSin is the distance from the equator plane, in Earth equatorial radii.
	RhoSin float64
	// RhoCos is the distance from the polar axis, in Earth equatorial radii.
	RhoCos float64
}

func checkObserverHeight(heightM float64) error {
	return inputCheck("height_m", heightM >= -10000 && heightM <= 100000, "must be finite and in [-10000, 100000] metres")
}

func checkParallaxDistance(distanceKm float64) error {
	return inputCheck("distance_km", distanceKm >= 10000 && !math.IsInf(distanceKm, 0), "must be finite and at least 10000 km")
}

func observerPosition(latitude, heightM float64) ObserverPosition {
	sinLat, cosLat := math.Sin(latitude), math.Cos(latitude)
	oneMinusF := 1 - EarthFlattening
	u := math.Atan2(oneMinusF*sinLat, cosLat)
	h := heightM / (EarthEquatorialRadiusKm * 1000)
	return ObserverPosition{
		RhoSin: float64(oneMinusF*math.Sin(u)) + float64(h*sinLat),
		RhoCos: math.Cos(u) + float64(h*cosLat),
	}
}

// GeocentricObserver returns rho*sin(phiPrime) = (1-f) sin(u) + h sin(latitude)
// and rho*cos(phiPrime) = cos(u) + h cos(latitude), in Earth equatorial radii.
// Here u = atan2((1-f) sin(latitude), cos(latitude)), h = heightM/(1000 a).
// InvalidInputError checks, in order: latitude (finite radians in [-pi/2, pi/2]),
// height_m (finite metres in [-10000, 100000]).
func GeocentricObserver(latitude float64, heightM float64) (ObserverPosition, error) {
	if err := firstError(checkLatitude("latitude", latitude), checkObserverHeight(heightM)); err != nil {
		return ObserverPosition{}, err
	}
	return observerPosition(latitude, heightM), nil
}

// TopocentricEquatorial subtracts the observer vector scaled by a/distanceKm
// from (cos(dec) cos(hour), cos(dec) sin(hour), sin(dec)); hour = localSiderealTime-rightAscension.
// It returns (localSiderealTime-atan2(y,x), atan2(z,hypot(x,y))) in radians,
// with right ascension wrapped to [0, 2 pi).
// InvalidInputError checks, in order: right_ascension (finite radians), declination
// (finite radians in [-pi/2, pi/2]), distance_km (finite, at least 10000 km),
// latitude (finite radians in [-pi/2, pi/2]), height_m (finite metres in
// [-10000, 100000]), local_sidereal_time (finite radians).
func TopocentricEquatorial(rightAscension float64, declination float64, distanceKm float64, latitude float64, heightM float64, localSiderealTime float64) (Equatorial, error) {
	if err := firstError(checkFinite("right_ascension", rightAscension), checkLatitude("declination", declination), checkParallaxDistance(distanceKm), checkLatitude("latitude", latitude), checkObserverHeight(heightM), checkFinite("local_sidereal_time", localSiderealTime)); err != nil {
		return Equatorial{}, err
	}
	observer := observerPosition(latitude, heightM)
	sinDec, cosDec := math.Sin(declination), math.Cos(declination)
	hour := localSiderealTime - rightAscension
	sinH, cosH := math.Sin(hour), math.Cos(hour)
	scale := EarthEquatorialRadiusKm / distanceKm
	x := float64(cosDec*cosH) - float64(observer.RhoCos*scale)
	y := cosDec * sinH
	z := sinDec - float64(observer.RhoSin*scale)
	return Equatorial{RightAscension: wrapTau(localSiderealTime - math.Atan2(y, x)), Declination: math.Atan2(z, math.Hypot(x, y))}, nil
}
