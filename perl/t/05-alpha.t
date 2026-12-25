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
    my @lines = grep { !/^\#/xms } <$fh>;
    close $fh or croak "Cannot close $name: $!";
    chomp @lines;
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

sub component {
    my ($text) = @_;
    my ( $tc, $pc, $omega ) = split /:/xms, $text;
    return { tc => $tc, pc => $pc, omega => $omega };
}

sub kij_matrix {
    my ( $size, $value ) = @_;
    my @kij;
    for my $i ( 0 .. $size - 1 ) {
        push @kij, map { $i == $_ ? 0 : $value } 0 .. $size - 1;
    }
    return \@kij;
}

# One entry for each operation of alpha.tsv; $r is the prepared row.
my %CALL = (
    alpha_derivs => sub {
        my ( $f, $r ) = @_;
        return $f->( @{ $r->{fp} }, $r->{comps}[0]{tc}, $r->{t}, [ 0, 0, 0 ] )->[ $r->{idx} ];
    },
    pure_a_derivs => sub {
        my ( $f, $r ) = @_;
        return $f->( $r->{fam}, @{ $r->{fp} }, $r->{comps}[0], $r->{t}, [ 0, 0, 0 ] )
            ->[ $r->{idx} ];
    },
    pressure_alpha => sub {
        my ( $f, $r ) = @_;
        return $f->( $r->{fam}, @{ $r->{fp} }, $r->{comps}[0], $r->{t}, $r->{arg} );
    },
    z_alpha => sub {
        my ( $f, $r ) = @_;
        return $f->( $r->{fam}, @{ $r->{fp} }, $r->{comps}[0], $r->{t}, $r->{arg}, $r->{phase} );
    },
    ln_phi_alpha => sub {
        my ( $f, $r ) = @_;
        return $f->(
            $r->{fam}, @{ $r->{fp} },
            $r->{comps}[0], $r->{t}, $r->{arg}, $r->{phase}, [ 0, 0 ]
        )->[0];
    },
    mixture_pressure_alpha => sub {
        my ( $f, $r ) = @_;
        return $f->( $r->{mix}, $r->{forms}, $r->{x}, $r->{t}, $r->{arg} );
    },
    mixture_z_alpha => sub {
        my ( $f, $r ) = @_;
        return $f->( $r->{mix}, $r->{forms}, $r->{x}, $r->{t}, $r->{arg}, $r->{phase} );
    },
    mixture_ln_phi_alpha => sub {
        my ( $f, $r ) = @_;
        return $f->(
            $r->{mix}, $r->{forms}, $r->{x}, $r->{t}, $r->{arg}, $r->{phase},
            [ (0) x ( scalar @{ $r->{comps} } + 1 ) ]
        )->[ $r->{idx} ];
    },
);

my %PLAIN = (
    alpha_derivs           => \&alpha_derivs,
    pure_a_derivs          => \&pure_a_derivs,
    pressure_alpha         => \&pressure_alpha,
    z_alpha                => \&z_alpha,
    ln_phi_alpha           => \&ln_phi_alpha,
    mixture_pressure_alpha => \&mixture_pressure_alpha,
    mixture_z_alpha        => \&mixture_z_alpha,
    mixture_ln_phi_alpha   => \&mixture_ln_phi_alpha,
);
my %SINGLE = (
    alpha_derivs           => \&alpha_derivs_f32,
    pure_a_derivs          => \&pure_a_derivs_f32,
    pressure_alpha         => \&pressure_alpha_f32,
    z_alpha                => \&z_alpha_f32,
    ln_phi_alpha           => \&ln_phi_alpha_f32,
    mixture_pressure_alpha => \&mixture_pressure_alpha_f32,
    mixture_z_alpha        => \&mixture_z_alpha_f32,
    mixture_ln_phi_alpha   => \&mixture_ln_phi_alpha_f32,
);

sub prepare_row {
    my ($c) = @_;
    my ( $op, $fam, $form, @par ) = @{$c}[ 0 .. 5 ];
    my @comps = map { component($_) } split /;/xms, $c->[6];
    my $size  = scalar @comps;
    my $kij   = $size > 1 ? kij_matrix( $size, $c->[8] ) : undef;
    my ( $t, $arg, $phase, $idx, $want ) = @{$c}[ 9 .. 13 ];
    my @fp = ( $FORM{$form}, @par );
    return {
        op    => $op,
        fam   => $FAMILY{$fam},
        fp    => \@fp,
        comps => \@comps,
        x     => [ split /;/xms, $c->[7] ],
        mix   => { family => $FAMILY{$fam}, comps => \@comps, kij => $kij },
        forms => [ map { ( $FORM{$form}, @par ) } @comps ],
        t     => $t,
        arg   => $arg,
        phase => $PHASE{$phase},
        idx   => $idx,
        want  => $want,
    };
}

# Given the mpmath rows of tests/data/alpha.tsv, when each function is called, then it agrees.
for my $f32 ( 0, 1 ) {
    my $sfx   = $f32 ? '_f32'   : q{};
    my $tol   = $f32 ? 2e-3     : 1e-9;
    my $table = $f32 ? \%SINGLE : \%PLAIN;
    my $n     = 0;
    my $bad   = 0;
    for my $c ( rows('alpha.tsv') ) {
        my $r   = prepare_row($c);
        my $got = $CALL{ $r->{op} }->( $table->{ $r->{op} }, $r );
        $bad++ if !close_to( $got, $r->{want}, $tol );
        $n++;
    }
    ok $n > 500, "alpha.tsv$sfx: $n rows replayed";
    is $bad, 0, "alpha.tsv$sfx: every row is inside the tolerance";
}

sub case_components {
    my ($case) = @_;
    return
        map { { tc => $case->{tc}[$_], pc => $case->{pc}[$_], omega => $case->{omega}[$_] } }
        0 .. $#{ $case->{tc} };
}

# Given the stable-flash rows, when pt_flash_stable runs, then v, Z and x, y agree to k eps.
sub check_flash {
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
        my $f32   = $c->[5] eq '32';
        my $k     = $c->[6];
        my $eps   = $f32 ? 2**-23 : 2**-52;
        my $case  = $case{ $c->[2] };
        my @comps = case_components($case);
        my $mix   = {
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
    return;
}

# Given invalid input, when called, then the error names the argument and no output changes.
sub check_invalid {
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
    return;
}

check_flash();
check_invalid();

done_testing;

1;
