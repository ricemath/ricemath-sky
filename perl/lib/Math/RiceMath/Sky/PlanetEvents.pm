package Math::RiceMath::Sky::PlanetEvents;

use strict;
use warnings;

use Carp qw(croak);
use Exporter 'import';
use Math::RiceMath::Sky      ();
use Math::RiceMath::Sky::FFI qw(ffi record_class);

our $VERSION   = 'v0.1.1';
our @EXPORT_OK = qw(next_apsis_kepler next_apsis_search planet_transit_search);

# Size of rm_sky_transit (two int32, six doubles) and of rm_sky_apsis_event (two doubles).
my $TRANSIT_SIZE = 56;
my $APSIS_SIZE   = 16;
my @TRANSIT_KEYS = qw(has_transit has_interior exterior_ingress interior_ingress greatest
    interior_egress exterior_egress min_separation);

# Writes packed bytes to a C pointer.
my $store = sub {
    my ( $out, $packed ) = @_;
    require FFI::Platypus::Memory;
    require FFI::Platypus::Buffer;
    my ( $ptr, $size ) = FFI::Platypus::Buffer::scalar_to_buffer($packed);
    FFI::Platypus::Memory::memcpy( $out, $ptr, $size );
    return;
};

# A Perl code ref as a C callback that returns $count numbers. A die is kept and thrown again
# after the C call.
my $closure = sub {
    my ( $name, $code_ref, $count, $saved ) = @_;
    croak "$name must be a code ref" if ref $code_ref ne 'CODE';
    return ffi()->closure(
        sub {
            my ( undef, $jd_tt, $out ) = @_;
            return 1 if defined ${$saved};
            my @state;
            if ( !eval { @state = $code_ref->($jd_tt); 1 } ) {
                ${$saved} = $@;
                return 1;
            }
            return 1 if @state != $count || grep { !defined } @state;
            $store->( $out, pack "d$count", @state );
            return 0;
        }
    );
};

# Calls a C function whose result is a struct of $size bytes, and gives the bytes.
my $call = sub {
    my ( $c_name, $types, $args, $size, $saved ) = @_;
    my $function = ffi()->function( $c_name => [ @{$types}, 'opaque', 'rec_Detail*' ] => 'int' );
    require FFI::Platypus::Buffer;
    my $buffer = "\0" x $size;
    my ($ptr)  = FFI::Platypus::Buffer::scalar_to_buffer($buffer);
    my $detail = record_class('Detail')->new;
    my $code   = $function->( @{$args}, $ptr, $detail );
    die ${$saved}    ## no critic (ErrorHandling::RequireCarping) -- preserve callback exception

        if defined ${$saved};
    if ( $code != 0 ) {
        Math::RiceMath::Sky::_throw_args($detail);    ## no critic (Subroutines::ProtectPrivateSubs) -- same distribution
    }
    return $buffer;
};

my $apsis_result = sub {
    my ($buffer) = @_;
    my ( $jd_tt, $distance ) = unpack 'd2', $buffer;
    return { jd_tt => $jd_tt, distance => $distance };
};

sub next_apsis_kepler {
    my @args = @_;
    croak 'next_apsis_kepler: expected 7 arguments' if @args != 7;
    my $saved;
    my @types = ( 'double', 'sint32', ('double') x 5 );
    return $apsis_result->(
        $call->( 'rm_sky_next_apsis_kepler', \@types, \@args, $APSIS_SIZE, \$saved ) );
}

sub next_apsis_search {
    my @args = @_;
    croak 'next_apsis_search: expected 4 arguments' if @args != 4;
    my $saved;
    my $distance = $closure->( 'distance', pop @args, 1, \$saved );
    my @types    = ( 'double', 'sint32', 'double', 'body_fn', 'opaque' );
    my $buffer   = $call->(
        'rm_sky_next_apsis_search', \@types, [ @args, $distance, undef ],
        $APSIS_SIZE, \$saved
    );
    return $apsis_result->($buffer);
}

