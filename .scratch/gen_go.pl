use strict; use warnings; use JSON::PP;
# Generates go/README.md from docs/pages/functions.md, go/readme_examples_test.go and go/zz_out.json.
sub slurp { open my $f, '<:utf8', $_[0] or die "$_[0]: $!"; local $/; my $t = <$f>; $t }
binmode STDOUT, ':utf8';
my $fx = slurp('docs/pages/functions.md');
my %ref;
while ($fx =~ /^### (\w+)\n(.*?)(?=^#{1,3} |\z)/msg) {
    my ($k, $b) = ($1, $2); my %s;
    my @p = split /\*\*([A-Za-z ]+):\*\*/, $b; shift @p;
    while (@p) { my ($l, $v) = splice @p, 0, 2; $v =~ s/\s+\z//; $v =~ s/^\s+//; $s{$l} = $v }
    $ref{$k} = \%s;
}
my $src = slurp('go/readme_examples_test.go');
my %code;
while ($src =~ /\t+\/\/ docs:begin (\w+)\n(.*?)\t+\/\/ docs:end\n/sg) {
    my ($k, $c) = ($1, $2); $c =~ s/^\t{3}//mg; $code{$k} = $c;
}
my ($prelude) = $src =~ /func readmeExamples\(\) map\[string\]func\(\) \{\n(.*?)\treturn map/s;
$prelude =~ s/^\t//mg;
my $out = decode_json(slurp('go/zz_out.json'));
my $G = '[T Float]';
my @fn = (
 ['omega_a','OmegaA','func OmegaA[T Float](f Family) T'],
 ['omega_b','OmegaB','func OmegaB[T Float](f Family) T'],
 ['m_factor','MFactor','func MFactor[T Float](f Family, w T) (T, error)'],
 ['alpha','Alpha','func Alpha[T Float](f Family, w, tr T) (T, error)'],
 ['pure_a','PureA','func PureA[T Float](f Family, c *Component[T], t T) (T, error)'],
 ['pure_da_dt','PureDaDt','func PureDaDt[T Float](f Family, c *Component[T], t T) (T, error)'],
 ['pure_b','PureB','func PureB[T Float](f Family, c *Component[T]) (T, error)'],
 ['new','NewMixture` / `new','func NewMixture[T Float](f Family, comps []Component[T], kij []T) (*Mixture[T], error)'],
 ['family','Family','func (m *Mixture[T]) Family() Family'],
 ['components','Components','func (m *Mixture[T]) Components() []Component[T]'],
 ['count','Count','func (m *Mixture[T]) Count() int'],
 ['kij','Kij','func (m *Mixture[T]) Kij(i, j int) T'],
 ['mixture_params','MixtureParams','func MixtureParams[T Float](mix *Mixture[T], x []T, t T, work []T) (MixParams[T], error)'],
 ['mixture_d2a_dt2','MixtureD2aDt2','func MixtureD2aDt2[T Float](mix *Mixture[T], x []T, t T, work []T) (T, error)'],
 ['reduced','Reduced','func (m MixParams[T]) Reduced(t, p T) Reduced[T]'],
 ['log_term','LogTerm','func (r Reduced[T]) LogTerm(f Family, z T) T'],
 ['ln_z_minus_b','LnZMinusB','func (r Reduced[T]) LnZMinusB(z T) T'],
 ['z_roots','ZRoots','func ZRoots[T Float](family Family, a, b T) (Roots[T], error)'],
 ['z_phase','ZPhase','func ZPhase[T Float](family Family, a, b T, phase Phase) (T, error)'],
 ['pressure','Pressure','func Pressure[T Float](mix *Mixture[T], x []T, t, v T, work []T) (T, error)'],
 ['translated_volume','TranslatedVolume','func TranslatedVolume[T Float](x, c []T, v T) (T, error)'],
 ['ln_phi_shift','LnPhiShift','func LnPhiShift[T Float](c, t, p T) (T, error)'],
 ['ln_phi','LnPhi','func LnPhi[T Float](mix *Mixture[T], x []T, t, p, z T, work, out []T) error'],
 ['residual_enthalpy','ResidualEnthalpy','func ResidualEnthalpy[T Float](mix *Mixture[T], x []T, t, p, z T, work []T) (T, error)'],
 ['residual_entropy','ResidualEntropy','func ResidualEntropy[T Float](mix *Mixture[T], x []T, t, p, z T, work []T) (T, error)'],
 ['residual_gibbs','ResidualGibbs','func ResidualGibbs[T Float](mix *Mixture[T], x []T, t, p, z T, work []T) (T, error)'],
 ['rachford_rice','RachfordRice','func RachfordRice[T Float](z, k []T) (T, error)'],
 ['phase_compositions','PhaseCompositions','func PhaseCompositions[T Float](z, k []T, v T, x, y []T) error'],
 ['wilson_k','WilsonK','func WilsonK[T Float](comp *Component[T], t, p T) (T, error)'],
 ['wilson_ln_k','WilsonLnK','func WilsonLnK[T Float](comp *Component[T], t, p T) (T, error)'],
 ['wilson_pressure','WilsonPressure','func WilsonPressure[T Float](comp *Component[T], t T) (T, error)'],
 ['wilson_bubble_pressure','WilsonBubblePressure','func WilsonBubblePressure[T Float](comps []Component[T], x []T, t T) (T, error)'],
 ['wilson_dew_pressure','WilsonDewPressure','func WilsonDewPressure[T Float](comps []Component[T], y []T, t T) (T, error)'],
 ['wilson_bubble_temperature','WilsonBubbleTemperature','func WilsonBubbleTemperature[T Float](comps []Component[T], x []T, p T) (T, error)'],
 ['wilson_dew_temperature','WilsonDewTemperature','func WilsonDewTemperature[T Float](comps []Component[T], y []T, p T) (T, error)'],
 ['wilson_vapor_fraction','WilsonVaporFraction','func WilsonVaporFraction[T Float](comps []Component[T], z []T, t, p T, k []T) (T, error)'],
 ['wilson_flash','WilsonFlash','func WilsonFlash[T Float](comps []Component[T], z []T, t, p T, k, x, y []T) (T, error)'],
 ['pt_flash','PtFlash','func PtFlash[T Float](mix *Mixture[T], z []T, t, p T, work, x, y []T) (Flash[T], error)'],
 ['tangent_plane_distance','TangentPlaneDistance','func TangentPlaneDistance[T Float](mix *Mixture[T], z, w []T, t, p T, work []T) (T, error)'],
 ['stability_test','StabilityTest','func StabilityTest[T Float](mix *Mixture[T], z []T, t, p T, work, out []T) (T, error)'],
 ['saturation_pressure','SaturationPressure','func SaturationPressure[T Float](f Family, c *Component[T], t T) (T, error)'],
 ['saturation_z','SaturationZ','func SaturationZ[T Float](f Family, c *Component[T], t T) ([2]T, error)'],
 ['saturation_temperature','SaturationTemperature','func SaturationTemperature[T Float](f Family, c *Component[T], p T) (T, error)'],
 ['bubble_pressure','BubblePressure','func BubblePressure[T Float](mix *Mixture[T], x []T, t T, work, y []T) (T, error)'],
 ['dew_pressure','DewPressure','func DewPressure[T Float](mix *Mixture[T], y []T, t T, work, x []T) (T, error)'],
);
sub params {
    my ($sig) = @_;
    my @all; my ($recv) = $sig =~ /^func \((\w+) ([^)]+)\)/;
    if ($sig =~ /^func \((\w+) ([^)]+)\)/) { push @all, [$1, $2] }
    my $rest = $sig; $rest =~ s/^func (?:\([^)]*\) )?//;
    my ($ps) = $rest =~ /^\w+(?:\[[^\]]*\])?\(([^)]*)\)/;
    my @pend;
    for my $part (split /,\s*/, $ps // '') {
        if ($part =~ /^(\w+) (.+)$/) { push @all, (map { [$_, $2] } @pend), [$1, $2]; @pend = () }
        else { push @pend, $part }
    }
    return @all;
}
sub items {
    my ($t) = @_; $t = '' unless defined $t;
    $t =~ s/^\s*[-*] //; $t =~ s/\n\s*[-*] / /g; $t =~ s/\s+/ /g; $t =~ s/^ //;
    my @r;
    for my $i (split /(?<=[.;:])\s+(?=`\w+`(?:, `\w+`)*(?: \([^)]*\))?:)/, $t) {
        if ($i =~ /^((?:`\w+`(?:, )?)+)(?: \(([^)]*)\))?:\s*(.*)$/s) {
            my ($n, $u, $m) = ($1, $2, $3); my @n = $n =~ /`(\w+)`/g;
            push @r, map { [$_, $u // '', $m] } @n;
        }
    }
    @r;
}
sub anchor { my $h = lc shift; $h =~ s/[^\w\s-]//g; $h =~ s/\s/-/g; $h }
my (@index, @secs);
for my $f (@fn) {
    my ($k, $name, $sig) = @$f; my $r = $ref{$k} or die "no ref $k";
    die "no example $k" unless defined $code{$k} && defined $out->{$k};
    my @gp = params($sig); my @ri = items($r->{Inputs});
    my $heading = $name; $heading =~ s/^(.*)$/`$1`/;
    $heading = '`NewMixture`, `new`' if $k eq 'new';
    my $rows = '';
    if (@gp == @ri) {
        for my $i (0 .. $#gp) {
            my ($gn, $gt) = @{$gp[$i]}; my ($rn, $u, $m) = @{$ri[$i]};
            $gt =~ s/\bT\b/T/; $u = ($u eq '' || $u eq '1' || $u eq 'no unit') ? 'none' : $u;
            $rows .= "| `$gn` | `$gt` | $u | $m |\n";
        }
    } else {
        warn "inputs mismatch $k: go=" . scalar(@gp) . " ref=" . scalar(@ri) . "\n";
        for my $p (@gp) { $rows .= "| `$p->[0]` | `$p->[1]` | see text | see the Call line and the limits in the reference text below |\n" }
        $rows .= "\nLimits: " . ($r->{Inputs} // '') . "\n";
    }
    $rows = "| Name | Type | Unit | Meaning and limits |\n|---|---|---|---|\n$rows" if @gp;
    $rows = "This function takes no input." unless @gp;
    (my $fails = $r->{'It fails when'}) =~ s/\s+/ /g;
    my $returns_err = $sig =~ /\berror\)?$/ ? 1 : 0;
    my $errs;
    if (!$returns_err) { $errs = "This function returns no `error`. $fails" }
    else {
        my @k = ('`ErrInvalidInput` (`*InvalidInputError`)');
        push @k, '`ErrNoValue` (`*NoValueError`)' if $fails =~ /not finite|no (finite )?(value|result|root)|no valid|cannot|does not exist|non-finite/i;
        push @k, '`ErrNoConvergence` (`*NoConvergenceError`)' if $fails =~ /converge/i;
        $errs = "$fails Go error kinds: " . join(', ', @k) . ". Test them with `errors.Is` or `errors.As`; see [Errors](#errors). Correct the input that the error names.";
    }
    (my $res = $r->{Result}) =~ s/\s+/ /g;
    my $prec = $sig =~ /\[T Float\]/ ? " `T` is `float64` or `float32`; the `float32` version uses single precision." : '';
    push @index, "| [`$name`](#" . anchor($heading =~ s/`//gr) . ") | $r->{'In plain words'} |" =~ s/\n/ /gr;
    (my $pw = $r->{'In plain words'}) =~ s/\s+/ /g;
    $index[-1] = "| [" . ($k eq 'new' ? '`NewMixture`' : "`$name`") . "](#" . anchor($heading =~ s/`//gr) . ") | $pw |";
    (my $meth = $r->{Method}) =~ s/\s+/ /g;
    my $o = $out->{$k};
    push @secs, "### $heading\n\n- **In plain words:** $pw\n\n- **Call:** `$sig`.$prec\n\n- **Inputs:**\n\n$rows\n- **Result:** $res\n\n- **Errors:** $errs\n\n- **Example:**\n\n<!-- example: $k -->\n```go\n$code{$k}```\n\n```text\n$o```\n\n- **Method:** $meth\n";
}
my $langs = qx{python3 -c 1 2>/dev/null; true}; # not used
my $checker = slurp('tools/check_pages.py');
my ($L) = $checker =~ /^LANGUAGES = (.*?)^FOOTER/ms;
my $langline = do { my $t = $L; 1 };
my $lang = `perl -e 'print 1'`;
open my $lf, '<', '.scratch/langs.txt' or die; local $/; my $langs_line = <$lf>; close $lf; $/ = "\n";
my $B = 'https://github.com/ricemath/ricemath-cubic-eos/blob/main/';
my $plain = join "\n", grep { length } split /\n/, ($fx =~ /^## In plain words\n\n(.*?)\n\n## /ms)[0];
my $footer = slurp('.scratch/footer.txt');
my $pre = $prelude;
my $page = <<"EOT";
# cubiceos, for Go

$langs_line

$plain

For Go, the package is `cubiceos` in the module `ricemath.com/cubic-eos`. It uses only the Go standard library.

## Install

The Go module has no release tag today, so `go get` does not work yet. Build it from a checkout of the repository:

```sh
git clone https://github.com/ricemath/ricemath-cubic-eos.git
mkdir myapp
go -C myapp mod init example.com/myapp
go -C myapp work init . ../ricemath-cubic-eos/go
```

- Supported Go version: Go 1.24 or newer (the `go` line of `go.mod`).
- Supported platforms: all platforms that Go supports. The package is pure Go. It needs no cgo and no C compiler.
- The module has no other dependency.
- Import line: `import cubiceos "ricemath.com/cubic-eos"`.

## Quick start

This program gets a result. It prints one family constant of the van der Waals equation:

```go
package main

import (
	"fmt"

	cubiceos "ricemath.com/cubic-eos"
)

func main() {
	a := cubiceos.OmegaA[float64](cubiceos.FamilyVanDerWaals)
	fmt.Printf("omega_a %.10g\\n", a)
}
```

```text
omega_a 0.421875
```

This program shows an error. It gives a value that is not a number to `MFactor`:

```go
package main

import (
	"errors"
	"fmt"
	"math"

	cubiceos "ricemath.com/cubic-eos"
)

func main() {
	_, err := cubiceos.MFactor(cubiceos.FamilyVanDerWaals, math.NaN())
	fmt.Printf("invalid input: %t\\n", errors.Is(err, cubiceos.ErrInvalidInput))
	var detail *cubiceos.InvalidInputError
	if errors.As(err, &detail) {
		fmt.Printf("argument: %s\\nreason: %s\\n", detail.Name, detail.Reason)
	}
	fmt.Printf("error: %v\\n", err)
}
```

```text
invalid input: true
argument: omega
reason: must be finite and in [-1, 3]
error: invalid input omega: must be finite and in [-1, 3]
```

## Functions

Each function has its own section. Use this table as an index.

| Function | In plain words |
|---|---|
@{[join "\n", @index]}

Not in this language: deltas, from_f64, to_f64, abs, sqrt, cbrt, exp, ln, ln_1p, cos, acos, mul_add, is_finite.

Go has no separate functions for these. The package keeps its number helpers private. Use the `math` package and the types `float32` and `float64`.

Units are SI: temperature in K, pressure in Pa, molar volume in m³/mol, and dimensionless values have unit `none`. You must supply the properties of each substance. The package has no table of substance properties.

Many functions need a `work` slice. A `work` slice is temporary space for the function. Make it with `make([]float64, 3*mix.Count())` unless the function says another size. `Mixture` values come from `NewMixture`. Write the shared set-up of the examples once. Every example below uses it:

```go
$pre```

EOT
$page .= join("\n", @secs);
$page .= <<"EOT";

## Errors

A function that can fail returns an `error`. Check the error before you use the result.

- `ErrInvalidInput`: an input breaks a stated rule. The error value is `*InvalidInputError` with the fields `Name` (the argument) and `Reason` (the broken rule).
- `ErrNoValue`: the inputs are valid, but no value exists. The error value is `*NoValueError` with the field `Reason`.
- `ErrNoConvergence`: an iteration did not converge. The error value is `*NoConvergenceError` with the field `Reason`.

Test a kind with `errors.Is(err, cubiceos.ErrInvalidInput)`. Read the fields with `errors.As(err, &detail)`, where `detail` has the type `*cubiceos.InvalidInputError` (or one of the two other types). The second program in [Quick start](#quick-start) shows both calls.

## Number types

- Generic functions take `float32` or `float64`. They also take your own types whose underlying type is one of these. The constraint is `Float` (`~float32 | ~float64`).
- Name the type when no argument gives it, for example `cubiceos.OmegaA[float64](cubiceos.FamilyPr)`.
- `float32` gives single precision: about 7 digits. `float64` gives double precision: about 15 digits.
- Families are the constants `FamilyVanDerWaals`, `FamilySrk`, `FamilyPr` and `FamilyPr78`. Phases are `PhaseLiquid`, `PhaseVapor` and `PhaseStable`.
- `Component[T]` has the fields `Tc` (K), `Pc` (Pa) and `Omega` (no unit).
- `MixParams[T]` has `A`, `B` and `DaDt`. `Reduced[T]` has `A` and `B`. `Roots[T]` has `Count` and `Z`. `Flash[T]` has `Phase`, `V`, `ZLiquid`, `ZVapor` and `Iterations`.

## Accuracy

Go results can differ from Rust results in the last bits. They are not bit-identical. The Go tests replay the results of the Rust tests. They hold every replayed result within the tolerance of its test row. The same bounds are used as in the Rust tests. These checks cover the test inputs, not all possible valid inputs.

## Release notes

Newest first. See the full [CHANGELOG.md](${B}CHANGELOG.md) and the [Go changelog](${B}go/CHANGELOG.md).

- **Go 0.1.1:** the first Go version. The module has no release tag yet, so build it from a checkout. It holds the family constants, pure and mixture parameters, compressibility roots, fugacity coefficients, residual properties, saturation points, stability tests, the Rachford-Rice solver, Wilson estimates and the pressure-temperature flash. Errors use the sentinels `ErrInvalidInput`, `ErrNoValue` and `ErrNoConvergence`.
- **Calculations, from Rust 0.1.1 (2026-12-08):** the same calculations as the Rust crate of version 0.1.1.
- **Calculations, from Rust 0.1.0 (2026-12-07):** van der Waals, Soave-Redlich-Kwong, Peng-Robinson and PR78 equations; you supply your own substance properties.

## Help

Open an issue at https://github.com/ricemath/ricemath-cubic-eos/issues.

## Technical notes

- Go reference pages: https://pkg.go.dev/ricemath.com/cubic-eos
- Long guide: [docs/go.md](${B}docs/go.md).
- Each release is a git tag of the form `go/vX.Y.Z`. The version is the version of the Rust crate. Version v0 makes no stability promise.
- A cgo variant in `go/cgo` calls the C library; see [docs/go.md](${B}docs/go.md).
- The tests in `go/` replay the results of the Rust tests. `readme_functions_test.go` runs every example of this page and compares its output with the page.

$footer
EOT
open my $o, '>:utf8', 'go/README.md' or die; print $o $page; close $o;
