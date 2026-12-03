use strict;
use warnings;

use Test2::V0;
use English    qw( -no_match_vars );
use File::Find qw( find );
use FindBin    qw( $Bin );
use Cwd        qw( abs_path );

my $dist = abs_path "$Bin/..";
chdir $dist or die "Cannot enter $dist: $OS_ERROR";

open my $manifest, '<', 'MANIFEST' or die "Cannot read MANIFEST: $OS_ERROR";
my @listed = sort map { chomp; $_ } <$manifest>;
close $manifest or die "Cannot close MANIFEST: $OS_ERROR";
my @files;
find(
    sub {
        return if !-f $_;
        my $path = $File::Find::name;
        $path =~ s{\A[.]/}{}xms;
        push @files, $path;
    },
    '.'
);
is \@listed, [ sort @files ], 'MANIFEST lists every dist file exactly once';
for my $file (@listed) {
    ok -f $file, "MANIFEST entry exists: $file";
}

require Math::RiceMath::CubicEos;
pass 'module loads';
open my $cargo, '<', '../Cargo.toml' or die "Cannot read Cargo.toml: $OS_ERROR";
my ($version) = map { /\Aversion\s*=\s*"([^"]+)"/xms ? $1 : () } <$cargo>;
close $cargo or die "Cannot close Cargo.toml: $OS_ERROR";
is $Math::RiceMath::CubicEos::VERSION,    $version, 'version matches Cargo.toml';
is \@Math::RiceMath::CubicEos::EXPORT_OK, [],       'no functions exported yet';

done_testing;
