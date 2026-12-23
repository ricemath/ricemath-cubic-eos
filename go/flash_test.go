package cubiceos

import (
	"errors"
	"io/fs"
	"math"
	"reflect"
	"regexp"
	"strings"
	"testing"
)

func flashRow[T Float](a []T) (T, error) {
	c := caseOf(float64(a[1]))
	mix, err := caseMixture[T](family(float64(a[0])), c)
	if err != nil {
		return 0, err
	}
	n := mix.Count()
	x, y := make([]T, n), make([]T, n)
	f, err := PtFlash(mix, caseSlice[T](c, "x"), a[2], a[3], make([]T, 6*n), x, y)
	if err != nil {
		return 0, err
	}
	switch code := index(float64(a[4])); {
	case code == 0:
		return f.V, nil
	case code == 1:
		return T(f.Phase), nil
	case code == 2:
		return f.ZLiquid, nil
	case code == 3:
		return f.ZVapor, nil
	case code < 4+n:
		return x[code-4], nil
	default:
		return y[code-4-n], nil
	}
}

// Given each fixture type, when PtFlash is replayed, then routes O, X and P and named errors pass.
func TestPtFlashReplay(t *testing.T) {
	t.Run("f64", func(t *testing.T) {
		r := replay(t, "pt_flash", flashRow[float64])
		t.Logf("pt_flash: %+v", r)
		require(t, [3]int{r.Rows, r.ErrorRows, r.XRows} == [3]int{293, 13, 233}, r)
	})
	t.Run("f32", func(t *testing.T) {
		r := replay(t, "pt_flash", flashRow[float32])
		t.Logf("pt_flash: %+v", r)
		require(t, [3]int{r.Rows, r.ErrorRows, r.XRows} == [3]int{293, 13, 233}, r)
	})
}

// Given PR fixture states, when flashed, then equilibrium, balance, normalization and feed scaling hold.
func TestPtFlashEquilibriumBalanceAndScale(t *testing.T) {
	checked := 0
	for _, row := range rows[float64]() {
		if row[0] != "pt_flash" || row[8] != "-" || number(row[1]) != 2 || number(row[5]) != 0 {
			continue
		}
		id := number(row[2])
		if id != 2 && id != 4 && id != 8 {
			continue
		}
		c := caseOf(id)
		mix, z := must(caseMixture[float64](FamilyPr, c)), caseSlice[float64](c, "x")
		n := mix.Count()
		work, x, y := make([]float64, 6*n), make([]float64, n), make([]float64, n)
		temp, p := number(row[3]), number(row[4])
		f := must(PtFlash(mix, z, temp, p, work, x, y))
		if f.Phase != FlashPhaseTwoPhase {
			continue
		}
		checked++
		require(t, f.Iterations >= 1 && f.Iterations <= 500, f)
		lpl, lpv := make([]float64, n), make([]float64, n)
		require(t, LnPhi(mix, x, temp, p, f.ZLiquid, work[:3*n], lpl) == nil)
		require(t, LnPhi(mix, y, temp, p, f.ZVapor, work[:3*n], lpv) == nil)
		var total, sx, sy float64
		for _, zi := range z {
			total += zi
		}
		for i, zi := range z {
			if zi > 0 {
				require(t, math.Abs(math.Log(x[i])+lpl[i]-math.Log(y[i])-lpv[i]) <= 1e-8, id, i)
			}
			expected := zi / total
			balance := float64((1-f.V)*x[i]) + f.V*y[i]
			require(t, math.Abs(balance-expected) <= 64*epsilon[float64]()*math.Abs(expected), id, i)
			sx += x[i]
			sy += y[i]
		}
		require(t, math.Abs(sx-1) <= 64*epsilon[float64]() && math.Abs(sy-1) <= 64*epsilon[float64](), id, sx, sy)
		scaled := make([]float64, n)
		for i, zi := range z {
			scaled[i] = 3 * zi
		}
		other := must(PtFlash(mix, scaled, temp, p, work, x, y))
		require(t, other.Phase == f.Phase && math.Abs(other.V-f.V) <= 1e-9, id, f, other)
	}
	require(t, checked >= 3, checked)
}

