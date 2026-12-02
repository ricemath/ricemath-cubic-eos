package cubiceos

import (
	"errors"
	"fmt"
	"math"
	"path/filepath"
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

func table(name string) *fixture.Table {
	v, err := fixture.Read(filepath.Join("..", "tests", name))
	if err != nil {
		panic(err)
	}
	return v
}

func number(s string) float64 {
	v, _, err := fixture.Float(s)
	if err != nil {
		panic(err)
	}
	return v
}

func rows[T Float]() [][]string {
	v := table(filepath.Join("fixtures", fileOf[T]()))
	if strings.Join(v.Columns, "\t") != "function\ta1\ta2\ta3\ta4\ta5\ta6\ta7\terror\to\tscale\tk\tx\tmono\tgroup" {
		panic("bad fixture columns")
	}
	return v.Rows
}

func index(v float64) int {
	if !(v >= 0 && v <= 1e6 && math.Float64bits(math.Mod(v, 1)) == 0) {
		panic("bad code")
	}
	return int(v)
}

func family(v float64) Family {
	n := index(v)
	if n > 3 {
		panic("bad family")
	}
	return Family(n)
}

func phase(v float64) Phase {
	n := index(v)
	if n > 2 {
		panic("bad phase")
	}
	return Phase(n)
}

type fixtureCase map[string][]float64

func caseOf(code float64) fixtureCase {
	want := fmt.Sprint(index(code))
	out := fixtureCase{}
	for _, r := range table("fixtures/cases.tsv").Rows {
		if r[0] != want {
			continue
		}
		v, err := fixture.Floats(r[2], ",")
		if err != nil {
			panic(err)
		}
		switch r[1] {
		case "tc", "pc", "omega", "kij", "x", "k", "c":
			out[r[1]] = v
		default:
			panic("unknown case field")
		}
	}
	if len(out["x"]) == 0 {
		panic("no case")
	}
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
	r, failures, last := report{}, make([]string, 0), map[string][2]float64{}
	for _, v := range rows[T]() {
		if v[0] != name {
			continue
		}
		r.Rows++
		a := make([]T, 0, 7)
		for _, s := range v[1:8] {
			if s != "-" {
				a = append(a, fromF64[T](number(s)))
			}
		}
		got, err := f(a)
		at := fmt.Sprintf("%s %s%v", fileOf[T](), name, a)
		if v[8] != "-" {
			r.ErrorRows++
			if !errorMatches(v[8], err) {
				failures = append(failures, fmt.Sprintf("%s: want %s, got %v", at, v[8], err))
			}
			continue
		}
		if err != nil {
			failures = append(failures, fmt.Sprintf("%s: unexpected %v", at, err))
			continue
		}
		y, o, scale, k := float64(got), number(v[9]), number(v[10]), number(v[11])
		unit := float64(epsilon[T]()) * scale
		bound := k * unit
		if unit > 0 {
			r.Worst = math.Max(r.Worst, math.Abs(y-o)/unit)
		}
		if !(math.Abs(y-o) <= bound) {
			failures = append(failures, fmt.Sprintf("%s: route O got %.17g want %.17g bound %g", at, y, o, bound))
		}
		if v[12] != "-" {
			r.XRows++
			x := number(v[12])
			if !(math.Abs(y-x) <= bound+math.Abs(x-o)) {
				failures = append(failures, at+": route X")
			}
		}
		if !monotonic(last, v, y, bound) {
			failures = append(failures, at+": route P")
		}
	}
	if r.Rows == 0 {
		failures = append(failures, "no rows of "+name)
	}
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
		if len(c.messages) != 1 || !strings.HasPrefix(c.messages[0], "failed rows") {
			t.Fatalf("guard: %v", c.messages)
		}
	}
	c := &capture{}
	replay(c, "absent", func([]float64) (float64, error) { return 0, nil })
	if len(c.messages) != 1 {
		t.Fatal("missing function accepted")
	}
	if family(3) != FamilyPr78 || phase(2) != PhaseStable {
		t.Fatal("codes")
	}
	v := caseOf(3)
	if len(components[float32](v)) != len(convert[float32](v["x"])) || len(v["kij"])+len(v["k"]) != 0 || len(v["c"]) != 5 {
		t.Fatal("case")
	}
}
