package cubiceos

import (
	"errors"
	"fmt"
	"math"
	"path/filepath"
	"strconv"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-cubic-eos-rust/go/internal/fixture"
)

type report struct {
	Rows, ErrorRows, XRows int
	Worst                  float64
}
type reporter interface {
	Helper()
	Errorf(string, ...any)
}

func fileOf[T Float]() string {
	if is32[T]() {
		return "values_f32.tsv"
	}
	return "values.tsv"
}

func must[V any](v V, err error) V {
	if err != nil {
		panic(err)
	}
	return v
}

func table(name string) *fixture.Table { return must(fixture.Read(filepath.Join("..", "tests", name))) }
func number(s string) float64          { return must(strconv.ParseFloat(s, 64)) }
func assert(ok bool, message string) {
	if !ok {
		panic(message)
	}
}

func rows[T Float]() [][]string {
	v := table(filepath.Join("fixtures", fileOf[T]()))
	assert(strings.Join(v.Columns, "\t") == "function\ta1\ta2\ta3\ta4\ta5\ta6\ta7\terror\to\tscale\tk\tx\tmono\tgroup", "bad fixture columns")
	return v.Rows
}

func index(v float64) int {
	assert(v >= 0 && v <= 1e6 && math.Float64bits(math.Mod(v, 1)) == 0, "bad code")
	return int(v)
}

func family(v float64) Family {
	assert(index(v) <= 3, "bad family")
	return Family(v)
}

func phase(v float64) Phase {
	assert(index(v) <= 2, "bad phase")
	return Phase(v)
}

type fixtureCase map[string][]float64

func caseOf(code float64) fixtureCase {
	want := fmt.Sprint(index(code))
	out := fixtureCase{}
	for _, r := range table("fixtures/cases.tsv").Rows {
		if r[0] != want {
			continue
		}
		assert(strings.Contains("|tc|pc|omega|kij|x|k|c|", "|"+r[1]+"|"), "unknown case field")
		out[r[1]] = must(fixture.Floats(r[2], ","))
	}
	assert(len(out["x"]) > 0, "no case")
	return out
}

func convert[T Float](v []float64) []T {
	out := make([]T, len(v))
	for i, x := range v {
		out[i] = fromF64[T](x)
	}
	return out
}

func components[T Float](c fixtureCase) []Component[T] {
	out := make([]Component[T], len(c["tc"]))
	for i := range out {
		out[i] = Component[T]{fromF64[T](c["tc"][i]), fromF64[T](c["pc"][i]), fromF64[T](c["omega"][i])}
	}
	return out
}

func errorMatches(want string, err error) bool {
	var bad *InvalidInputError
	if strings.HasPrefix(want, "InvalidInput:") {
		return errors.As(err, &bad) && bad.Name == strings.TrimPrefix(want, "InvalidInput:")
	}
	return want == "NoValue" && errors.Is(err, ErrNoValue)
}

