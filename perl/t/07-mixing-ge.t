package main;

use strict;
use warnings;
use Test2::V0;
use Carp                     qw( croak );
use FindBin                  qw( $Bin );
use Math::RiceMath::CubicEos qw( ge_params ge_ln_phi kij_value mixture_check );

my $path = "$Bin/../../tests/data/mixing_ge.tsv";
plan skip_all => 'repository reference data required' if !-f $path;
my @pairs = (
    [   { tc => 190.564, pc => 4.5992e6, omega => 0.01142 },
        { tc => 425.125, pc => 3.796e6,  omega => 0.201 }
    ],
    [   { tc => 304.13, pc => 7.3773e6, omega => 0.22394 },
        { tc => 369.83, pc => 4.248e6,  omega => 0.1523 }
    ],
);
my $kij    = { a => [ 0, 0.03, 0.01, 0 ], b => [ 0, 1e-4, -5e-5, 0 ], c => [ 0, 2, -1, 0 ] };
my %method = ( vdw => 0, hv => 1, ws => 2 );

sub close_to {
    my ( $got, $want ) = @_;
    return abs( $got - $want ) <= 1e-9 * abs($want) + 1e-12;
}

# Given generated mixing data, when each rule runs, then values and fugacities agree.
open my $fh, '<', $path or croak "Cannot read reference data: $!";
my @lines = <$fh>;
close $fh or croak "Cannot close reference data: $!";
my $count = 0;
for my $line (@lines) {
    next if $line =~ /\A(?:\#|function)/xms;
    chomp $line;
    my ( $op, $family, $pair, $t, $p, $x1, $rule, @want ) = split /\t/xms, $line;
    my $x    = [ $x1, 1 - $x1 ];
    my $ge   = 8.31446261815324 * $t * 0.3 * $x1 * ( 1 - $x1 );
    my $lng  = [ 0.3 * ( 1 - $x1 )**2, 0.3 * $x1**2 ];
    my @args = ( $method{$rule}, $family, $pairs[$pair], $kij, $x, $t );
    is mixture_check( { family => $family, comps => $pairs[$pair] } ), undef,
        'mixture validation replay';
    is kij_value( 2, $kij, 0, 1, $t ), 0.03 + 1e-4 * $t + 2 / $t,
        'interaction value at reference temperature';

    if ( $op eq 'ln_phi_ge' ) {
        my $out = ge_ln_phi( @args, $p, 1, $ge, $lng, [ 0, 0 ] );
        ok !grep( { !close_to( $out->[$_], $want[$_] ) } 0 .. 1 ), 'fugacity replay';
    }
    else {
        my $out = ge_params( @args, $ge, $lng );
        ok close_to( $out->[0], $want[0] ) && close_to( $out->[1], $want[1] ), 'parameter replay';
    }
    $count++;
}
is $count, 288, 'all generated mixing rows replayed';

# Given caller matrices, when a pair is read, then the temperature formula is used.
is kij_value( 2, $kij, 0, 1, 300 ), 0.03 + 1e-4 * 300 + 2 / 300, 'asymmetric pair value';
is kij_value( 2, {},   0, 1, 300 ), 0,                           'empty matrices mean zero';
like dies { kij_value( 2, $kij, 2, 0, 300 ) }, qr/index|below/xms, 'index rejected';
like dies { kij_value( 2, { a => [ 0, 1 ], b => [0] }, 0, 1, 300 ) }, qr/length/xms,
    'unequal arrays rejected';

# Given component data, when checked, then success is empty and invalid data throws.
my $mix = { family => 2, comps => $pairs[0] };
is mixture_check($mix), undef, 'valid mixture';
like dies { mixture_check( { family => 2, comps => [] } ) }, qr/component|comps/xms,
    'empty mixture rejected';
like dies { ge_ln_phi( 0, 2, $pairs[0], $kij, [ 0.5, 0.5 ], 300, 1e6, 1, 0, [], [0] ) },
    qr/out|length/xms, 'short output rejected';

done_testing;
1;
