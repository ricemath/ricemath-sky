package sky

import "math"

var refractionIn = []Input{
	{"altitude", -2 * (math.Pi / 180), math.Pi / 2},
	{"pressure_hpa", 0, math.Inf(1)},
	{"temperature_c", -273, math.Inf(1)},
}

// refractionSpec writes the derivatives from the formula. The one seam is the clamp max(raw, 0):
// a CORNER (step 0). Within 2 standard deviations of raw the gradient of the unclamped side is
// used, with the near_limit warning.
func refractionSpec(plain func(a, p, t float64) (float64, error), a, c1, c2 float64) callSpec {
	return callSpec{
		inputs: refractionIn,
		plain: func(x []float64) ([]float64, error) {
			v, err := plain(x[0], x[1], x[2])
			return []float64{v}, err
		},
		grads: func(x, u []float64, w *Warning) ([][]float64, *Warning, *UnavailableError) {
			h := x[0] * (180 / math.Pi)
			bend := (h + c1/(h+c2)) * (math.Pi / 180)
			raw := a / math.Tan(bend)
			sinB := math.Sin(bend)
			draw := -a / (sinB * sinB) * (1 - c1/((h+c2)*(h+c2)))
			k := (math.Pi / 180) / 60
			p, t := x[1]/1010, 283/(273+x[2])
			corner := u[0] > 0 && math.Abs(raw) <= 2*(math.Abs(draw)*u[0])
			grad := []float64{0, 0, 0}
			if raw > 0 || corner {
				if corner && w == nil {
					w = &Warning{NearLimit, "altitude"}
				}
				grad = []float64{k * p * t * draw, k * raw * t / 1010, -k * raw * p * t / (273 + x[2])}
			}
			return [][]float64{grad}, w, nil
		},
	}
}

var (
	refractionApparentSpec = refractionSpec(RefractionFromApparent, 1, 7.31, 4.4)
	refractionTrueSpec     = refractionSpec(RefractionFromTrue, 1.02, 10.3, 5.11)
)

// RefractionFromApparentU is RefractionFromApparent with a Measured for altitude (radians),
// pressureHpa and temperatureC. Standard deviation of a temperature is a difference in degrees C.
//
// Units are radians, julian days or years as in the plain call; the range of each input is the
// same, and an invalid input is an error.
// Example: call it as the plain call and read the result.
func RefractionFromApparentU(altitude, pressureHpa, temperatureC Measured) (Uncertain, error) {
	return oneU(refractionApparentSpec, []Measured{altitude, pressureHpa, temperatureC})
}

// RefractionFromApparentPropagate is the slice form with a correlation matrix and the gradient.
//
// Units are radians, julian days or years as in the plain call; the range of each input is the
// same, and an invalid input is an error.
// Example: call it as the plain call and read the result.
func RefractionFromApparentPropagate(x, u []float64, corr [][]float64) (Propagated, error) {
	return oneP(refractionApparentSpec, x, u, corr)
}

// RefractionFromTrueU is RefractionFromTrue with a Measured for altitude (radians),
// pressureHpa and temperatureC.
//
// Units are radians, julian days or years as in the plain call; the range of each input is the
// same, and an invalid input is an error.
// Example: call it as the plain call and read the result.
func RefractionFromTrueU(altitude, pressureHpa, temperatureC Measured) (Uncertain, error) {
	return oneU(refractionTrueSpec, []Measured{altitude, pressureHpa, temperatureC})
}

// RefractionFromTruePropagate is the slice form with a correlation matrix and the gradient.
//
// Units are radians, julian days or years as in the plain call; the range of each input is the
// same, and an invalid input is an error.
// Example: call it as the plain call and read the result.
func RefractionFromTruePropagate(x, u []float64, corr [][]float64) (Propagated, error) {
	return oneP(refractionTrueSpec, x, u, corr)
}

// ObserverPositionU holds the two outputs of GeocentricObserverU.
type ObserverPositionU struct{ RhoSin, RhoCos Field }

// EquatorialU holds the two outputs of TopocentricEquatorialU.
type EquatorialU struct{ RightAscension, Declination Field }

func observerDual(lat, h dual) (rhoSin, rhoCos dual) {
	oneMinusF := 1 - EarthFlattening
	sinLat, cosLat := lat.sin(), lat.cos()
	u := sinLat.scale(oneMinusF).atan2(cosLat)
	hh := h.scale(1 / (EarthEquatorialRadiusKm * 1000))
	return u.sin().scale(oneMinusF).add(hh.mul(sinLat)), u.cos().add(hh.mul(cosLat))
}