// Given vapor feed and oversized outputs, when flashed, then normalized feed is written and tails survive.
func TestPtFlashVaporAndSliceChecks(t *testing.T) {
	c := caseOf(2)
	mix := must(caseMixture[float64](FamilyPr, c))
	z := caseSlice[float64](c, "x")
	n := mix.Count()
	work, x, y := make([]float64, 6*n), make([]float64, n+1), make([]float64, n+1)
	x[n], y[n] = -1, -1
	f := must(PtFlash(mix, z, 450, 1e5, work, x, y))
	require(t, f.Phase == FlashPhaseVapor && f.V == 1 && math.Float64bits(f.ZLiquid) == math.Float64bits(f.ZVapor), f)
	var total float64
	for _, zi := range z {
		total += zi
	}
	for i, zi := range z {
		require(t, math.Float64bits(x[i]) == math.Float64bits(zi/total) && math.Float64bits(x[i]) == math.Float64bits(y[i]), i)
	}
	require(t, x[n] == -1 && y[n] == -1, x, y)
	for _, v := range []struct {
		name       string
		z          []float64
		temp, p    float64
		work, x, y []float64
	}{
		{"z", nil, 0, 0, nil, nil, nil},
		{"t", z, 0, 0, nil, nil, nil},
		{"p", z, 450, 0, nil, nil, nil},
		{"work", z, 450, 1e5, work[:6*n-1], nil, nil},
		{"x", z, 450, 1e5, work, x[:n-1], nil},
		{"y", z, 450, 1e5, work, x, y[:n-1]},
		{"t", z, 1e10, 1e5, work, x, y},
	} {
		_, err := PtFlash(mix, v.z, v.temp, v.p, v.work, v.x, v.y)
		var bad *InvalidInputError
		require(t, errors.As(err, &bad) && bad.Name == v.name && errors.Is(err, ErrInvalidInput), v.name, err)
	}
}

// Given phase codes, when formatted, then each classification and unknown code has a stable name.
func TestFlashPhaseString(t *testing.T) {
	for p, want := range map[FlashPhase]string{FlashPhaseLiquid: "Liquid", FlashPhaseVapor: "Vapor", FlashPhaseTwoPhase: "TwoPhase", FlashPhaseSingle: "Single", FlashPhase(-1): "Unknown"} {
		require(t, p.String() == want, p, want)
	}
}

// Given the public Rust modules, when top-level functions are collected, then the Go port map is identical.
func TestEveryRustFunctionHasAGoFunction(t *testing.T) {
	ports := map[string]any{
		"omega_a": OmegaA[float64], "omega_b": OmegaB[float64], "m_factor": MFactor[float64], "alpha": Alpha[float64],
		"pure_a": PureA[float64], "pure_da_dt": PureDaDt[float64], "pure_b": PureB[float64],
		"mixture_params": MixtureParams[float64], "mixture_d2a_dt2": MixtureD2aDt2[float64],
		"z_roots": ZRoots[float64], "z_phase": ZPhase[float64], "ln_phi": LnPhi[float64],
		"tangent_plane_distance": TangentPlaneDistance[float64], "stability_test": StabilityTest[float64],
		"saturation_pressure": SaturationPressure[float64], "saturation_z": SaturationZ[float64], "saturation_temperature": SaturationTemperature[float64],
		"bubble_pressure": BubblePressure[float64], "dew_pressure": DewPressure[float64],
		"residual_enthalpy": ResidualEnthalpy[float64], "residual_entropy": ResidualEntropy[float64], "residual_gibbs": ResidualGibbs[float64],
		"pressure": Pressure[float64], "translated_volume": TranslatedVolume[float64], "ln_phi_shift": LnPhiShift[float64],
		"rachford_rice": RachfordRice[float64], "phase_compositions": PhaseCompositions[float64],
		"wilson_k": WilsonK[float64], "wilson_ln_k": WilsonLnK[float64], "wilson_pressure": WilsonPressure[float64],
		"wilson_bubble_pressure": WilsonBubblePressure[float64], "wilson_dew_pressure": WilsonDewPressure[float64],
		"wilson_bubble_temperature": WilsonBubbleTemperature[float64], "wilson_dew_temperature": WilsonDewTemperature[float64],
		"wilson_vapor_fraction": WilsonVaporFraction[float64], "wilson_flash": WilsonFlash[float64], "pt_flash": PtFlash[float64],
		"ph_flash": PhFlash[float64], "ps_flash": PsFlash[float64],
	}
	seen := map[string]bool{}
	pattern := regexp.MustCompile(`(?m)^pub fn ([a-z0-9_]+)`)
	for _, module := range []string{"eos", "flash", "flash_energy", "fugacity", "mixing", "rachford_rice", "residual", "roots", "volume", "wilson"} {
		content, err := fs.ReadFile(repoDir(t, "src"), module+".rs")
		require(t, err == nil, module, err)
		source := strings.SplitN(string(content), "#[cfg(test)]", 2)[0]
		for _, match := range pattern.FindAllStringSubmatch(source, -1) {
			name := match[1]
			if strings.HasSuffix(name, "_u") || strings.HasSuffix(name, "_u_f32") || strings.HasSuffix(name, "_propagate") {
				continue
			}
			seen[name] = true
		}
	}
	require(t, len(seen) == 39 && len(ports) == len(seen), len(seen), len(ports))
	for name, fn := range ports {
		require(t, seen[name] && reflect.TypeOf(fn).Kind() == reflect.Func, name)
	}
	for name := range seen {
		_, ok := ports[name]
		require(t, ok, name)
	}
}
