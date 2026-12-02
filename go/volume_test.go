package cubiceos

import (
	"math"
	"testing"
)

func TestPressureTranslatedVolumeLnPhiShiftReplayF64(t *testing.T) { replayVolume[float64](t) }
func TestPressureTranslatedVolumeLnPhiShiftReplayF32(t *testing.T) { replayVolume[float32](t) }
func replayVolume[T Float](t *testing.T) {
	t.Helper()
	for i, name := range []string{"pressure", "translated_volume", "ln_phi_shift"} {
		r := replay(t, name, func(a []T) (T, error) {
			switch name {
			case "ln_phi_shift":
				return LnPhiShift(a[0], a[1], a[2])
			case "translated_volume":
				c := caseOf(float64(a[0]))
				return TranslatedVolume(caseSlice[T](c, "x"), caseSlice[T](c, "c"), a[1])
			default:
				c := caseOf(float64(a[1]))
				mix, err := caseMixture[T](family(float64(a[0])), c)
				if err != nil {
					return 0, err
				}
				return Pressure(mix, caseSlice[T](c, "x"), a[2], a[3], make([]T, 3*mix.Count()))
			}
		})
		t.Logf("%s: %+v", name, r)
		require(t, [3]int{r.Rows, r.ErrorRows, r.XRows} == [][3]int{{200, 12, 188}, {13, 5, 8}, {25, 13, 12}}[i], r)
	}
}

// Given a gas mixture, when volume is large or rises above liquid volumes, then pressure is ideal or decreases.
func TestPressureIdealGasAndFallsAsVolumeRises(t *testing.T) {
	mix, x, w := phaseCase(2, FamilyPr)
	p := must(Pressure(mix, x, 300, 1e3, w))
	require(t, math.Abs(p-GasConstant*300/1e3) <= 1e-6*GasConstant*300/1e3, p)
	b := must(MixtureParams(mix, x, 400, w)).B
	previous := math.Inf(1)
	for _, factor := range []float64{2, 5, 10, 100} {
		p = must(Pressure(mix, x, 400, factor*b, w))
		require(t, p < previous, p, previous)
		previous = p
	}
}

// Given zero or uniform shifts, when volume is translated, then the expected subtraction occurs.
func TestTranslatedVolumeZeroAndUniformShift(t *testing.T) {
	x, v, c := []float64{.25, .75}, 1e-3, 1e-5
	same := must(TranslatedVolume(x, []float64{0, 0}, v))
	require(t, math.Float64bits(same) == math.Float64bits(v), same)
	require(t, near(must(TranslatedVolume(x, []float64{c, c}, v)), v-c, 4), v)
}

// Given a constant shift, when pressure doubles, then its log fugacity correction doubles.
func TestLnPhiShiftZeroAndPressureScale(t *testing.T) {
	require(t, math.Float64bits(math.Abs(must(LnPhiShift(0., 300., 1e5)))) == 0, "zero shift")
	once, twice := must(LnPhiShift(-4e-6, 300., 1e5)), must(LnPhiShift(-4e-6, 300., 2e5))
	require(t, near(twice, 2*once, 4), once, twice)
}

// Given invalid volumes or shift lengths, when called, then the offending input is named.
func TestPressureAndTranslatedVolumeInputChecks(t *testing.T) {
	mix, x, w := phaseCase(2, FamilyPr)
	b := must(MixtureParams(mix, x, 300, w)).B
	for _, v := range []float64{b, b * .5} {
		_, err := Pressure(mix, x, 300, v, w)
		require(t, errorMatches("InvalidInput:v", err), err)
	}
	for _, a := range []struct{ x, c []float64 }{{[]float64{.4, .6}, []float64{1e-6}}, {[]float64{1}, []float64{1e-6, 2e-6}}} {
		_, err := TranslatedVolume(a.x, a.c, 1e-3)
		require(t, errorMatches("InvalidInput:c", err), err)
	}
}

// Given multiple invalid inputs or overflow, when volume APIs run, then checks retain signature order and result errors.
func TestPressureTranslatedVolumeLnPhiShiftEdgeCases(t *testing.T) {
	mix, x, w := phaseCase(2, FamilyPr)
	for _, a := range []struct {
		x       []float64
		temp, v float64
		name    string
	}{
		{nil, 0, 0, "x"}, {x, 0, 0, "t"}, {x, 300, 0, "v"}, {x, 300, 1, "work"},
	} {
		_, err := Pressure(mix, a.x, a.temp, a.v, nil)
		require(t, errorMatches("InvalidInput:"+a.name, err), err)
	}
	_, err := Pressure(mix, x, 1e6, 1, w)
	require(t, errorMatches("InvalidInput:t", err), err)
	for _, a := range []struct {
		x, c []float64
		v    float64
		want string
	}{
		{nil, nil, math.NaN(), "InvalidInput:x"},
		{[]float64{1}, nil, math.NaN(), "InvalidInput:c"},
		{[]float64{1}, []float64{math.NaN()}, math.NaN(), "InvalidInput:c"},
		{[]float64{1}, []float64{0}, math.NaN(), "InvalidInput:v"},
		{[]float64{1}, []float64{math.MaxFloat64}, -math.MaxFloat64, "NoValue"},
	} {
		_, err := TranslatedVolume(a.x, a.c, a.v)
		require(t, errorMatches(a.want, err), err)
	}
	for _, a := range []struct {
		c, temp, p float64
		want       string
	}{
		{math.NaN(), 0, 0, "InvalidInput:c"},
		{0, 0, 0, "InvalidInput:t"},
		{0, 300, 0, "InvalidInput:p"},
		{math.MaxFloat64, 300, 2, "NoValue"},
	} {
		_, err := LnPhiShift(a.c, a.temp, a.p)
		require(t, errorMatches(a.want, err), err)
	}
	got := must(TranslatedVolume([]float64{2, 6}, []float64{-1, -1}, -2.))
	require(t, got == -1, got)
}

// Given huge finite coefficients, when roots are requested, then overflow is NoValue.
func TestRootsOverflow(t *testing.T) {
	_, err := ZRoots(FamilyPr, math.MaxFloat64, math.MaxFloat64)
	require(t, errorMatches("NoValue", err), err)
}
