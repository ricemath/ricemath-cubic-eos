package cubiceos

import (
	"math"
	"strings"
	"testing"
)

// Given the generated extended references, both precisions preserve their original bounds.
func TestSverifExtendedF64(t *testing.T) { sverifExtended[float64](t) }
func TestSverifExtendedF32(t *testing.T) { sverifExtended[float32](t) }

func sverifNear[T Float](t *testing.T, got T, want, scale, k float64) {
	t.Helper()
	require(t, math.Abs(float64(got)-want) <= k*float64(epsilon[T]())*scale, got, want, scale, k)
}

func sverifExtended[T Float](t *testing.T) {
	suffix := choose(is32[T](), "_f32.tsv", ".tsv")
	counts := map[string]int{}
	sverifPure[T](t, suffix, counts)
	sverifMixture[T](t, suffix, counts)
	sverifStability[T](t, suffix, counts)
	for _, name := range []string{"saturation_pressure", "saturation_temperature", "saturation_z", "bubble_pressure", "dew_pressure", "tangent_plane_distance", "stability_test"} {
		require(t, counts[name] > 0, name, counts)
	}
}

func sverifStability[T Float](t *testing.T, suffix string, counts map[string]int) {
	for _, r := range dataTable(t, "stability"+suffix).Rows {
		c := caseOf(number(r[2]))
		mix := must(caseMixture[T](family(number(r[1])), c))
		z := caseSlice[T](c, "x")
		n := len(z)
		w := make([]T, n)
		for i := range z {
			w[i] = z[n-1-i]
		}
		work, out := make([]T, 6*n), make([]T, n)
		temp, p := T(number(r[3])), T(number(r[4]))
		switch r[5] {
		case "InvalidInput:z":
			for i := range z {
				z[i] = 0
			}
		case "InvalidInput:w":
			for i := range w {
				w[i] = 0
			}
		case "InvalidInput:t":
			temp = 0
		case "InvalidInput:p":
			p = 0
		case "InvalidInput:work":
			work = nil
		case "InvalidInput:out":
			out = nil
		}
		var got T
		var err error
		if r[0] == "stability_test" {
			got, err = StabilityTest(mix, z, temp, p, work, out)
		} else {
			got, err = TangentPlaneDistance(mix, z, w, temp, p, work)
		}
		if r[5] != "-" {
			require(t, errorMatches(r[5], err), r, err)
			continue
		}
		require(t, err == nil, r, err)
		sverifNear(t, got, number(r[6]), number(r[7]), number(r[8]))
		counts[r[0]]++
	}
}

// Given malformed slice shapes, calls return errors instead of indexing a short slice.
func TestSverifMalformedShapes(t *testing.T) {
	mix := must(caseMixture[float64](FamilyPr, caseOf(2)))
	for _, length := range []int{0, 1, 3} {
		_, err := TangentPlaneDistance(mix, make([]float64, length), []float64{1, 1}, 300, 1e6, make([]float64, 12))
		require(t, errorMatches("InvalidInput:z", err), length, err)
	}
	for _, code := range []Family{Family(-1), Family(99)} {
		_, err := NewMixture(code, mix.Components(), nil)
		require(t, err != nil, code)
	}
	for _, size := range []int{1, 3, 5} {
		_, err := NewMixture(FamilyPr, mix.Components(), make([]float64, size))
		require(t, errorMatches("InvalidInput:kij", err), size, err)
	}
}

func sverifPure[T Float](t *testing.T, suffix string, counts map[string]int) {
	for _, r := range dataTable(t, "pure_saturation"+suffix).Rows {
		c := Component[T]{T(number(r[2])), T(number(r[3])), T(number(r[4]))}
		f, arg := family(number(r[1])), T(number(r[5]))
		var got T
		var err error
		switch r[0] {
		case "saturation_pressure":
			got, err = SaturationPressure(f, &c, arg)
		case "saturation_temperature":
			got, err = SaturationTemperature(f, &c, arg)
		case "saturation_z":
			var z [2]T
			z, err = SaturationZ(f, &c, arg)
			got = z[index(number(r[6]))]
		default:
			t.Fatal(r)
		}
		if r[7] != "-" {
			require(t, errorMatches(r[7], err), r, err)
			continue
		}
		require(t, err == nil, r, err)
		sverifNear(t, got, number(r[8]), number(r[9]), number(r[10]))
		counts[r[0]]++
	}
}

func sverifMixture[T Float](t *testing.T, suffix string, counts map[string]int) {
	for _, r := range dataTable(t, "mix_saturation"+suffix).Rows {
		c := caseOf(3)
		bounds := [][2]int{{0, 2}, {1, 3}, {2, 4}, {1, 4}}
		b := bounds[index(number(r[2]))]
		all := make([]Component[T], len(c["tc"]))
		for i := range all {
			all[i] = Component[T]{T(c["tc"][i]), T(c["pc"][i]), T(c["omega"][i])}
		}
		comps := all[b[0]:b[1]]
		mix := must(NewMixture(family(number(r[1])), comps, nil))
		n := len(comps)
		feed, work, out := make([]T, n), make([]T, SaturationWork*n), make([]T, n)
		for i := range feed {
			feed[i] = 1
		}
		temp := T(number(r[3]))
		switch r[4] {
		case "InvalidInput:x":
			feed[0] = -1
		case "InvalidInput:t":
			temp = 0
		case "InvalidInput:work":
			work = work[:len(work)-1]
		case "InvalidInput:y":
			out = out[:n-1]
		case "NoValue":
			temp = 1000
		}
		solve := BubblePressure[T]
		if r[0] == "dew_pressure" {
			solve = DewPressure[T]
		}
		p, err := solve(mix, feed, temp, work, out)
		if r[4] != "-" {
			require(t, errorMatches(r[4], err), r, err)
			continue
		}
		require(t, err == nil, r, err)
		for i, v := range strings.Split(r[5], ",") {
			got := p
			if i > 0 {
				got = out[i-1]
			}
			sverifNear(t, got, number(v), math.Abs(number(v)), number(r[6]))
		}
		counts[r[0]]++
	}
}
