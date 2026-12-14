package main;

use strict;
use warnings;

use Test2::V0;
use version 0.77                  ();
use Math::RiceMath::CubicEos      qw( omega_a omega_b );
use Math::RiceMath::CubicEos::FFI ();

# Given a strict version, version::is_strict is true.
ok version::is_strict($Math::RiceMath::CubicEos::VERSION), 'the version is strict';

# Given each platform, the file names follow the platform.
is [ Math::RiceMath::CubicEos::FFI::library_names('MSWin32') ],
    [ 'ricemath_cubic_eos_capi.dll', 'libricemath_cubic_eos_capi.dll' ], 'Windows names';
is [ Math::RiceMath::CubicEos::FFI::library_names('darwin') ],
    ['libricemath_cubic_eos_capi.dylib'], 'macOS name';
is [ Math::RiceMath::CubicEos::FFI::library_names('linux') ],
    ['libricemath_cubic_eos_capi.so'], 'Linux name';

# Given a missing path in RICEMATH_CUBICEOS_LIB, the loader throws at once.
{
    local $ENV{RICEMATH_CUBICEOS_LIB} = '/nonexistent/ricemath/lib.so';
    my $err = dies { Math::RiceMath::CubicEos::FFI::find_library() };
    ok $err, 'a missing override path dies';
    my $text = "$err";
    like $text, qr/RICEMATH_CUBICEOS_LIB/xms, 'the message names the variable';
    like $text, qr{https://github[.]com/ricemath/ricemath-cubic-eos/releases}xms,
        'the message names the release page';
    isa_ok $err, ['Math::RiceMath::CubicEos::Error::LibraryNotFound'];
}

# Given a found library, the core functions answer.
SKIP: {
    my $path = eval { Math::RiceMath::CubicEos::FFI::find_library() };
    if ( !defined $path ) {
        diag 'No native library found: the live FFI calls are skipped.';
        skip 'native library not installed', 2;
    }
    my $a = omega_a(2);
    my $b = omega_b(2);
    ok $a > 0 && $a < 1, 'omega_a is a fraction';
    ok $b > 0 && $b < 1, 'omega_b is a fraction';
}

done_testing;

1;
