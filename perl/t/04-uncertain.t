package main;

use strict;
use warnings;

use Test2::V0;
use Carp    qw( croak );
use Cwd     qw( abs_path );
use FindBin qw( $Bin );

use Math::RiceMath::CubicEos      qw( m_factor alpha pure_a pure_b wilson_k );
use Math::RiceMath::CubicEos::FFI ();

my $root = abs_path "$Bin/../..";
my $have = eval { Math::RiceMath::CubicEos::FFI::find_library(); 1 };

sub measured { my ( $v, $s ) = @_; return { value => $v, std_dev => $s } }

sub measured_comp {
    my ( $tc, $pc, $omega ) = @_;
    return { tc => measured( $tc, 0 ), pc => measured( $pc, 0 ), omega => measured( $omega, 0 ) };
}

# Given invalid inputs, the Perl layer rejects them before any library call.
{
    my $err = dies { m_factor( 2, measured( 0.2, -1 ) ) };
    like "$err", qr/bad_std_dev.*std_dev/xms, 'a negative deviation names std_dev';
    for my $bad ( 9**9**9, -9**9**9, 9**9**9 - 9**9**9 ) {
        ok dies { m_factor( 2, measured( 0.2, $bad ) ) }, 'a non-finite deviation dies';
    }
    my $object = bless {}, 'RiceMath::Uncertain';
    $err = dies { m_factor( 2, $object ) };
    like "$err", qr/correlations/xms, 'an Uncertain object reports the correlation loss';
    $err = dies { pure_a( 2, $object, 300 ) };
    like "$err", qr/correlations/xms, 'a component object reports the correlation loss';
}

SKIP: {
    skip 'C library not found', 9 if !$have;
    my $comp = { tc => 190.0, pc => 4.0e6, omega => 0.1 };

    # Given plain numbers, the plain path returns a number; zero deviations give its bits.
    my $plain = pure_a( 2, $comp, 150 );
    ok !ref $plain, 'a plain call returns a number';
    my $zero = pure_a( 2, measured_comp( 190.0, 4.0e6, 0.1 ), 150 );
    is pack( 'd', $zero->{value} ), pack( 'd', $plain ), 'nominal bits equal the plain result';
    is $zero->{std_dev},            0,                   'exact inputs give zero deviation';

    # Given independent inputs, the variance is the sum of squared gradient-weighted deviations.
    my @sd = ( 1.5, 1e4, 0.01, 0.5 );
    my $r  = pure_a(
        2,
        {   tc    => measured( 190.0, $sd[0] ),
            pc    => measured( 4.0e6, $sd[1] ),
            omega => measured( 0.1,   $sd[2] )
        },
        measured( 150, $sd[3] )
    );
    my $var = 0;
    $var += ( $r->{gradient}[$_] * $sd[$_] )**2 for 0 .. 3;
    ok abs( sqrt($var) - $r->{std_dev} ) <= 1e-9 * $r->{std_dev}, 'independent propagation';

    # Given the reference file, value and gradient agree.
    my $checked  = 0;
    my $ref_path = "$root/tests/data/uncertain_reference.tsv";
    my $ref_text = q{};
    if ( -e $ref_path ) {
        $ref_text = do {
            open my $fh, '<', $ref_path or croak "cannot open reference: $!";
            local $/ = undef;
            my $text = <$fh>;
            close $fh or croak "close failed: $!";
            $text;
        };
    }
    for my $line ( split /\n/xms, $ref_text ) {
        my ( $fn, $family, undef, undef, $inputs, undef, $value, $grad ) = split /\t/xms, $line;
        next if !defined $inputs || $fn !~ /\A(?:pure_b|wilson_k)\z/xms;
        my @v = split /,/xms, $inputs;
        my $c = measured_comp( @v[ 0 .. 2 ] );
        my $out
            = $fn eq 'pure_b'
            ? pure_b( $family, $c )
            : wilson_k( $c, measured( $v[3], 0 ), measured( $v[4], 0 ) );
        ok abs( $out->{value} - $value ) <= 1e-9 * abs $value, "$fn value";
        my @g = split /,/xms, $grad;
        for my $i ( 0 .. $#g ) {
            ok abs( $out->{gradient}[$i] - $g[$i] ) <= 1e-6 * ( abs( $g[$i] ) + 1e-30 ),
                "$fn gradient $i";
        }
        $checked++;
    }
    ok $checked || !-e $ref_path, 'reference rows were checked';

    # Given a nominal input within two deviations of its limit, the full result comes with carp.
    my @warned;
    {
        local $SIG{__WARN__} = sub { push @warned, @_ };
        my $a = alpha( 2, measured( 0.2, 0.01 ), measured( 0.9, 0.6 ) );
        ok defined $a->{value}, 'full result';
    }
    like $warned[0], qr/near_limit.*tr/xms, 'carp names near_limit and tr';

    # Given a corner of the PR78 switch, the deviation is the full-side deviation plus the step.
    {
        local $SIG{__WARN__} = sub { };
        my $c = m_factor( 3, measured( 0.491, 0.5 ) );
        ok abs( abs( $c->{gradient}[0] ) * 0.5 - $c->{std_dev} ) <= 1e-12 * $c->{std_dev},
            'corner scaling';
    }

    # Given a jump, the call has no available output and dies.
    like dies { m_factor( 3, measured( 0.491, 0.01 ) ) }, qr/unavailable/xms, 'jump raises';
}

done_testing;

1;
