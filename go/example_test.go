package sky_test

import (
	"errors"
	"fmt"

	"github.com/ricemath/ricemath-sky-rust/go"
)

func ExampleMeanObliquity() {
	// docs:start
	angle, err := sky.MeanObliquity(2451545.0)
	if err != nil {
		panic(err)
	}
	fmt.Printf("mean obliquity %.10g rad\n", angle)
	// docs:end
	// Output:
	// pending
}

func ExamplePhaseAngle() {
	angle, err := sky.PhaseAngle(1e-08, 147100000.0, 356500.0)
	if err != nil {
		panic(err)
	}
	fmt.Printf("phase angle %.10g rad\n", angle)
	// Output:
	// pending
}

func ExampleRiseTransitSet() {
	body := func(float64) (sky.BodyState, error) {
		return sky.BodyState{RightAscension: 1.0, Declination: 0.3, StandardAltitude: -0.009890780871051864}, nil
	}
	events, err := sky.RiseTransitSet(2451544.5, 63.86, 0.0, 0.0, body)
	if err != nil {
		panic(err)
	}
	for _, event := range []struct {
		name string
		time *float64
	}{{"rise", events.Rise}, {"transit", events.Transit}, {"set", events.Set}} {
		if event.time == nil {
			fmt.Printf("%s none\n", event.name)
		} else {
			fmt.Printf("%s %.10g UT1\n", event.name, *event.time)
		}
	}
	// Output:
	// pending
}

func ExampleNewMoonPosition() {
	moon, err := sky.NewMoonPosition(2451545.0)
	if err != nil {
		panic(err)
	}
	fmt.Printf("Moon longitude %.10g rad, latitude %.10g rad, distance %.10g km\n", moon.Longitude, moon.Latitude, moon.Distance)
	// Output:
	// pending
}

func Example_errors() {
	// docs:start
	_, err := sky.JulianDay(10000, 1, 1.0)
	fmt.Printf("invalid input: %t\n", errors.Is(err, sky.ErrInvalidInput))
	var invalid *sky.InvalidInputError
	if errors.As(err, &invalid) {
		fmt.Printf("field %s: %s\n", invalid.Name, invalid.Reason)
	}
	// docs:end
	// Output:
	// pending
}
