package cubiceos

import (
	"math"
	"strings"
	"testing"
)

func TestWilsonKLnKPressureReplayF64(t *testing.T) { replayWilson[float64](t) }
func TestWilsonKLnKPressureReplayF32(t *testing.T) { replayWilson[float32](t) }
func replayWilson[T Float](t *testing.T) {
	t.Helper()
	for i, name := range []string{"wilson_k", "wilson_ln_k", "wilson_pressure"} {
		r := replay(t, name, func(a []T) (T, error) {
			c := Component[T]{a[0], a[1], a[2]}
			switch i {
			case 0:
				return WilsonK(&c, a[3], a[4])
			case 1:
				return WilsonLnK(&c, a[3], a[4])
			default:
				return WilsonPressure(&c, a[3])
			}
		})
		t.Logf("%s: %+v", name, r)
		require(t, [3]int{r.Rows, r.ErrorRows, r.XRows} == [][3]int{{104, 23, 81}, {104, 23, 81}, {54, 18, 36}}[i], r)
	}
}

func wilsonCase[T Float](code float64) ([]Component[T], []T) {
	c := caseOf(code)
	comps := make([]Component[T], len(c["tc"]))
	for i := range comps {
		comps[i] = Component[T]{T(c["tc"][i]), T(c["pc"][i]), T(c["omega"][i])}
	}
	return comps, caseSlice[T](c, "x")
}

func wilsonClose[T Float](t *testing.T, got T, want, k float64) {
	t.Helper()
	require(t, math.Abs(float64(got)-want) <= k*float64(epsilon[T]())*math.Abs(want), got, want, k)
}
func TestWilsonFlashReplayF64(t *testing.T) { replayWilsonFlash[float64](t) }
func TestWilsonFlashReplayF32(t *testing.T) { replayWilsonFlash[float32](t) }
func replayWilsonFlash[T Float](t *testing.T) {
	t.Helper()
	name := choose(is32[T](), "wilson_flash_f32.tsv", "wilson_flash.tsv")
	count, rejected := 0, 0
	for _, row := range table("data/" + name).Rows {
		comps, z := wilsonCase[T](number(row[1]))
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
		count++
		expected := strings.Split(row[5], ",")
		below, above := false, false
		for _, s := range expected {
			below = below || number(s) < 1
			above = above || number(s) > 1
		}
		if !below || !above {
			require(t, errorMatches("InvalidInput:k", err), row, err)
			rejected++
			continue
		}
		require(t, err == nil, row, err)
		wilsonClose(t, v, number(row[4]), 32*math.Max(1, 1/math.Abs(number(row[4]))))
		checkWilsonFlashOutputs(t, row, k, x, y)
		require(t, k[n] == 7 && x[n] == 7 && y[n] == 7, "output tails")
		if row[0] == "wilson_flash" {
			var sx, sy T
			for i := range z {
				sx += x[i]
				sy += y[i]
				require(t, abs(y[i]-T(k[i]*x[i])) <= 8*epsilon[T](), "y=Kx")
			}
			wilsonClose(t, sx, 1, 64)
			wilsonClose(t, sy, 1, 64)
			other := must(WilsonVaporFraction(comps, z, temp, p, make([]T, n)))
			require(t, abs(other-v) <= epsilon[T](), other, v)
		}
	}
	t.Logf("%s: rows=%d rejected=%d", name, count, rejected)
	require(t, count == 32, count)
}

func checkWilsonFlashOutputs[T Float](t *testing.T, row []string, k, x, y []T) {
	t.Helper()
	for col, out := range [][]T{k, x, y} {
		if col > 0 && row[0] != "wilson_flash" {
			continue
		}
		for i, s := range strings.Split(row[5+col], ",") {
			want := number(s)
			wilsonClose(t, out[i], want, 64*math.Max(1, 1/math.Abs(want)))
		}
	}
}

func wilsonSaturation[T Float](name string, c []Component[T], f []T, arg T) (T, error) {
	switch name {
	case "wilson_bubble_pressure":
		return WilsonBubblePressure(c, f, arg)
	case "wilson_dew_pressure":
		return WilsonDewPressure(c, f, arg)
	case "wilson_bubble_temperature":
		return WilsonBubbleTemperature(c, f, arg)
	default:
		return WilsonDewTemperature(c, f, arg)
	}
}

var wilsonNames = []string{"wilson_bubble_pressure", "wilson_dew_pressure", "wilson_bubble_temperature", "wilson_dew_temperature"}

func TestWilsonBubblePressureDewPressureBubbleTemperatureDewTemperatureReplayF64(t *testing.T) {
	replayWilsonSaturation[float64](t)
}

func TestWilsonBubblePressureDewPressureBubbleTemperatureDewTemperatureReplayF32(t *testing.T) {
	replayWilsonSaturation[float32](t)
}

