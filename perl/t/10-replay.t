package main;

use strict;
use warnings;

use Test2::V0;
use Carp       qw( croak );
use English    qw( -no_match_vars );
use File::Temp qw( tempfile );
use FindBin    qw( $Bin );
use lib "$Bin/lib";
use Replay;

my $path = $ENV{RICEMATH_CUBIC_EOS_RESULTS};
die "RICEMATH_CUBIC_EOS_RESULTS must name the Rust fixture results file\n"
    if !defined $path || !length $path;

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

# Given malformed framing, the reader must reject missing or repeated END rows.
sub framed {
    my ($text) = @_;
    my ( $fh, $sample ) = tempfile( UNLINK => 1 );
    print {$fh} $text or croak "Cannot write replay sample: $OS_ERROR";
    close $fh         or croak "Cannot close replay sample: $OS_ERROR";
    return Replay::replay($sample);
}
like dies { framed(q{}) },              qr/Missing\sEND/xms,         'reject missing END';
like dies { framed("END 0\nEND 0\n") }, qr/Row\safter\sEND/xms,      'reject repeated END';
like dies { framed("END 0\nR\n") },     qr/Row\safter\sEND/xms,      'reject row after END';
like dies { framed("R\n") },            qr/eight\sR\sfields/xms,     'reject short row';
like dies { Replay::from_bits('bad') }, qr/Invalid\sfloat\sbits/xms, 'reject malformed bits';
done_testing;

1;