func dualInputs(x []float64) []dual {
	d := make([]dual, len(x))
	for i, v := range x {
		d[i] = dualVar(v, i, len(x))
	}
	return d
}

var observerIn = []Input{{"latitude", -math.Pi / 2, math.Pi / 2}, {"height_m", -10000, 100000}}

var observerSpec = callSpec{
	inputs: observerIn,
	plain: func(x []float64) ([]float64, error) {
		o, err := GeocentricObserver(x[0], x[1])
		return []float64{o.RhoSin, o.RhoCos}, err
	},
	grads: func(x, _ []float64, w *Warning) ([][]float64, *Warning, *UnavailableError) {
		d := dualInputs(x)
		s, c := observerDual(d[0], d[1])
		return [][]float64{s.g, c.g}, w, nil
	},
}

// GeocentricObserverU is GeocentricObserver with a Measured for latitude (radians) and heightM
// (meters). The error is not nil only when both outputs are unavailable.
//
// Units are radians, julian days or years as in the plain call; the range of each input is the
// same, and an invalid input is an error.
// Example: call it as the plain call and read the result.
func GeocentricObserverU(latitude, heightM Measured) (ObserverPositionU, error) {
	a, b, err := two(observerSpec, []Measured{latitude, heightM}, nil, false)
	return ObserverPositionU{a, b}, err
}

// GeocentricObserverPropagate is the slice form with a correlation matrix and the gradients.
//
// Units are radians, julian days or years as in the plain call; the range of each input is the
// same, and an invalid input is an error.
// Example: call it as the plain call and read the result.
func GeocentricObserverPropagate(x, u []float64, corr [][]float64) (ObserverPositionU, error) {
	a, b, err := twoP(observerSpec, x, u, corr)
	return ObserverPositionU{a, b}, err
}

var topoSpec = callSpec{
	inputs: []Input{
		{"right_ascension", math.Inf(-1), math.Inf(1)},
		{"declination", -math.Pi / 2, math.Pi / 2},
		{"distance_km", 10000, math.Inf(1)},
		{"latitude", -math.Pi / 2, math.Pi / 2},
		{"height_m", -10000, 100000},
		{"local_sidereal_time", math.Inf(-1), math.Inf(1)},
	},
	plain: func(x []float64) ([]float64, error) {
		q, err := TopocentricEquatorial(x[0], x[1], x[2], x[3], x[4], x[5])
		return []float64{q.RightAscension, q.Declination}, err
	},
	grads: func(x, _ []float64, w *Warning) ([][]float64, *Warning, *UnavailableError) {
		d := dualInputs(x)
		a, b := topoDual(d[0], d[1], d[2], d[3], d[4], d[5])
		return [][]float64{a.g, b.g}, w, nil
	},
}

// topoDual is the topocentric right ascension and declination with derivatives.
func topoDual(ra, dec, dist, lat, h, lst dual) (ra2, dec2 dual) {
	rhoSin, rhoCos := observerDual(lat, h)
	a := EarthEquatorialRadiusKm
	scale := dist.chain(-a/(dist.v*dist.v), a/dist.v)
	sinDec, cosDec := dec.sin(), dec.cos()
	hour := lst.sub(ra)
	px := cosDec.mul(hour.cos()).add(rhoCos.mul(scale).neg())
	py := cosDec.mul(hour.sin())
	pz := sinDec.add(rhoSin.mul(scale).neg())
	return lst.add(py.atan2(px).neg()), pz.atan2(px.hypot(py))
}

// TopocentricEquatorialU is TopocentricEquatorial with one Measured per input in plain-call
// order. The error is not nil only when both outputs are unavailable.
//
// Units are radians, julian days or years as in the plain call; the range of each input is the
// same, and an invalid input is an error.
// Example: call it as the plain call and read the result.
func TopocentricEquatorialU(rightAscension, declination, distanceKm, latitude, heightM, localSiderealTime Measured) (EquatorialU, error) {
	a, b, err := two(topoSpec, []Measured{rightAscension, declination, distanceKm, latitude, heightM, localSiderealTime}, nil, false)
	return EquatorialU{a, b}, err
}

// TopocentricEquatorialPropagate is the slice form with a correlation matrix and the gradients.
//
// Units are radians, julian days or years as in the plain call; the range of each input is the
// same, and an invalid input is an error.
// Example: call it as the plain call and read the result.
func TopocentricEquatorialPropagate(x, u []float64, corr [][]float64) (EquatorialU, error) {
	a, b, err := twoP(topoSpec, x, u, corr)
	return EquatorialU{a, b}, err
}