func replayWilsonSaturation[T Float](t *testing.T) {
	t.Helper()
	name := choose(is32[T](), "wilson_saturation_f32.tsv", "wilson_saturation.tsv")
	counts := map[string][3]int{}
	for _, row := range table("data/" + name).Rows {
		comps, f := wilsonCase[T](number(row[1]))
		got, err := wilsonSaturation(row[0], comps, f, T(number(row[2])))
		count := counts[row[0]]
		count[0]++
		if row[3] != "-" {
			count[1]++
			require(t, errorMatches(row[3], err), row, err)
		} else {
			require(t, err == nil, row, err)
			o, k, x := number(row[4]), number(row[6]), number(row[7])
			require(t, number(row[5]) == math.Abs(o), row)
			wilsonClose(t, got, o, k)
			require(t, math.Abs(x-o) <= 1e-9*math.Abs(o), "oracle routes", row)
			wilsonClose(t, got, x, 1e-9/float64(epsilon[T]())+k)
			count[2]++
		}
		counts[row[0]] = count
	}
	for i, fn := range wilsonNames {
		t.Logf("%s %s: %v", name, fn, counts[fn])
		require(t, counts[fn] == [][3]int{{34, 4, 30}, {34, 4, 30}, {35, 5, 30}, {35, 5, 30}}[i], counts)
	}
}

func TestWilsonKLnKPressurePropertiesF64(t *testing.T) { wilsonProperties[float64](t) }
func TestWilsonKLnKPressurePropertiesF32(t *testing.T) { wilsonProperties[float32](t) }
func wilsonProperties[T Float](t *testing.T) {
	t.Helper()
	for _, c := range []Component[T]{{190.564, 4.5992e6, .01142}, {369.89, 4.2512e6, .1521}, {647.096, 2.2064e7, .3443}} {
		var prev T
		for _, factor := range []T{.6, 1, 1.5} {
			temp := factor * c.Tc
			p := must(WilsonPressure(&c, temp))
			wilsonClose(t, must(WilsonK(&c, temp, p)), 1, 64)
			require(t, p > prev, "pressure rises")
			prev = p
			for _, scale := range []T{1e-6, 1, 1e6} {
				k := must(WilsonK(&c, temp, c.Pc*scale))
				direct := must(WilsonLnK(&c, temp, c.Pc*scale))
				require(t, k >= 1e-30 && k <= 1e30, "comparison band")
				require(t, abs(ln(k)-direct) <= 16*epsilon[T]()*max(1, abs(direct)), k, direct)
			}
		}
		for _, p := range []T{1e3, 1e5, 5e6} {
			wilsonClose(t, must(WilsonK(&c, c.Tc, p)), float64(c.Pc/p), 16)
		}
	}
	c := Component[T]{200, 3e6, .25}
	require(t, wilsonExponent(&c, c.Tc) == 0, "critical exponent")
	want := T(fromF64[T](5.373)*(1+c.Omega)) * (1 - c.Tc/T(250))
	require(t, wilsonExponent(&c, 250) == want, "stated product")
}

func TestWilsonBubblePressureDewPressureBubbleTemperatureDewTemperaturePropertiesF64(t *testing.T) {
	wilsonSaturationProperties[float64](t)
}

func TestWilsonBubblePressureDewPressureBubbleTemperatureDewTemperaturePropertiesF32(t *testing.T) {
	wilsonSaturationProperties[float32](t)
}

func wilsonSaturationProperties[T Float](t *testing.T) {
	t.Helper()
	for _, code := range []float64{1, 2, 3, 4, 5, 6} {
		c, f := wilsonCase[T](code)
		for _, temp := range []T{150, 250, 400, 600} {
			bubble := must(WilsonBubblePressure(c, f, temp))
			dew := must(WilsonDewPressure(c, f, temp))
			require(t, bubble >= dew*(1-8*epsilon[T]()), bubble, dew)
			wilsonClose(t, must(WilsonBubbleTemperature(c, f, bubble)), float64(temp), 64)
			wilsonClose(t, must(WilsonDewTemperature(c, f, dew)), float64(temp), 64)
			scaled := make([]T, len(f))
			for i, v := range f {
				scaled[i] = v * 2
			}
			wilsonClose(t, must(WilsonBubblePressure(c, scaled, temp)), float64(bubble), 8)
			wilsonClose(t, must(WilsonDewPressure(c, scaled, temp)), float64(dew), 8)
			for _, comp := range c {
				p := must(WilsonPressure(&comp, temp))
				for _, fn := range wilsonNames {
					arg, want := temp, p
					if strings.Contains(fn, "temperature") {
						arg, want = p, temp
					}
					wilsonClose(t, must(wilsonSaturation(fn, []Component[T]{comp}, []T{1}, arg)), float64(want), 64)
				}
			}
			inactive := Component[T]{1e30, 1, 1}
			wilsonClose(t, must(WilsonDewPressure([]Component[T]{c[0], inactive}, []T{1, 0}, temp)), float64(must(WilsonPressure(&c[0], temp))), 8)
		}
	}
	for _, pc := range []T{1, 2, 10, 100, 4e6} {
		c := []Component[T]{{300, pc, -1}, {300, pc, .1}}
		for _, p := range []T{pc / 4, pc / 2} {
			_, err := WilsonBubbleTemperature(c, []T{1, 1}, p)
			require(t, errorMatches("NoValue", err), pc, p, err)
		}
	}
}

