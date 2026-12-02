package cubiceos

import (
	"math"
	"strings"
	"testing"
)

func TestWilsonKLnKPressureBubblePressureDewPressureBubbleTemperatureDewTemperatureFlashF64(t *testing.T) {
	testWilson[float64](t)
}

func TestWilsonKLnKPressureBubblePressureDewPressureBubbleTemperatureDewTemperatureFlashF32(t *testing.T) {
	testWilson[float32](t)
}

func testWilson[T Float](t *testing.T) {
	for i, name := range []string{"wilson_k", "wilson_ln_k", "wilson_pressure"} {
		r := replay(t, name, func(a []T) (T, error) {
			c := Component[T]{a[0], a[1], a[2]}
			if i == 2 {
				return WilsonPressure(&c, a[3])
			}
			return []func(*Component[T], T, T) (T, error){WilsonK[T], WilsonLnK[T]}[i](&c, a[3], a[4])
		})
		t.Logf("%s: %+v", name, r)
		require(t, [3]int{r.Rows, r.ErrorRows, r.XRows} == [][3]int{{104, 23, 81}, {104, 23, 81}, {54, 18, 36}}[i], r)
	}
	for _, stem := range []string{"wilson_saturation", "wilson_flash"} {
		name := stem + choose(is32[T](), "_f32.tsv", ".tsv")
		counts := map[string]int{}
		for _, row := range table("data/" + name).Rows {
			c := caseOf(number(row[1]))
			comps := make([]Component[T], len(c["tc"]))
			for i := range comps {
				comps[i] = Component[T]{T(c["tc"][i]), T(c["pc"][i]), T(c["omega"][i])}
			}
			f := caseSlice[T](c, "x")
			counts[row[0]]++
			if stem == "wilson_flash" {
				checkWilsonFlash(t, row, comps, f)
				continue
			}
			got, err := wilsonSaturation(row[0], comps, f, T(number(row[2])))
			if row[3] != "-" {
				require(t, errorMatches(row[3], err), row, err)
				continue
			}
			require(t, err == nil, row, err)
			o, k, x := number(row[4]), number(row[6]), number(row[7])
			require(t, number(row[5]) == math.Abs(o) && math.Abs(x-o) <= 1e-9*math.Abs(o), row)
			wilsonClose(t, got, o, k)
			wilsonClose(t, got, x, 1e-9/float64(epsilon[T]())+k)
		}
		t.Logf("%s: %v", name, counts)
		if stem == "wilson_flash" {
			require(t, counts["wilson_flash"] == 16 && counts["wilson_vapor_fraction"] == 16, counts)
		} else {
			for i, fn := range wilsonNames {
				require(t, counts[fn] == []int{34, 34, 35, 35}[i], counts)
			}
		}
	}
	c := Component[T]{200, 3e6, .25}
	require(t, wilsonExponent(&c, c.Tc) == 0, "critical exponent")
	require(t, wilsonExponent(&c, 250) == T(fromF64[T](5.373)*(1+c.Omega))*(1-c.Tc/T(250)), "stated product")
	for _, pc := range []T{1, 2, 10, 100, 4e6} {
		for _, p := range []T{pc / 4, pc / 2} {
			_, err := WilsonBubbleTemperature([]Component[T]{{300, pc, -1}, {300, pc, .1}}, []T{1, 1}, p)
			require(t, errorMatches("NoValue", err), pc, p, err)
		}
	}
}

func wilsonClose[T Float](t *testing.T, got T, want, k float64) {
	t.Helper()
	require(t, math.Abs(float64(got)-want) <= k*float64(epsilon[T]())*math.Abs(want), got, want, k)
}

