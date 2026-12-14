use strict; use warnings;
# Generates docs/perl.md from docs/pages/functions.md, the module table and real runs of every example.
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
my $pm = slurp('perl/lib/Math/RiceMath/CubicEos.pm');
my @table;
while ($pm =~ /^\s+\[ '(\w+)',\s+'([^']*)',\s+'([^']*)',\s+'(\w+)' \],$/mg) { push @table, [$1, $2, $3, $4] }
die "table" unless @table == 37;
my @names = map { $_->[0] } @table;
my $prelude = <<'EOT';
use strict;
use warnings;

use Math::RiceMath::CubicEos qw(
    omega_a omega_b m_factor alpha pure_a pure_da_dt pure_b mixture_params mixture_d2a_dt2
    rachford_rice phase_compositions residual_enthalpy residual_entropy residual_gibbs
    z_roots z_phase pressure translated_volume ln_phi_shift wilson_k wilson_ln_k
    wilson_pressure wilson_bubble_pressure wilson_dew_pressure wilson_bubble_temperature
    wilson_dew_temperature wilson_vapor_fraction wilson_flash ln_phi tangent_plane_distance
    stability_test saturation_pressure saturation_z saturation_temperature bubble_pressure
    dew_pressure pt_flash
    omega_a_f32 omega_b_f32 m_factor_f32 alpha_f32 pure_a_f32 pure_da_dt_f32 pure_b_f32
    mixture_params_f32 mixture_d2a_dt2_f32 rachford_rice_f32 phase_compositions_f32
    residual_enthalpy_f32 residual_entropy_f32 residual_gibbs_f32 z_roots_f32 z_phase_f32
    pressure_f32 translated_volume_f32 ln_phi_shift_f32 wilson_k_f32 wilson_ln_k_f32
    wilson_pressure_f32 wilson_bubble_pressure_f32 wilson_dew_pressure_f32
    wilson_bubble_temperature_f32 wilson_dew_temperature_f32 wilson_vapor_fraction_f32
    wilson_flash_f32 ln_phi_f32 tangent_plane_distance_f32 stability_test_f32
    saturation_pressure_f32 saturation_z_f32 saturation_temperature_f32 bubble_pressure_f32
    dew_pressure_f32 pt_flash_f32
);