// Given invalid inputs, when Wilson estimates run, then the first error kind and field match Rust.
func TestWilsonKLnKPressureValidation(t *testing.T) {
	c := Component[float64]{300, 4e6, .1}
	for _, fn := range []func(*Component[float64], float64, float64) (float64, error){WilsonK[float64], WilsonLnK[float64], func(c *Component[float64], temp, _ float64) (float64, error) { return WilsonPressure(c, temp) }} {
		for _, a := range []struct {
			c       Component[float64]
			temp, p float64
			name    string
		}{
			{Component[float64]{0, 0, 4}, 0, 0, "tc"}, {Component[float64]{300, 0, 4}, 0, 0, "pc"}, {Component[float64]{300, 4e6, 4}, 0, 0, "omega"}, {c, 0, 0, "t"},
		} {
			_, err := fn(&a.c, a.temp, a.p)
			require(t, errorMatches("InvalidInput:"+a.name, err), a, err)
		}
	}
	_, err := WilsonK(&c, c.Tc, 1e-306)
	require(t, errorMatches("NoValue", err), err)
	huge := c
	huge.Pc = 1e308
	_, err = WilsonPressure(&huge, 2*c.Tc)
	require(t, errorMatches("NoValue", err), err)
}

func TestWilsonBubblePressureDewPressureBubbleTemperatureDewTemperatureInvalidInputs(t *testing.T) {
	c := Component[float64]{300, 4e6, .1}
	for _, name := range wilsonNames {
		field := choose(strings.Contains(name, "dew"), "y", "x")
		for _, f := range [][]float64{nil, {0}, {-1}, {math.NaN()}, {math.Inf(1)}, {1, 1}} {
			_, err := wilsonSaturation(name, []Component[float64]{c}, f, 300)
			require(t, errorMatches("InvalidInput:"+field, err), name, f, err)
		}
		_, err := wilsonSaturation[float64](name, nil, nil, 300)
		require(t, errorMatches("InvalidInput:"+field, err), err)
		for _, bad := range []struct {
			c     Component[float64]
			field string
		}{{Component[float64]{0, 4e6, .1}, "tc"}, {Component[float64]{300, 0, .1}, "pc"}, {Component[float64]{300, 4e6, 4}, "omega"}} {
			_, err = wilsonSaturation(name, []Component[float64]{bad.c}, nil, 0)
			require(t, errorMatches("InvalidInput:"+bad.field, err), err)
		}
		argField := choose(strings.Contains(name, "temperature"), "p", "t")
		_, err = wilsonSaturation(name, []Component[float64]{c}, []float64{1}, 0)
		require(t, errorMatches("InvalidInput:"+argField, err), err)
		constant := c
		constant.Omega = -1
		for _, p := range []float64{1e3, c.Pc, 1e10} {
			got, err := wilsonSaturation(name, []Component[float64]{constant}, []float64{1}, p)
			if strings.Contains(name, "temperature") {
				require(t, errorMatches("NoValue", err), name, p, err)
			} else {
				require(t, err == nil && got == c.Pc, got, err)
			}
		}
	}
}

func TestWilsonFlashValidationErrors(t *testing.T) {
	c := []Component[float64]{{190.564, 4.5992e6, .01142}}
	for _, a := range []struct {
		c          []Component[float64]
		z          []float64
		temp, p    float64
		nk, nx, ny int
		field      string
	}{
		{nil, nil, 0, 0, 0, 0, 0, "comps"}, {c, nil, 0, 0, 0, 0, 0, "z"}, {c, []float64{1}, 0, 0, 0, 0, 0, "t"}, {c, []float64{1}, 300, 0, 0, 0, 0, "p"}, {c, []float64{1}, 300, 1e5, 0, 0, 0, "k"}, {c, []float64{1}, 300, 1e5, 1, 0, 0, "x"}, {c, []float64{1}, 300, 1e5, 1, 1, 0, "y"},
	} {
		_, err := WilsonFlash(a.c, a.z, a.temp, a.p, make([]float64, a.nk), make([]float64, a.nx), make([]float64, a.ny))
		require(t, errorMatches("InvalidInput:"+a.field, err), a, err)
		if a.field != "x" && a.field != "y" {
			_, err = WilsonVaporFraction(a.c, a.z, a.temp, a.p, make([]float64, a.nk))
			require(t, errorMatches("InvalidInput:"+a.field, err), a, err)
		}
	}
}