func checkWilsonFlash[T Float](t *testing.T, row []string, comps []Component[T], z []T) {
	t.Helper()
	n := len(comps)
	k, x, y := make([]T, n+1), make([]T, n+1), make([]T, n+1)
	k[n], x[n], y[n] = 7, 7, 7
	temp, p := T(number(row[2])), T(number(row[3]))
	var v T
	var err error
	if row[0] == "wilson_flash" {
		v, err = WilsonFlash(comps, z, temp, p, k, x, y)
	} else {
		v, err = WilsonVaporFraction(comps, z, temp, p, k)
	}
	below, above := false, false
	for _, s := range strings.Split(row[5], ",") {
		below, above = below || number(s) < 1, above || number(s) > 1
	}
	if !below || !above {
		require(t, errorMatches("InvalidInput:k", err), row, err)
		return
	}
	require(t, err == nil && k[n] == 7 && x[n] == 7 && y[n] == 7, row, err)
	wilsonClose(t, v, number(row[4]), 32*math.Max(1, 1/math.Abs(number(row[4]))))
	for col, out := range [][]T{k, x, y} {
		if col == 0 || row[0] == "wilson_flash" {
			for i, s := range strings.Split(row[5+col], ",") {
				want := number(s)
				wilsonClose(t, out[i], want, 64*math.Max(1, 1/math.Abs(want)))
			}
		}
	}
	if row[0] == "wilson_flash" {
		var sx, sy T
		for i := range z {
			sx, sy = sx+x[i], sy+y[i]
			require(t, abs(y[i]-T(k[i]*x[i])) <= 8*epsilon[T](), "y=Kx")
		}
		wilsonClose(t, sx, 1, 64)
		wilsonClose(t, sy, 1, 64)
		require(t, abs(must(WilsonVaporFraction(comps, z, temp, p, k))-v) <= epsilon[T](), "fraction")
	}
}

var wilsonNames = []string{"wilson_bubble_pressure", "wilson_dew_pressure", "wilson_bubble_temperature", "wilson_dew_temperature"}

func wilsonSaturation[T Float](name string, c []Component[T], f []T, arg T) (T, error) {
	switch name {
	case wilsonNames[0]:
		return WilsonBubblePressure(c, f, arg)
	case wilsonNames[1]:
		return WilsonDewPressure(c, f, arg)
	case wilsonNames[2]:
		return WilsonBubbleTemperature(c, f, arg)
	default:
		return WilsonDewTemperature(c, f, arg)
	}
}

// Given invalid inputs, when Wilson estimates run, then the first error kind and field match Rust.
func TestWilsonKLnKPressureValidation(t *testing.T) {
	c := Component[float64]{300, 4e6, .1}
	for mode := range 3 {
		for i, field := range []string{"tc", "pc", "omega", "t", "p"} {
			bad, temp, p := c, 300.0, 1e5
			switch i {
			case 0:
				bad.Tc = 0
			case 1:
				bad.Pc = 0
			case 2:
				bad.Omega = 4
			case 3:
				temp = 0
			case 4:
				p = 0
			}
			_, err := wilsonEstimate(&bad, temp, p, mode)
			require(t, errorMatches("InvalidInput:"+field, err), err)
		}
	}
	_, err := WilsonK(&c, c.Tc, 1e-306)
	require(t, errorMatches("NoValue", err), err)
	c.Pc = 1e308
	_, err = WilsonPressure(&c, 2*c.Tc)
	require(t, errorMatches("NoValue", err), err)
}

func TestWilsonBubblePressureDewPressureBubbleTemperatureDewTemperatureInvalidInputs(t *testing.T) {
	c := []Component[float64]{{300, 4e6, .1}}
	for _, name := range wilsonNames {
		field := choose(strings.Contains(name, "dew"), "y", "x")
		for _, f := range [][]float64{nil, {0}, {-1}, {math.NaN()}, {math.Inf(1)}, {1, 1}} {
			_, err := wilsonSaturation(name, c, f, 300)
			require(t, errorMatches("InvalidInput:"+field, err), name, f, err)
		}
		_, err := wilsonSaturation[float64](name, nil, nil, 300)
		require(t, errorMatches("InvalidInput:"+field, err), err)
		_, err = wilsonSaturation(name, c, []float64{1}, 0)
		require(t, errorMatches("InvalidInput:"+choose(strings.Contains(name, "temperature"), "p", "t"), err), err)
		for _, p := range []float64{1e3, 4e6, 1e10} {
			got, err := wilsonSaturation(name, []Component[float64]{{300, 4e6, -1}}, []float64{1}, p)
			require(t, choose(strings.Contains(name, "temperature"), errorMatches("NoValue", err), err == nil && got == 4e6), got, err)
		}
	}
}

func TestWilsonFlashValidationErrors(t *testing.T) {
	c := []Component[float64]{{190.564, 4.5992e6, .01142}}
	_, err := WilsonVaporFraction[float64](nil, nil, 300, 1e5, nil)
	require(t, errorMatches("InvalidInput:comps", err), err)
	_, err = WilsonVaporFraction(c, nil, 300, 1e5, nil)
	require(t, errorMatches("InvalidInput:z", err), err)
}