my $comp  = { tc => 190.564, pc => 4599200, omega => 0.01142 };
my $comps = [ $comp, { tc => 305.322, pc => 4872200, omega => 0.0995 } ];
my $mix   = { family => 2, comps => $comps, kij => undef };
my $x     = [ 0.7, 0.3 ];
my $w     = [ 0.6, 0.4 ];
my $k     = [ 2.5, 0.3 ];
my ( $t, $p, $z ) = ( 150.0, 1.0e6, 0.05 );
my $work = [ (0) x 12 ];
EOT
my %K = (
 num   => sub { "printf \"%.6g\\n\", \$fn->(\n    $_[0]\n);" },
 mp    => sub { "my \$r = \$fn->($_[0]);\nprintf \"%.6g %.6g %.6g\\n\", \@{\$r}{qw( a b da_dt )};" },
 xy    => sub { "my \$r = \$fn->($_[0]);\nprintf \"%.6g %.6g %.6g %.6g\\n\", \@{ \$r->{x} }, \@{ \$r->{y} };" },
 roots => sub { "my \$r = \$fn->($_[0]);\nprintf \"%d %.6g\\n\", \$r->{count}, \$r->{z}[0];" },
 vec   => sub { "my \$r = \$fn->($_[0]);\nprintf \"%.6g %.6g\\n\", \@{\$r};" },
 pair  => sub { "my \$r = \$fn->($_[0]);\nprintf \"%.6g %.6g\\n\", \@{\$r};" },
 flash => sub { "my \$r = \$fn->($_[0]);\nprintf \"%s %.6g %.6g %.6g %d\\n\", \@{\$r}{qw( phase v z_liquid z_vapor iterations )};" },
);
my %A = (
 omega_a => '2', omega_b => '2', m_factor => '2, 0.01142', alpha => '2, 0.01142, 0.8',
 pure_a => '2, $comp, $t', pure_da_dt => '2, $comp, $t', pure_b => '2, $comp',
 mixture_params => '$mix, $x, $t, $work', mixture_d2a_dt2 => '$mix, $x, $t, $work',
 rachford_rice => '$x, $k', phase_compositions => '$x, $k, 0.3, [ 0, 0 ], [ 0, 0 ]',
 residual_enthalpy => '$mix, $x, $t, $p, $z, $work', residual_entropy => '$mix, $x, $t, $p, $z, $work',
 residual_gibbs => '$mix, $x, $t, $p, $z, $work', z_roots => '2, 0.1, 0.01', z_phase => '2, 0.1, 0.01, 0',
 pressure => '$mix, $x, $t, 1.0e-3, $work', translated_volume => '$x, [ 1.0e-6, 2.0e-6 ], 1.0e-3',
 ln_phi_shift => '1.0e-6, $t, $p', wilson_k => '$comp, $t, $p', wilson_ln_k => '$comp, $t, $p',
 wilson_pressure => '$comp, $t', wilson_bubble_pressure => '$comps, $x, $t', wilson_dew_pressure => '$comps, $x, $t',
 wilson_bubble_temperature => '$comps, $x, $p', wilson_dew_temperature => '$comps, $x, $p',
 wilson_vapor_fraction => '$comps, $x, $t, $p, [ 0, 0 ]', wilson_flash => '$comps, $x, $t, $p, [ 0, 0 ], [ 0, 0 ], [ 0, 0 ]',
 ln_phi => '$mix, $x, $t, $p, $z, $work, [ 0, 0 ]', tangent_plane_distance => '$mix, $x, $w, $t, $p, $work',
 stability_test => '$mix, $x, $t, $p, $work, [ 0, 0 ]', saturation_pressure => '2, $comp, $t',
 saturation_z => '2, $comp, $t', saturation_temperature => '2, $comp, $p',
 bubble_pressure => '$mix, $x, 170.0, $work, [ 0, 0 ]', dew_pressure => '$mix, $x, 170.0, $work, [ 0, 0 ]',
 pt_flash => '$mix, $x, $t, $p, $work, [ 0, 0 ], [ 0, 0 ]',
);
my %KIND = (mixture_params => 'mp', phase_compositions => 'xy', z_roots => 'roots', ln_phi => 'vec', saturation_z => 'pair', pt_flash => 'flash');
my %ARGTXT = (f => ['integer', 'no unit'], p => ['integer', 'no unit'], r => ['number', ''], c => ['hash ref `{ tc, pc, omega }`', ''],
    m => ['hash ref `{ family, comps, kij }`', ''], v => ['array ref of numbers', ''], w => ['array ref of numbers', ''],
    C => ['array ref of component hash refs', ''], o => ['array ref of numbers (output, filled in place)', ''],
    O => ['array ref of numbers (output, filled in place)', ''], i => ['array ref (ignored)', 'none']);
my %RT = (r => 'number', mp => 'hash ref `{ a, b, da_dt }`', roots => 'hash ref `{ count, z }`', xy => 'hash ref `{ x, y }`', vec => 'array ref (the `out` argument)',
    pair => 'array ref `[ z_liquid, z_vapor ]`', flash => 'hash ref `{ v, z_liquid, z_vapor, phase, iterations }`');
