package cubiceos

import (
	"math"
	"testing"
)

func TestRachfordRiceInvalidInputsAndPrecedence(t *testing.T) {
	for _, z := range [][]float64{nil, {0, 0}, {-.1, 1}, {math.NaN(), 1}, {math.Inf(1), 1}, {math.MaxFloat64, math.MaxFloat64}} {
		_, err := RachfordRice(z, []float64{0})
		require(t, errorMatches("InvalidInput:z", err), z, err)
		require(t, errorMatches("InvalidInput:z", PhaseCompositions(z, []float64{0}, math.NaN(), nil, nil)), z)
	}
	z := []float64{.5, .5}
	for _, k := range [][]float64{{2}, {2, 0}, {2, -1}, {math.NaN(), .5}, {2, math.Inf(1)}, {2, 3}, {1, 1}, {.2, .5}} {
		_, err := RachfordRice(z, k)
		require(t, errorMatches("InvalidInput:k", err), k, err)
	}
	_, err := RachfordRice([]float64{1, 0}, []float64{2, .5})
	require(t, errorMatches("InvalidInput:k", err), err)
	for _, a := range []struct {
		v      float64
		nx, ny int
		name   string
	}{
		{math.NaN(), 0, 0, "v"}, {2, 1, 0, "x"}, {2, 2, 1, "y"}, {2, 2, 2, "v"}, {-1, 2, 2, "v"},
	} {
		err := PhaseCompositions(z, []float64{2, .5}, a.v, make([]float64, a.nx), make([]float64, a.ny))
		require(t, errorMatches("InvalidInput:"+a.name, err), a, err)
	}
}

func TestPhaseCompositionsZeroFeedScalingAndOutputTails(t *testing.T) {
	k := []float64{2, .5, 3}
	v := must(RachfordRice([]float64{.5, .5, 0}, k))
	scaled := must(RachfordRice([]float64{2, 2, 0}, k))
	require(t, math.Float64bits(v) == math.Float64bits(scaled), v, scaled)
	x, y := []float64{7, 7, 7, 7}, []float64{7, 7, 7, 7}
	require(t, PhaseCompositions([]float64{.5, .5, 0}, k, -.5, x, y) == nil, "zero feed pole")
	require(t, math.Float64bits(x[2]) == 0 && math.Float64bits(y[2]) == 0 && x[3] == 7 && y[3] == 7, x, y)
	require(t, must(RachfordRice([]float64{.5, .5}, []float64{1 / 1.2, 10})) > 1, "v>1")
}