sub planet_transit_search {
    my @args = @_;
    croak 'planet_transit_search: expected 6 arguments' if @args != 6;
    my $saved;
    my $planet = $closure->( 'planet', pop @args, 3, \$saved );
    my $sun    = $closure->( 'sun',    pop @args, 3, \$saved );
    my @types  = ( ('double') x 4, 'body_fn', 'body_fn', 'opaque' );
    my $buffer = $call->(
        'rm_sky_planet_transit_search',
        \@types,       [ @args, $sun, $planet, undef ],
        $TRANSIT_SIZE, \$saved
    );
    my %result;
    @result{@TRANSIT_KEYS} = unpack 'l2 d6', $buffer;
    return \%result;
}

1;

__END__

=head1 NAME

Math::RiceMath::Sky::PlanetEvents - planet apsides and planetary transits

=head1 SYNOPSIS

    use Math::RiceMath::Sky::PlanetEvents qw(next_apsis_kepler);
    my $far = next_apsis_kepler( 2451545.0, 1, 2451545.0, 0.0, 0.06, 2.0, 0.5 );
    printf "%.3f %.1f au\n", $far->{jd_tt}, $far->{distance};

=head1 DESCRIPTION

Perihelion, aphelion and transits of a planet across the Sun, through the C library. There is
no planet theory: the caller gives the orbit or the positions. Times are TT Julian days within
365250 days of J2000.0, angles are radians, distances are au. A bad input throws
C<Math::RiceMath::Sky::Error::InvalidInput>; a search can also throw C<NoValue> or
C<NoConvergence>. An exception of a code ref passes unchanged. A code ref that returns the
wrong number of values gives C<InvalidInput> for C<callback>. Nothing is exported by default.

=head1 FUNCTIONS

=head2 next_apsis_kepler

C<next_apsis_kepler( $jd_tt, $apsis, $epoch_jd_tt, $mean_anomaly, $mean_motion,
$semi_major_axis, $eccentricity )> gives the first apsis at or after C<jd_tt> (TT Julian day,
within 365250 days of J2000.0) of a two-body orbit. C<apsis> is 0 for perihelion and 1 for aphelion. C<mean_anomaly> is in
radians at C<epoch_jd_tt>, C<mean_motion> in radians per day (above 0), C<semi_major_axis> in
au (above 0), C<eccentricity> from 0 to below 1. Returns a hash reference with C<jd_tt>
(TT Julian day) and C<distance> (au).

Example:

    my $e = next_apsis_kepler( 2451545.0, 0, 2451545.0, 1.0, 0.0172, 1.0, 0.0167 );

=head2 next_apsis_search

C<next_apsis_search( $jd_tt, $apsis, $step_days, \&distance )> gives the first apsis at or
after C<jd_tt> (TT Julian day) as the extremum of a distance. C<apsis> is 0 for perihelion and
1 for aphelion. C<step_days> is in days, above 0 and at most 10000. C<distance> gets a TT
Julian day and returns the distance from the Sun in au. Returns a hash reference with C<jd_tt>
and C<distance> (au).

Example:

    my $e = next_apsis_search( 2451545.0, 0, 5.0, sub { 1 + 0.001 * ( $_[0] - 2451575 )**2 } );

=head2 planet_transit_search

C<planet_transit_search( $jd_tt_start, $jd_tt_end, $sun_radius_km, $planet_radius_km, \&sun,
\&planet )> searches a window of at most 30 days (TT Julian days) for a geocentric transit.
The radii are in km, above 0. C<sun> and C<planet> get a TT Julian day and return
C<(right_ascension, declination, distance)> in radians, radians and au; the declination is
from -pi/2 to pi/2. Returns a hash reference with C<has_transit> and C<has_interior> (0 or 1),
the times C<exterior_ingress>, C<interior_ingress>, C<greatest>, C<interior_egress>,
C<exterior_egress> (TT Julian days) and C<min_separation> (radians).

Example:

    my $t = planet_transit_search( 2451545.0, 2451546.0, 700000.0, 6000.0,
        sub { ( 1.0, 0.0, 1.0 ) }, sub { ( 1.0 + 0.02 * ( $_[0] - 2451545.5 ), 0.0, 0.3 ) } );

=cut
