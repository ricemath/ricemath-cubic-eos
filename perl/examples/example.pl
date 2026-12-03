package main;

use strict;
use warnings;

use English      qw( -no_match_vars );
use Scalar::Util qw( blessed );

use Math::RiceMath::CubicEos qw( omega_a omega_b m_factor alpha rachford_rice pure_b );

printf "omega_a PR: %.4f\n", omega_a(2);
printf "omega_b PR: %.4f\n", omega_b(2);
printf "m_factor PR, omega 0: %.4f\n", m_factor( 2, 0.0 );
printf "alpha PR, omega 0, tr 4: %.4f\n", alpha( 2, 0.0, 4.0 );
printf "rachford_rice: %.4f\n", rachford_rice( [ 0.5, 0.5 ], [ 2.0, 0.5 ] );
printf "pure_b PR: %.3e\n", pure_b( 2, { tc => 190.0, pc => 4.0e6, omega => 0.1 } );

# A negative reduced temperature is not valid input.
my $error;
if ( !eval { alpha( 2, 0.1, -1.0 ); 1 } ) {
    $error = $EVAL_ERROR;
}
if ( blessed $error && $error->isa('Math::RiceMath::CubicEos::Error') ) {
    printf "caught %s: %s, field %s\n", ref $error, $error->kind_name, $error->field;
}
else {
    print "no error\n";
}
