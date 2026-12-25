package main;

use strict;
use warnings;

use Test2::V0;
use Carp       qw( croak );
use English    qw( -no_match_vars );
use FindBin    qw( $Bin );
use File::Spec qw();

use Math::RiceMath::CubicEos qw(
    ph_flash ps_flash critical_point critical_point_from
    phase_envelope phase_envelope_with_options full_phase_envelope
);

my $root = File::Spec->catdir( $Bin, File::Spec->updir, File::Spec->updir );
if ( !-e File::Spec->catfile( $root, '.git' ) ) {
    plan skip_all => 'repository checkout required';
}

# Read the reference data in place: the data rows of one file, without the header.
sub rows {
    my ($name) = @_;
    my $path = File::Spec->catfile( $root, 'tests', 'data', $name );
    open my $fh, '<', $path or croak "Cannot read $path: $OS_ERROR";
    chomp( my @all = <$fh> );
    my @lines = grep { !/\A\#/xms } @all;
    close $fh or croak "Cannot close $path: $OS_ERROR";
    shift @lines;
    return map { [ split /\t/xms, $_, -1 ] } @lines;
}

sub case {
    my ( $code, $family ) = @_;
    my $path = File::Spec->catfile( $root, 'tests', 'fixtures', 'cases.tsv' );
    open my $fh, '<', $path or croak "Cannot read $path: $OS_ERROR";
    my %f;
    while ( my $line = <$fh> ) {
        chomp $line;
        next if $line =~ /\A\#/xms;
        my ( $n, $field, $values ) = split /\t/xms, $line;
        next if $n ne $code;
        $f{$field} = $values eq q{-} ? [] : [ split /,/xms, $values ];
    }
    close $fh or croak "Cannot close $path: $OS_ERROR";
    my @comps;
    for my $k ( 0 .. $#{ $f{tc} } ) {
        push @comps, { tc => $f{tc}[$k], pc => $f{pc}[$k], omega => $f{omega}[$k] };
    }
    return ( { family => $family + 0, comps => \@comps, kij => $f{kij} // [] }, $f{x} );
}

sub close_to {
    my ( $got, $want, $relative, $absolute, $label ) = @_;
    $absolute //= 0;
    my $ok = abs( $got - $want ) <= $absolute + $relative * abs $want;
    ok( $ok, $label ) or diag("got $got, want $want");
    return;
}

sub check_flash {
    my $count = 0;
    for my $f ( rows('flash_energy.tsv') ) {
        my ( $mix, $z ) = case ( $f->[2], $f->[1] );
        my $n    = scalar @{$z};
        my @coef = map { ( 30.0 + 5.0 * $_, 0.01, 0.00001 ) } 0 .. $n - 1;
        my @ref  = map { ( 300.0, 1e5, 100.0 * $_, $_ + 0.0 ) } 0 .. $n - 1;
        my $t    = $f->[4];
        my $fn   = $f->[0] eq 'ps_flash' ? \&ps_flash : \&ph_flash;
        my $r    = $fn->( $mix, $z, \@coef, \@ref, $f->[5], $f->[6], 0.95 * $t, 1.05 * $t );
        close_to( $r->{t},        $t,       2e-8, 1e-8, "$f->[0] t" );
        close_to( $r->{v},        $f->[8],  2e-8, 1e-8, "$f->[0] v" );
        close_to( $r->{z_liquid}, $f->[9],  2e-8, 1e-8, "$f->[0] z_liquid" );
        close_to( $r->{z_vapor},  $f->[10], 2e-8, 1e-8, "$f->[0] z_vapor" );

        for my $pair ( [ x => 11 ], [ y => 12 ] ) {
            my @want = split /~/xms, $f->[ $pair->[1] ];
            for my $i ( 0 .. $#want ) {
                close_to( $r->{ $pair->[0] }[$i], $want[$i], 2e-8, 1e-8, "$f->[0] $pair->[0]" );
            }
        }
        $count++;
    }
    is( $count, 64, 'rows' );
    return;
}

sub check_critical {
    my $count = 0;
    for my $f ( rows('critical_replay.tsv') ) {
        my $full = $f->[0] eq 'full_phase_envelope' && $f->[1] eq '2' && $f->[2] eq '2';
        next if $f->[0] !~ /\Acritical_point(?:_from)?\z/xms && !$full;
        my ( $mix, $z ) = case ( $f->[2], $f->[1] );
        my @want = @{$f}[ 3 .. 5 ];
        my $c
            = $f->[0] eq 'critical_point' ? critical_point( $mix, $z )
            : $f->[0] eq 'critical_point_from'
            ? critical_point_from( $mix, $z, $want[0] * 1.01, $want[2] * 1.01 )
            : full_phase_envelope( $mix, $z, 250.0, 1.0 / 32.0, 400 )->{critical};
        close_to( $c->{t}, $want[0], 1e-5, 0, 'critical t' );
        close_to( $c->{p}, $want[1], 1e-5, 0, 'critical p' );
        close_to( $c->{v}, $want[2], 1e-5, 0, 'critical v' );
        $count++;
    }
    is( $count, 13, 'rows' );
    return;
}

sub check_envelope {
    my %groups;
    for my $f ( rows('envelope.tsv') ) {
        next if $f->[0] !~ /\Aphase_envelope/xms || $f->[4] ne '64';
        push @{ $groups{"$f->[0]|$f->[1]|$f->[3]"} }, $f;
    }
    my $eps = 2**-52;
    for my $key ( sort keys %groups ) {
        my ( $name, $family, $branch ) = split /\|/xms, $key;
        my ( $mix, $z ) = case ( '2', $family );
        my $r
            = $name eq 'phase_envelope'
            ? phase_envelope( $mix, $z, 180.0, 8 )
            : phase_envelope_with_options( $mix, $z, 180.0, $branch, 1.0 / 32.0, 8 );
        is( scalar @{ $r->{points} }, 8, "$key points" );
        my $n = scalar @{$z};
        for my $f ( @{ $groups{$key} } ) {
            my $i      = $f->[5];
            my @actual = (
                $r->{points}[$i]{t},
                $r->{points}[$i]{p},
                @{ $r->{incipient} }[ $i * $n .. ( $i + 1 ) * $n - 1 ]
            );
            for my $column ( 7, 8 ) {
                my @want = split /,/xms, $f->[$column];
                for my $k ( 0 .. $#want ) {
                    close_to( $actual[$k], $want[$k], 32768.0 * $eps, 0, "$key $i" );
                }
            }
        }
    }
    is( scalar keys %groups, 9, 'groups' );
    return;
}

sub check_invalid {
    my ( $mix, $z ) = case ( '2', '2' );
    my @coef  = ( 30.0, 0.01, 0.00001, 35.0, 0.01, 0.00001 );
    my @ref   = ( 300.0, 1e5, 0.0, 0.0, 300.0, 1e5, 100.0, 1.0 );
    my @calls = (
        sub { ph_flash( $mix, $z, \@coef, \@ref, 2e6, -4000.0, 400.0, 250.0 ) },
        sub { ps_flash( $mix, $z, \@coef, \@ref, -1.0, 0.0, 250.0, 400.0 ) },
        sub { critical_point( $mix, [1.0] ) },
        sub { critical_point_from( $mix, $z, -1.0, 1e-4 ) },
        sub { phase_envelope( $mix, $z, 180.0, 0 ) },
        sub { phase_envelope_with_options( $mix, $z, 180.0, 1, 0.0, 8 ) },
        sub { full_phase_envelope( $mix, $z, 250.0, 2.0, 400 ) },
    );
    for my $call (@calls) {
        my $survived = eval { $call->(); 1 };
        ok( !$survived,  'the call fails' );
        ok( $EVAL_ERROR, 'an error is set' );
    }
    ok( Math::RiceMath::CubicEos::omega_a(2) > 0, 'the process goes on' );
    return;
}

subtest 'PH and PS flash agree with flash_energy.tsv'                  => \&check_flash;
subtest 'critical point agrees with critical_replay.tsv'               => \&check_critical;
subtest 'phase envelope agrees with envelope.tsv'                      => \&check_envelope;
subtest 'invalid input throws the usual error and the process goes on' => \&check_invalid;

done_testing;

1;
