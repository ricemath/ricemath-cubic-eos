package cubiceos

import (
	"errors"
	"fmt"
	"math"
	"os"
	"path/filepath"
	"reflect"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-cubic-eos-rust/go/internal/fixture"
)

func TestVersion(t *testing.T) {
	data, err := os.ReadFile("../Cargo.toml")
	if err != nil {
		t.Fatal(err)
	}
	if !strings.Contains(string(data), "version = \""+Version+"\"\n") {
		t.Fatalf("version %q differs from Cargo.toml", Version)
	}
}

func TestErrors(t *testing.T) {
	invalid := &InvalidInputError{Name: "t", Reason: "r"}
	noValue := &NoValueError{Reason: "r"}
	noConvergence := &NoConvergenceError{Reason: "r"}
	sentinels := []error{ErrInvalidInput, ErrNoValue, ErrNoConvergence}
	for i, tc := range []struct {
		err  error
		text string
	}{
		{invalid, "invalid input t: r"}, {noValue, "no value: r"}, {noConvergence, "no convergence: r"},
	} {
		if tc.err.Error() != tc.text {
			t.Fatalf("error text: %q", tc.err.Error())
		}
		wrapped := fmt.Errorf("context: %w", tc.err)
		for j, sentinel := range sentinels {
			if errors.Is(wrapped, sentinel) != (i == j) {
				t.Fatalf("sentinel match %d, %d", i, j)
			}
		}
		if errors.Is(wrapped, errors.New("unrelated")) {
			t.Fatal("unrelated error matches")
		}
	}
	var gotInvalid *InvalidInputError
	var gotValue *NoValueError
	var gotConvergence *NoConvergenceError
	if !errors.As(fmt.Errorf("context: %w", invalid), &gotInvalid) || *gotInvalid != *invalid {
		t.Fatal("invalid input fields lost")
	}
	if !errors.As(fmt.Errorf("context: %w", noValue), &gotValue) || *gotValue != *noValue {
		t.Fatal("no value fields lost")
	}
	if !errors.As(fmt.Errorf("context: %w", noConvergence), &gotConvergence) || *gotConvergence != *noConvergence {
		t.Fatal("no convergence fields lost")
	}
}

func TestFixtureTables(t *testing.T) {
	for _, tc := range []struct {
		file, header string
		rows         int
	}{
		{"cases.tsv", "case\tfield\tvalues", 89},
		{"values.tsv", "function\ta1\ta2\ta3\ta4\ta5\ta6\ta7\terror\to\tscale\tk\tx\tmono\tgroup", 3153},
		{"values_f32.tsv", "function\ta1\ta2\ta3\ta4\ta5\ta6\ta7\terror\to\tscale\tk\tx\tmono\tgroup", 3153},
	} {
		t.Run(tc.file, func(t *testing.T) {
			table, err := fixture.Read("../tests/fixtures/" + tc.file)
			if err != nil {
				t.Fatal(err)
			}
			if len(table.Rows) != tc.rows || strings.Join(table.Columns, "\t") != tc.header {
				t.Fatalf("table shape: %d rows, columns %v", len(table.Rows), table.Columns)
			}
			for i, name := range table.Columns {
				if table.Col(name) != i {
					t.Fatalf("column %q", name)
				}
			}
			if table.Col("absent") != -1 {
				t.Fatal("missing column found")
			}
		})
	}
}

func TestFixtureReadErrors(t *testing.T) {
	path := filepath.Join(t.TempDir(), "table.tsv")
	for _, text := range []string{"a\tb\n1\n", "a\tb\n1\t2\t3\n", "# no header\n"} {
		if err := os.WriteFile(path, []byte(text), 0o600); err != nil {
			t.Fatal(err)
		}
		if _, err := fixture.Read(path); err == nil {
			t.Fatalf("accepted %q", text)
		}
	}
	if _, err := fixture.Read(path + ".missing"); err == nil {
		t.Fatal("missing file accepted")
	}
	if err := os.WriteFile(path, []byte("# comment\na\tb\n# comment\n1\t\n"), 0o600); err != nil {
		t.Fatal(err)
	}
	table, err := fixture.Read(path)
	if err != nil {
		t.Fatal(err)
	}
	if !reflect.DeepEqual(table.Rows, [][]string{{"1", ""}}) {
		t.Fatalf("empty field lost: %v", table.Rows)
	}
}

func TestFixtureNumbers(t *testing.T) {
	for _, tc := range []struct {
		field string
		want  float64
	}{
		{"1.25", 1.25}, {"-2", -2}, {"nan", math.NaN()}, {"inf", math.Inf(1)}, {"-inf", math.Inf(-1)},
	} {
		value, ok, err := fixture.Float(tc.field)
		if err != nil || !ok {
			t.Fatalf("parse %q: %v", tc.field, err)
		}
		if value != tc.want && !(math.IsNaN(value) && math.IsNaN(tc.want)) {
			t.Fatalf("parse %q: got %v, want %v", tc.field, value, tc.want)
		}
	}
	if _, ok, err := fixture.Float("-"); ok || err != nil {
		t.Fatal("missing value not recognized")
	}
	if _, _, err := fixture.Float("bad"); err == nil {
		t.Fatal("invalid number accepted")
	}
	values, err := fixture.Floats("1,2", ",")
	if err != nil || !reflect.DeepEqual(values, []float64{1, 2}) {
		t.Fatalf("list: %v, %v", values, err)
	}
	if values, err = fixture.Floats("-", ","); err != nil || len(values) != 0 {
		t.Fatal("missing list not recognized")
	}
	for _, field := range []string{"1,bad", "1,-", ""} {
		if _, err := fixture.Floats(field, ","); err == nil {
			t.Fatalf("invalid list %q accepted", field)
		}
	}
}

func TestModule(t *testing.T) {
	data, err := os.ReadFile("go.mod")
	if err != nil {
		t.Fatal(err)
	}
	if string(data) != "module github.com/ricemath/ricemath-cubic-eos-rust/go\n\ngo 1.24\n" {
		t.Fatalf("unexpected module: %s", data)
	}
	if _, err := os.Stat("go.sum"); !errors.Is(err, os.ErrNotExist) {
		t.Fatalf("go.sum must be absent: %v", err)
	}
}
