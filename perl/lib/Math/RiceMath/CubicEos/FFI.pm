package Math::RiceMath::CubicEos::FFI;

use strict;
use warnings;
use Cwd            qw( abs_path );
use English        qw( -no_match_vars );
use File::Basename qw( dirname );
use File::Spec     ();
use FFI::Platypus 2.00;
use Math::RiceMath::CubicEos::Error;

our $VERSION = '0.1.1';

my $FFI;
my %TYPE = (
    f => ['sint32'],
    p => ['sint32'],
    c => ['opaque'],
    C => [ 'opaque', 'size_t' ],
    m => ['opaque'],
    v => [ 'opaque', 'size_t' ],
    w => [ 'opaque', 'size_t' ],
    o => ['opaque'],
    O => [ 'opaque', 'size_t' ],
    i => [],
);
my %RECORD = ( mp => 'MixParams', roots => 'Roots', flash => 'Flash' );

sub library_candidates {
    my $ext  = $OSNAME eq 'darwin' ? 'dylib' : 'so';
    my $root = abs_path( File::Spec->catdir( dirname(__FILE__), ('..') x 5 ) );
    my $built
        = File::Spec->catfile( $root, 'target', 'release', "libricemath_cubic_eos_capi.$ext" );
    return ( $ENV{RICEMATH_CUBIC_EOS_LIB}, $built );
}

sub ffi {
    return $FFI if $FFI;
    my ( $override, $built ) = library_candidates();
    my ($path) = grep { defined && -f } ( $override, $built );
    if ( !defined $path ) {
        Math::RiceMath::CubicEos::Error::LibraryNotFound->throw(
            kind_name => 'library_not_found',
            reason    => 'library not found: RICEMATH_CUBIC_EOS_LIB='
                . ( $override // '(unset)' )
                . " or $built",
        );
    }
    $FFI = FFI::Platypus->new( api => 2, lib => [$path] );
    return $FFI;
}

sub function {
    my ( $name, $kinds, $out, $is_f32 ) = @_;
    my $real  = $is_f32 ? 'float' : 'double';
    my @types = map { $_ eq 'r' ? $real : @{ $TYPE{$_} } } @{$kinds};
    my $class = __PACKAGE__;
    push @types,
          ( $out eq 'r' || $out eq 'pair' ) ? 'opaque'
        : $RECORD{$out}                     ? 'record(' . record_class( $out, $is_f32 ) . ')*'
        :                                     ();
    push @types, "record(${class}::Detail)*";
    return ffi()
        ->function( 'rm_cubiceos_' . $name . ( $is_f32 ? '_f32' : q{} ) => \@types => 'sint32' );
}

sub record_class {
    my ( $out, $is_f32 ) = @_;
    return __PACKAGE__ . "::$RECORD{$out}" . ( $is_f32 ? '32' : '64' );
}

sub kind_name {
    my ($code) = @_;
    return ffi()->function( rm_cubiceos_error_kind_name => ['sint32'] => 'string' )->call($code);
}

## no critic (Modules::ProhibitMultiplePackages) -- one record class per C struct
package Math::RiceMath::CubicEos::FFI::Detail;
use FFI::Platypus::Record;
record_layout_1(
    sint32        => 'code',
    uint32        => 'set',
    uint64        => 'expected',
    uint64        => 'found',
    uint64        => 'index',
    double        => 'expected_value',
    double        => 'found_value',
    'string(32)'  => 'field',
    'string(128)' => 'reason',
);

package Math::RiceMath::CubicEos::FFI::MixParams64;
use FFI::Platypus::Record;
record_layout_1( double => 'a', double => 'b', double => 'da_dt' );

package Math::RiceMath::CubicEos::FFI::MixParams32;
use FFI::Platypus::Record;
record_layout_1( float => 'a', float => 'b', float => 'da_dt' );

package Math::RiceMath::CubicEos::FFI::Roots64;
use FFI::Platypus::Record;
record_layout_1( uint64 => 'count', 'double[3]' => 'z' );

package Math::RiceMath::CubicEos::FFI::Roots32;
use FFI::Platypus::Record;
record_layout_1( uint64 => 'count', 'float[3]' => 'z', uint32 => 'pad' );

package Math::RiceMath::CubicEos::FFI::Flash64;
use FFI::Platypus::Record;
record_layout_1(
    double => 'v',
    double => 'z_liquid',
    double => 'z_vapor',
    sint32 => 'phase',
    uint32 => 'iterations'
);

package Math::RiceMath::CubicEos::FFI::Flash32;
use FFI::Platypus::Record;
record_layout_1(
    float  => 'v',
    float  => 'z_liquid',
    float  => 'z_vapor',
    sint32 => 'phase',
    uint32 => 'iterations'
);

1;

__END__

=head1 NAME

Math::RiceMath::CubicEos::FFI - Internal: the C library and its records

=head1 DESCRIPTION

Internal module. It finds the library (the path in C<RICEMATH_CUBIC_EOS_LIB>,
else C<target/release/libricemath_cubic_eos_capi.so>, or C<.dylib> on macOS,
under the repository root) and defines the records of the C structs. A missing
library throws C<Math::RiceMath::CubicEos::Error::LibraryNotFound>.

=cut