sub items {
    my ($t) = @_; $t = '' unless defined $t;
    $t =~ s/\s+/ /g; $t =~ s/^ //; $t =~ s/^[-*] //; $t =~ s/\n\s*[-*] / /g;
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
sub run {
    my ($code) = @_;
    open my $f, '-|', $^X, '-I', '/home/kevin/perl5/lib/perl5', '-I', 'perl/lib', '-e', $code or die;
    local $/; my $o = <$f>; close $f or die "example failed: $code";
    $o;
}
my (@index, @secs);
for my $row (@table) {
    my ($name, $kinds, $argn, $res) = @$row;
    my $r = $ref{$name} or die "no ref $name";
    my @pa = split ' ', $argn; my @kk = split ' ', $kinds; my @ri = items($r->{Inputs});
    my $rows = '';
    if (@pa == @ri) {
        for my $i (0 .. $#pa) {
            my ($ty, $un) = @{$ARGTXT{$kk[$i]}}; my ($rn, $u, $m) = @{$ri[$i]};
            $u = ($u eq '' || $u eq '1' || $u eq 'no unit') ? 'none' : $u; $u = $un if $un eq 'none' && $kk[$i] eq 'i';
            $rows .= "| `$pa[$i]` | $ty | $u | $m |\n";
        }
    } else {
        warn "mismatch $name perl=" . @pa . " ref=" . @ri . "\n";
        for my $i (0 .. $#pa) { my ($ty) = @{$ARGTXT{$kk[$i]}}; $rows .= "| `$pa[$i]` | $ty | see text | see the limits below |\n" }
    }
    $rows = "| Name | Type | Unit | Meaning and limits |\n|---|---|---|---|\n$rows";
    (my $fails = $r->{'It fails when'}) =~ s/\s+/ /g;
    my @k = ('`Math::RiceMath::CubicEos::Error::InvalidInput`');
    push @k, '`Math::RiceMath::CubicEos::Error::NoValue`' if $fails =~ /not finite|no (finite )?(value|result|root)|no valid|cannot|does not exist|non-finite/i;
    push @k, '`Math::RiceMath::CubicEos::Error::NoConvergence`' if $fails =~ /converge/i;
    my $errs = "$fails Perl throws an exception object of the class " . join(' or ', @k) . ". Catch it with `eval`; see [Errors](#errors). Correct the input that `field` and `reason` of the object name.";
    (my $rtext = $r->{Result}) =~ s/\s+/ /g; (my $pw = $r->{'In plain words'}) =~ s/\s+/ /g; (my $meth = $r->{Method}) =~ s/\s+/ /g;
    my $kind = $KIND{$name} // ($res eq 'r' ? 'num' : die "kind $name");
    my $body = $K{$kind}->($A{$name} // die "args $name");
    $body = $K{num}->($A{$name}) if $kind eq 'num';
    # indent the body for the loop
    $body =~ s/^/    /mg;
    my $code = "for my \$fn ( \\&$name, \\&${name}_f32 ) {\n$body\n}\n";
    my $o = run($prelude . "\n" . $code);
    my $sig = "$name( " . join(', ', map { "\$$_" } @pa) . " )";
    $sig = "$name()" unless @pa;
    my $sigf = $sig =~ s/^$name/${name}_f32/r;
    push @index, "| [`$name`](#" . anchor($name) . ") | $pw |";
    push @secs, "### `$name`\n\n- **In plain words:** $pw\n\n- **Call:** `Math::RiceMath::CubicEos::$sig`. The twin `Math::RiceMath::CubicEos::$sigf` does the same in single precision.\n\n- **Inputs:**\n\n$rows\n- **Result:** $RT{$res} . $rtext\n\n- **Errors:** $errs\n\n- **Example:** the first line is the double-precision result and the second line is the single-precision result.\n\n<!-- example: $name -->\n```perl\n$code```\n\n```text\n$o```\n\n- **Method:** $meth\n";
    $secs[-1] =~ s/\Q$RT{$res} . \E/$RT{$res}. /;
}
my $langs = slurp('.scratch/langs.txt'); my $footer = slurp('.scratch/footer.txt');
my $plain = ($fx =~ /^## In plain words\n\n(.*?)\n\n## /ms)[0];
my $B = 'https://github.com/ricemath/ricemath-cubic-eos/blob/main/';
my $script = slurp('perl/examples/example.pl');
my $exout = run_script();
sub run_script { open my $f, '-|', $^X, '-I', '/home/kevin/perl5/lib/perl5', '-I', 'perl/lib', 'perl/examples/example.pl' or die; local $/; my $o = <$f>; close $f or die; $o }
my $errprog = <<'EOT';
use strict;
use warnings;

use Scalar::Util qw( blessed );
use Math::RiceMath::CubicEos qw( m_factor );

# A negative acentric factor below -1 is not valid input.
my $ok = eval { m_factor( 2, 9.0 ); 1 };
if ( !$ok ) {
    my $error = $@;
    if ( blessed $error && $error->isa('Math::RiceMath::CubicEos::Error::InvalidInput') ) {
        printf "%s\nfield: %s\nreason: %s\n", ref $error, $error->field, $error->reason;
    }
}
EOT
my $errout = run($errprog);
my $setup_out = '';
my $page = <<"EOT";
# Math::RiceMath::CubicEos, for Perl

$langs

$plain

For Perl, the module is `Math::RiceMath::CubicEos`. It calls the C library of this repository through FFI::Platypus, so Perl gets the same results as the Rust crate.

## Install

The module is in the repository folder `perl/`. It is in no package registry. Do not look for it on CPAN. Build it from a checkout:

1. Get the code and build the C library:

```sh
git clone https://github.com/ricemath/ricemath-cubic-eos.git
cargo build --release -p ricemath-cubic-eos-capi
```

2. Install FFI::Platypus version 2.00 or later. For the tests, also install Test2::V0.
3. Point the module to the library with the variable `RICEMATH_CUBIC_EOS_LIB`. If you do not set it, the module uses `target/release/libricemath_cubic_eos_capi.so` (`.dylib` on macOS).
4. Run a script with `perl -I perl/lib script.pl`.

- Supported platforms: Linux and macOS, where Rust, a C linker and FFI::Platypus work. The module needs a perl that supports FFI::Platypus 2.00.
- Import line: `use Math::RiceMath::CubicEos qw( omega_a z_roots );`. Name the functions that you want. The module exports nothing by default.

## Quick start

This program gets results and shows one error at the end. Run it with `perl -I perl/lib perl/examples/example.pl`:

```perl
$script```

<!-- expected output of perl/examples/example.pl -->

```text
$exout```

This short program shows only an error. It gives an acentric factor that is outside the range from -1 to 3:

<!-- program: quick_error -->
```perl
$errprog```

```text
$errout```

## Functions

Each function has its own section. Use this table as an index. Every function has a twin with the suffix `_f32` that uses single precision.

| Function | In plain words |
|---|---|
@{[join "\n", @index]}

Not in this language: deltas, new, family, components, count, kij, reduced, log_term, ln_z_minus_b, from_f64, to_f64, abs, sqrt, cbrt, exp, ln, ln_1p, cos, acos, mul_add, is_finite.

Perl has no mixture object and no number trait. A mixture is a hash ref. Use the Perl operators for number work.

Units are SI: temperature in K, pressure in Pa and molar volume in m³/mol. Dimensionless values have unit `none`. You must supply the properties of each substance. The module has no table of substance properties.

- A family is the integer 0 (van der Waals), 1 (SRK), 2 (PR) or 3 (PR78).
- A phase selector is 0 (liquid), 1 (vapor) or 2 (stable).
- A component is a hash ref `{ tc, pc, omega }`.
- A mixture is a hash ref `{ family, comps, kij }`. `comps` is an array ref of components. `kij` is a flat row-major array ref, or `undef` for all zeros.
- A vector is an array ref of numbers. Output array refs are filled in place, and only on success.
- A `work` array ref is temporary space with 3 entries for each component. The residual and pressure functions accept it and ignore it. The examples use 12 entries, enough for every function here.

All examples use this set-up. The test script runs each example after it:

<!-- example-setup -->
```perl
$prelude```

EOT
$page .= join("\n", @secs);
$page .= <<"EOT";

## Errors

A non-zero code of the C library throws an object. The class of the object is a subclass of `Math::RiceMath::CubicEos::Error`:

- `InvalidInput`: an input breaks a stated rule.
- `NoValue`: the inputs are valid, but no value exists.
- `NoConvergence`: an iteration did not converge.
- `NullPointer`, `Panic` and `UnknownError`: faults inside the library. A correct program does not see them.
- `LibraryNotFound`: the C library file is missing. Build it or set `RICEMATH_CUBIC_EOS_LIB`.

The object has these accessors: `status`, `kind`, `kind_name`, `field` (the name of the argument), `reason`, `position`, `set`, and the number fields `expected`, `found`, `index`, `expected_value` and `found_value`.

Catch the exception with `eval`. Test its class with `->isa`. The program `quick_error` in [Quick start](#quick-start) shows this. The pattern is:

```perl
my \$ok = eval { z_roots( 2, -1, 0.01 ); 1 };
if ( !\$ok && ref \$@ && \$@->isa('Math::RiceMath::CubicEos::Error') ) {
    print \$@->kind_name, q{ }, \$@->field, "\\n";
}
```

## Number types

- Perl numbers are double-precision floating-point numbers. The plain functions use double precision (about 15 digits).
- The `_f32` twin of each function converts the numbers to single precision (about 7 digits), calls the C library and gives the result back as a Perl number.
- Integers select the family and the phase.
- `nan` and infinity are not valid input. They throw `InvalidInput`.

## Accuracy

The module does not do the equations in Perl. It calls the same code as the Rust crate. The tests replay the results of the Rust crate for every function, in double and single precision. They compare the status, the exact bits of the numbers and the name of the field in each error. The largest difference is zero: every replayed result has the same bits as the Rust result. These checks cover the test inputs, not all possible valid inputs.

## Release notes

Newest first. See the full [CHANGELOG.md](${B}CHANGELOG.md).

- **Perl 0.1.1:** the module `Math::RiceMath::CubicEos` is in this repository. It is in no package registry. It has all the functions of this page, in double and single precision, and exception objects with the details of each error.
- **Calculations, from Rust 0.1.1 (2026-12-08):** the same calculations as the Rust crate of version 0.1.1.
- **Calculations, from Rust 0.1.0 (2026-12-07):** van der Waals, Soave-Redlich-Kwong, Peng-Robinson and PR78 equations; you supply your own substance properties.

## Help

Open an issue at https://github.com/ricemath/ricemath-cubic-eos/issues.

## Technical notes

- The binding uses FFI::Platypus 2.x to call the C library, see [c-api.md](${B}docs/c-api.md). It does not reimplement the equations in Perl, so Perl callers get the same bits, codes and detail fields as the Rust core.
- Check that the Perl interpreter can load the dependencies before you run the example or the gate:

```sh
perl -MFFI::Platypus=2.00 -MFFI::Platypus::Buffer -MTest2::V0 -e1
```

- If this reports `Can't locate FFI/Platypus/Buffer.pm`, check the module search path for that interpreter. For a local installation in `\$HOME/perl5`, set `PERL5LIB="\$HOME/perl5/lib/perl5\${PERL5LIB:+:\$PERL5LIB}"`; the gate sets this path itself. FFI::Platypus::Buffer is part of FFI::Platypus; no separate runtime dependency is needed.
- The gate runs these steps for every `.pm`, `.t`, `.pl` file and `Makefile.PL` under `perl/`: `perl -c` and `podchecker`; `perlcritic --profile perl/.perlcriticrc` (severity 3); `perltidy --profile=perl/.perltidyrc -st` with no change; and `prove -I perl/lib -r perl/t`, which replays the fixtures, runs the example and the examples of this page, and checks the dist.
- When FFI::Platypus 2.00 is unavailable, the gate skips compilation of files that import it, directly or through the binding or fixture replay helper, and skips `prove`. Compilation of independent files and POD checks still run. Test files also need Test2::V0 for compilation. Missing optional lint tools are reported as skipped.
- A lint exception needs a named policy and a reason, on one line:

```text
## no critic (Policy::Name) -- reason
```

- `perl/t/22-functions.t` runs every example block of this page, after the set-up block, and compares its output with the text block that follows it.

$footer
EOT
open my $o, '>:utf8', 'docs/perl.md' or die; print $o $page; close $o;
