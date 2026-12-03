package Math::RiceMath::CubicEos;

use strict;
use warnings;
use Carp                  qw( croak );
use Exporter              qw( import );
use FFI::Platypus::Buffer qw( scalar_to_buffer );
use Math::RiceMath::CubicEos::Error;
use Math::RiceMath::CubicEos::FFI;

our $VERSION   = '0.1.0';
our @EXPORT_OK = ();

# Argument kinds: f family, p phase, r real, c component, m mixture, v vector,
# w work vector, i ignored (the C call has no such argument), o output vector,
# O output vector with the length. Results: r real, mp mix_params, roots, xy.
# Each line: name, kinds of the C arguments, names of the Perl arguments, result.
my @TABLE = (
    [ 'omega_a',            'f',         'family',                      'r' ],
    [ 'omega_b',            'f',         'family',                      'r' ],
    [ 'm_factor',           'f r',       'family omega',                'r' ],
    [ 'alpha',              'f r r',     'family omega tr',             'r' ],
    [ 'pure_a',             'f c r',     'family comp t',               'r' ],
    [ 'pure_da_dt',         'f c r',     'family comp t',               'r' ],
    [ 'pure_b',             'f c',       'family comp',                 'r' ],
    [ 'mixture_params',     'm v r w',   'mix x t work',                'mp' ],
    [ 'mixture_d2a_dt2',    'm v r w',   'mix x t work',                'r' ],
    [ 'rachford_rice',      'v v',       'z k',                         'r' ],
    [ 'phase_compositions', 'v v r o O', 'z k v x y',                   'xy' ],
    [ 'residual_enthalpy',  'm v r r r i', 'mix x t p z work',          'r' ],
    [ 'residual_entropy',   'm v r r r i', 'mix x t p z work',          'r' ],
    [ 'residual_gibbs',     'm v r r r i', 'mix x t p z work',          'r' ],
    [ 'z_roots',            'f r r',     'family a b',                  'roots' ],
    [ 'z_phase',            'f r r p',   'family a b phase',            'r' ],
    [ 'pressure',           'm v r r i', 'mix x t v work',              'r' ],
    [ 'translated_volume',  'v v r',     'x c v',                       'r' ],
    [ 'ln_phi_shift',       'r r r',     'c t p',                       'r' ],
);
my %NUMBER = ( expected => 1, found => 2, index => 4, expected_value => 8, found_value => 16 );

sub _ptr {
    my ( $call, $bytes ) = @_;
    push @{ $call->{keep} }, $bytes . ( "\0" x 8 );
    my ($ptr) = scalar_to_buffer $call->{keep}[-1];
    return $ptr;
}

sub _vector {
    my ( $call, $v ) = @_;
    return ( _ptr( $call, pack "$call->{fmt}*", @{$v} ), scalar @{$v} );
}

