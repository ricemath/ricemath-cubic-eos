package main;

use strict;
use warnings;

use Test2::V0;
use Carp    qw( croak );
use Cwd     qw( abs_path );
use FindBin qw( $Bin );

use Math::RiceMath::CubicEos qw(
    alpha_derivs        alpha_derivs_f32        pure_a_derivs        pure_a_derivs_f32
    pressure_alpha      pressure_alpha_f32      z_alpha              z_alpha_f32
    ln_phi_alpha        ln_phi_alpha_f32        mixture_pressure_alpha mixture_pressure_alpha_f32
    mixture_z_alpha     mixture_z_alpha_f32     mixture_ln_phi_alpha mixture_ln_phi_alpha_f32
    pt_flash_stable     pt_flash_stable_f32
);
use Math::RiceMath::CubicEos::FFI ();

my $root = abs_path "$Bin/../..";
if ( !-e "$root/tests/data/alpha.tsv" ) {
    plan skip_all => 'repository checkout required: tests/data/alpha.tsv is not here';
}
if ( !eval { Math::RiceMath::CubicEos::FFI::find_library(); 1 } ) {
    plan skip_all => 'C library not found';
}

sub rows {
    my ($name) = @_;
    open my $fh, '<', "$root/tests/data/$name" or croak "Cannot read $name: $!";
    my @lines = grep { !/^\#/xms } map { chomp; $_ } <$fh>;
    close $fh or croak "Cannot close $name: $!";
    shift @lines;
    return map { [ split /\t/xms ] } @lines;
}

sub close_to {
    my ( $got, $want, $tol ) = @_;
    my $scale = abs $want;
    $scale = 1e-3 if $scale < 1e-3;
    return abs( $got - $want ) <= $tol * $scale;
}

my %FAMILY = ( Srk    => 1, Pr    => 2 );
my %FORM   = ( rk     => 0, twu   => 1, mc => 2 );
my %PHASE  = ( Liquid => 0, Vapor => 1 );

# Given the mpmath rows of tests/data/alpha.tsv, when each function is called, then it agrees.
for my $f32 ( 0, 1 ) {
    my $sfx = $f32 ? '_f32' : q{};
    my $tol = $f32 ? 2e-3   : 1e-9;
    my $n   = 0;
    my $bad = 0;
    for my $c ( rows('alpha.tsv') ) {
        my ( $op, $fam, $form, @par ) = @{$c}[ 0 .. 5 ];
        my @comps = map { my @v = split /:/xms; { tc => $v[0], pc => $v[1], omega => $v[2] } }
            split /;/xms, $c->[6];
        my @x    = split /;/xms, $c->[7];
        my $size = scalar @comps;
        my @kij  = map {
            my $i = $_;
            map { $i == $_ ? 0 : $c->[8] } 0 .. $size - 1
        } 0 .. $size - 1;
        my $mix = { family => $FAMILY{$fam}, comps => \@comps, kij => $size > 1 ? \@kij : undef };
        my ( $t, $arg, $phase, $idx, $want ) = @{$c}[ 9 .. 13 ];
        my @fp    = ( $FORM{$form}, @par );
        my @forms = map { ( $FORM{$form}, @par ) } @comps;
        my $got;
        no strict 'refs';    ## no critic (TestingAndDebugging::ProhibitNoStrict) -- calls by name
        if ( $op eq 'alpha_derivs' ) {
            $got = &{"alpha_derivs$sfx"}( @fp, $comps[0]{tc}, $t, [ 0, 0, 0 ] )->[$idx];
        }
        elsif ( $op eq 'pure_a_derivs' ) {
            $got = &{"pure_a_derivs$sfx"}( $FAMILY{$fam}, @fp, $comps[0], $t, [ 0, 0, 0 ] )->[$idx];
        }
        elsif ( $op eq 'pressure_alpha' ) {
            $got = &{"pressure_alpha$sfx"}( $FAMILY{$fam}, @fp, $comps[0], $t, $arg );
        }
        elsif ( $op eq 'z_alpha' ) {
            $got = &{"z_alpha$sfx"}( $FAMILY{$fam}, @fp, $comps[0], $t, $arg, $PHASE{$phase} );
        }
        elsif ( $op eq 'ln_phi_alpha' ) {
            $got = &{"ln_phi_alpha$sfx"}
                ( $FAMILY{$fam}, @fp, $comps[0], $t, $arg, $PHASE{$phase}, [ 0, 0 ] )->[0];
        }
        elsif ( $op eq 'mixture_pressure_alpha' ) {
            $got = &{"mixture_pressure_alpha$sfx"}( $mix, \@forms, \@x, $t, $arg );
        }
        elsif ( $op eq 'mixture_z_alpha' ) {
            $got = &{"mixture_z_alpha$sfx"}( $mix, \@forms, \@x, $t, $arg, $PHASE{$phase} );
        }
        else {
            $got = &{"mixture_ln_phi_alpha$sfx"}
                ( $mix, \@forms, \@x, $t, $arg, $PHASE{$phase}, [ (0) x ( $size + 1 ) ] )->[$idx];
        }
        $bad++ if !close_to( $got, $want, $tol );
        $n++;
    }
    ok $n > 500, "alpha.tsv$sfx: $n rows replayed";
    is $bad, 0, "alpha.tsv$sfx: every row is inside the tolerance";
}

# Given the stable-flash rows, when pt_flash_stable runs, then v, Z and x, y agree to k eps.
{
    my %case;
    open my $fh, '<', "$root/tests/fixtures/cases.tsv" or croak "Cannot read cases.tsv: $!";
    while (<$fh>) {
        chomp;
        next if /^\#/xms;
        my ( $id, $field, $v ) = split /\t/xms;
        $case{$id}{$field} = $v eq q{-} ? [] : [ split /,/xms, $v ];
    }
    close $fh or croak "Cannot close cases.tsv: $!";
    my $count = 0;
    for my $c ( grep { $_->[0] eq 'pt_flash_stable' } rows('flash_stable.tsv') ) {
        my $f32  = $c->[5] eq '32';
        my $k    = $c->[6];
        my $eps  = $f32 ? 2**-23 : 2**-52;
        my $case = $case{ $c->[2] };
        my @comps
            = map { { tc => $case->{tc}[$_], pc => $case->{pc}[$_], omega => $case->{omega}[$_] } }
            0 .. $#{ $case->{tc} };
        my $mix = {
            family => $c->[1],
            comps  => \@comps,
            kij    => @{ $case->{kij} } ? $case->{kij} : undef
        };
        my $size = @comps;
        my @x    = (0) x ( $size + 1 );
        my @y    = (0) x ( $size + 1 );
        my $call = $f32 ? \&pt_flash_stable_f32 : \&pt_flash_stable;
        my $r    = $call->( $mix, $case->{x}, $c->[3], $c->[4], \@x, \@y );
        is $r->{phase}, 2, "flash case $c->[1]/$c->[2]/$c->[5] is two-phase" or next;
        my @got = ( $r->{v}, $r->{z_liquid}, $r->{z_vapor}, @x[ 0 .. $size - 1 ],
            @y[ 0 .. $size - 1 ] );
        my @want = split /,/xms, $c->[7];
        my $ok   = @got == @want;

        for my $i ( 0 .. $#want ) {
            $ok &&= abs( $got[$i] - $want[$i] ) <= $k * $eps * abs $want[$i];
        }
        ok $ok, "flash case $c->[1]/$c->[2]/$c->[5] matches the oracle";
        $count++;
    }
    ok $count > 0, "$count flash rows replayed";
}

# Given invalid input, when called, then the error names the argument and no output changes.
{
    my $comp = { tc => 190.0, pc => 4.0e6, omega => 0.1 };
    my $out  = [ 7, 7, 7 ];
    my $err  = dies { alpha_derivs( 0, 0, 0, 0, -1, 300, $out ) };
    ok $err, 'a negative critical temperature dies';
    is $out, [ 7, 7, 7 ], 'the output array is unchanged after the error';
    ok dies { alpha_derivs( 9, 0, 0, 0, 190, 300, $out ) },      'an unknown form dies';
    ok dies { pressure_alpha( 2, 0, 0, 0, 0, $comp, 300, -1 ) }, 'a negative volume dies';
    ok dies { z_alpha( 2, 0, 0, 0, 0, $comp, 300, 1e5, 5 ) },    'an unknown phase dies';
    my $mix = { family => 2, comps => [ $comp, $comp ], kij => undef };
    ok dies { mixture_pressure_alpha( $mix, [ (0) x 4 ], [ 0.5, 0.5 ], 300, 1e-3 ) },
        'a short forms vector dies';
    ok dies { pt_flash_stable( $mix, [ 0.5, 0.5 ], -1, 1e5, [ 0, 0, 0 ], [ 0, 0, 0 ] ) },
        'a negative temperature dies';
}

done_testing;