// replay checks O: |y-o|<=k eps scale; X adds |x-o| to that bound; P permits
// reversal by at most twice the larger adjacent bound. NaN always fails.
// Error rows match both kind and argument name. Missing functions fail.
func replay[T Float](t reporter, name string, f func([]T) (T, error)) report {
	t.Helper()
	r, failures, last := report{}, []string{}, map[string][2]float64{}
	check := func(ok bool, at string, detail any) {
		if !ok {
			failures = append(failures, fmt.Sprint(at, ": ", detail))
		}
	}
	for _, v := range rows[T]() {
		if v[0] != name {
			continue
		}
		r.Rows++
		a := []T{}
		for _, s := range v[1:8] {
			if s != "-" {
				a = append(a, fromF64[T](number(s)))
			}
		}
		got, err := f(a)
		at := fmt.Sprintf("%s %s%v", fileOf[T](), name, a)
		if v[8] != "-" {
			r.ErrorRows++
			check(errorMatches(v[8], err), at, fmt.Sprintf("want %s, got %v", v[8], err))
			continue
		}
		check(err == nil, at, err)
		if err != nil {
			continue
		}
		y, o, unit := float64(got), number(v[9]), float64(epsilon[T]())*number(v[10])
		bound := number(v[11]) * unit
		if unit > 0 {
			r.Worst = math.Max(r.Worst, math.Abs(y-o)/unit)
		}
		check(math.Abs(y-o) <= bound, at, fmt.Sprintf("route O got %.17g want %.17g bound %g", y, o, bound))
		if v[12] != "-" {
			r.XRows++
			x := number(v[12])
			check(math.Abs(y-x) <= bound+math.Abs(x-o), at, "route X")
		}
		check(monotonic(last, v, y, bound), at, "route P")
	}
	check(r.Rows > 0, name, "no rows")
	if len(failures) > 0 {
		t.Errorf("failed rows: %s %s\n%s", fileOf[T](), name, strings.Join(failures, "\n"))
	}
	return r
}

func monotonic(last map[string][2]float64, v []string, y, bound float64) bool {
	if v[13] == "-" {
		return true
	}
	prev, ok := last[v[14]]
	last[v[14]] = [2]float64{y, bound}
	if !ok {
		return true
	}
	step := y - prev[0]
	if v[13] != "up" {
		step = -step
	}
	return -step <= 2*math.Max(bound, prev[1])
}

// Shape adapters let later rows pass a Go function directly to the same replay.
func replayFamily[T Float](t reporter, n string, f func(Family) T) report {
	return replay(t, n, func(a []T) (T, error) { return f(family(float64(a[0]))), nil })
}

func replayFamily1[T Float](t reporter, n string, f func(Family, T) (T, error)) report {
	return replay(t, n, func(a []T) (T, error) { return f(family(float64(a[0])), a[1]) })
}

func replayFamily2[T Float](t reporter, n string, f func(Family, T, T) (T, error)) report {
	return replay(t, n, func(a []T) (T, error) { return f(family(float64(a[0])), a[1], a[2]) })
}

func replayComponent[T Float](t reporter, n string, f func(Family, *Component[T], T) (T, error)) report {
	return replay(t, n, func(a []T) (T, error) { return f(family(float64(a[0])), &Component[T]{a[1], a[2], a[3]}, a[4]) })
}

func replayCoVolume[T Float](t reporter, n string, f func(Family, *Component[T]) (T, error)) report {
	return replay(t, n, func(a []T) (T, error) { return f(family(float64(a[0])), &Component[T]{a[1], a[2], a[3]}) })
}

type capture struct{ messages []string }

func (*capture) Helper()                     {}
func (c *capture) Errorf(f string, a ...any) { c.messages = append(c.messages, fmt.Sprintf(f, a...)) }

func TestReplayGuards(t *testing.T) {
	for _, f := range []func([]float64) (float64, error){func(a []float64) (float64, error) { return OmegaA[float64](family(a[0])) * (1 + 1e-6), nil }, func([]float64) (float64, error) { return math.NaN(), nil }, func([]float64) (float64, error) { return 0, &InvalidInputError{"wrong", "test"} }} {
		c := &capture{}
		replay(c, "omega_a", f)
		require(t, !(len(c.messages) != 1 || !strings.HasPrefix(c.messages[0], "failed rows")), "guard: %v", c.messages)
	}
	c := &capture{}
	replay(c, "absent", func([]float64) (float64, error) { return 0, nil })
	require(t, !(len(c.messages) != 1), "missing function accepted")
	require(t, !(family(3) != FamilyPr78 || phase(2) != PhaseStable), "codes")
	v := caseOf(3)
	require(t, !(len(components[float32](v)) != len(convert[float32](v["x"])) || len(v["kij"])+len(v["k"]) != 0 || len(v["c"]) != 5), "case")
}