sub _out_vector {
    my ( $call, $v ) = @_;
    my $n   = scalar @{$v};
    my $ptr = _ptr( $call, "\0" x ( $n * $call->{size} ) );
    push @{ $call->{outs} }, [ $v, $#{ $call->{keep} } ];
    return ( $ptr, $n );
}

sub _component {
    my ( $call, $c ) = @_;
    return pack $call->{fmt} x 3, @{$c}{qw( tc pc omega )};
}

sub _mixture {
    my ( $call, $m ) = @_;
    my @comps = @{ $m->{comps} };
    my $kij   = $m->{kij} // [];
    my $cp    = _ptr( $call, join q{}, map { _component( $call, $_ ) } @comps );
    my $kp    = @{$kij} ? _ptr( $call, pack "$call->{fmt}*", @{$kij} ) : undef;
    return _ptr( $call, pack 'J J J J l x4', $cp, scalar @comps, $kp // 0, scalar @{$kij}, $m->{family} );
}

my %MARSHAL = (
    f => sub { my ( undef, $v ) = @_; return int $v },
    p => sub { my ( undef, $v ) = @_; return int $v },
    r => sub { my ( undef, $v ) = @_; return $v + 0 },
    c => sub { my ( $call, $v ) = @_; return _ptr( $call, _component( $call, $v ) ) },
    m => \&_mixture,
    v => \&_vector,
    w => \&_vector,
    i => sub { return },
    o => sub { my ( $call, $v ) = @_; my ($ptr) = _out_vector( $call, $v ); return $ptr },
    O => \&_out_vector,
);

sub _check {
    my ( $code, $d ) = @_;
    my $set   = $d->set;
    my %extra = map { ( $set & $NUMBER{$_} ) ? ( $_ => $d->$_ ) : () } keys %NUMBER;
    my $kind  = $code % 256;
    Math::RiceMath::CubicEos::Error->class_for_kind($kind)->throw(
        status    => $code,
        kind      => $kind,
        kind_name => Math::RiceMath::CubicEos::FFI::kind_name($code),
        field     => $d->field,
        reason    => $d->reason,
        position  => $code >= 256 ? int( $code / 256 ) - 1 : undef,
        set       => $set,
        %extra,
    );
    return;
}

sub _result {
    my ( $call, $out, $rec ) = @_;
    if ( $out eq 'r' ) { return unpack $call->{fmt}, $call->{keep}[ $call->{scalar} ] }
    if ( $out eq 'mp' ) { return { a => $rec->a, b => $rec->b, da_dt => $rec->da_dt } }
    if ( $out eq 'roots' ) {
        my $n = $rec->count;
        return { count => $n, z => [ @{ $rec->z }[ 0 .. $n - 1 ] ] };
    }
    for my $o ( @{ $call->{outs} } ) {
        @{ $o->[0] } = unpack "$call->{fmt}*", $call->{keep}[ $o->[1] ];
    }
    return { x => $call->{outs}[0][0], y => $call->{outs}[1][0] };
}

sub _new_out {
    my ( $call, $out, $is_f32 ) = @_;
    if ( $out eq 'r' ) {
        my $ptr = _ptr( $call, "\0" x $call->{size} );
        $call->{scalar} = $#{ $call->{keep} };
        return $ptr;
    }
    return if $out eq 'xy';
    return Math::RiceMath::CubicEos::FFI::record_class( $out, $is_f32 )->new;
}

sub _make {
    my ( $name, $kind_text, $out, $is_f32 ) = @_;
    my @kinds = split /\s+/xms, $kind_text;
    my $func;
    return sub {
        my @args = @_;
        croak "$name needs " . scalar(@kinds) . ' arguments' if @args != @kinds;
        $func //= Math::RiceMath::CubicEos::FFI::function( $name, \@kinds, $out, $is_f32 );
        my $call = { fmt => $is_f32 ? 'f' : 'd', size => $is_f32 ? 4 : 8, keep => [], outs => [] };
        my @c    = map { $MARSHAL{ $kinds[$_] }->( $call, $args[$_] ) } 0 .. $#kinds;
        my $rec  = _new_out( $call, $out, $is_f32 );
        my $d    = Math::RiceMath::CubicEos::FFI::Detail->new;
        my $code = $func->call( @c, ( defined $rec ? $rec : () ), $d );
        _check( $code, $d ) if $code;
        return _result( $call, $out, $rec );
    };
}

for my $row (@TABLE) {
    my ( $name, $kinds, undef, $out ) = @{$row};
    for my $is_f32 ( 0, 1 ) {
        my $public = $name . ( $is_f32 ? '_f32' : q{} );
        no strict 'refs';    ## no critic (TestingAndDebugging::ProhibitNoStrict) -- the subs are made from one table
        *{$public} = _make( $name, $kinds, $out, $is_f32 );
        push @EXPORT_OK, $public;
    }
}

1;

__END__

=head1 NAME

Math::RiceMath::CubicEos - Cubic equations of state through the RiceMath C library

=head1 SYNOPSIS

    use Math::RiceMath::CubicEos qw( alpha z_roots );
    my $alpha = alpha( 2, 0.1, 0.9 );
    my $roots = z_roots( 2, 0.5, 0.02 );    # { count => 3, z => [...] }

=head1 DESCRIPTION

This distribution is a Perl binding to the RiceMath cubic equation of state C
library using FFI::Platypus 2.x. Each function has an C<_f32> twin that uses
single precision. A family is 0 (van der Waals), 1 (SRK), 2 (PR) or 3 (PR78).
A component is a hash ref C<{ tc, pc, omega }>. A mixture is a hash ref
C<{ family, comps, kij }> with C<kij> a flat row-major array ref or undef. A
vector is an array ref. A result struct is a hash ref. C<work> and the C<x>
and C<y> of C<phase_compositions> are array refs: C<work> needs 3 entries per
component, and C<x> and C<y> are filled in place. The residual and pressure
functions accept C<work> and ignore it.

=head1 FUNCTIONS

=head2 omega_a, omega_a_f32

C<omega_a($family)>: the constant Omega_a.

=head2 omega_b, omega_b_f32

C<omega_b($family)>: the constant Omega_b.

=head2 m_factor, m_factor_f32

C<m_factor($family, $omega)>: the alpha root factor.

=head2 alpha, alpha_f32

C<alpha($family, $omega, $tr)>: the alpha function.

=head2 pure_a, pure_a_f32

C<pure_a($family, $comp, $t)>: the attraction parameter a in Pa m^6/mol^2.

=head2 pure_da_dt, pure_da_dt_f32

C<pure_da_dt($family, $comp, $t)>: the derivative of a with temperature.

=head2 pure_b, pure_b_f32

C<pure_b($family, $comp)>: the covolume b in m^3/mol.

=head2 mixture_params, mixture_params_f32

C<mixture_params($mix, $x, $t, $work)>: the hash ref C<{ a, b, da_dt }>.

=head2 mixture_d2a_dt2, mixture_d2a_dt2_f32

C<mixture_d2a_dt2($mix, $x, $t, $work)>: the second derivative of a.

=head2 rachford_rice, rachford_rice_f32

C<rachford_rice($z, $k)>: the vapor fraction.

=head2 phase_compositions, phase_compositions_f32

C<phase_compositions($z, $k, $v, $x, $y)>: the hash ref C<{ x, y }> of phase compositions.

=head2 residual_enthalpy, residual_enthalpy_f32

C<residual_enthalpy($mix, $x, $t, $p, $z, $work)>: J/mol.

=head2 residual_entropy, residual_entropy_f32

C<residual_entropy($mix, $x, $t, $p, $z, $work)>: J/(mol K).

=head2 residual_gibbs, residual_gibbs_f32

C<residual_gibbs($mix, $x, $t, $p, $z, $work)>: J/mol.

=head2 z_roots, z_roots_f32

C<z_roots($family, $a, $b)>: the hash ref C<{ count, z }> of the real roots.

=head2 z_phase, z_phase_f32

C<z_phase($family, $a, $b, $phase)>: the root of a phase (0 liquid, 1 vapor, 2 stable).

=head2 pressure, pressure_f32

C<pressure($mix, $x, $t, $v, $work)>: Pa.

=head2 translated_volume, translated_volume_f32

C<translated_volume($x, $c, $v)>: the shifted volume in m^3/mol.

=head2 ln_phi_shift, ln_phi_shift_f32

C<ln_phi_shift($c, $t, $p)>: the volume shift term of ln phi.

=head1 ERRORS

A non-zero code of the C library throws an object of a subclass of
L<Math::RiceMath::CubicEos::Error>, with the status, kind, kind name, field,
reason, position and the number fields of the C detail. A missing library
throws C<Math::RiceMath::CubicEos::Error::LibraryNotFound>.

=head1 LICENSE

MIT OR Apache-2.0. You may use this distribution under either license.

=cut
