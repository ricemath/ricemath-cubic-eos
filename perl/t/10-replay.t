package main;

use strict;
use warnings;

use Test2::V0;
use FindBin qw( $Bin );
use lib "$Bin/lib";
use Replay;

my $path = $ENV{RICEMATH_CUBIC_EOS_RESULTS};
die "RICEMATH_CUBIC_EOS_RESULTS must name the Rust fixture results file\n"+    if !defined $path || !length $path;

# Given the Rust results, every row must preserve status, bits, and detail field.
my $report = Replay::replay($path);
note $_ for @{ $report->{differences} };
note "Perl replay: $report->{count} rows, $report->{errors} error rows, "
    . "$report->{mismatches} differences";
is $report->{mismatches}, 0, 'every R line has equal status, bits, and detail field';

# Given END, the row count and coverage must include every public precision.
is $report->{count}, $report->{end}, 'R count equals END';
is [ sort keys %{ $report->{seen} } ], [ sort @Math::RiceMath::CubicEos::EXPORT_OK ],
    'every public function has a row';
done_testing;

1;
