package Math::RiceMath::Sky;

use strict;
use warnings;

use Carp qw(croak);
use Exporter 'import';
use Math::RiceMath::Sky::Error;
use Math::RiceMath::Sky::FFI qw(ffi record_class fields_of);

our $VERSION = '0.1.0';

# Public function table: name, C symbol, argument names, result ('double' or a record layout).
my @TABLE = (
    [ mean_obliquity => 'rm_sky_mean_obliquity', 'jd_tt', 'double' ],
    [ nutation       => 'rm_sky_nutation',       'jd_tt', 'Nutation' ],
    [   ecliptic_to_equatorial => 'rm_sky_ecliptic_to_equatorial',
        'longitude latitude obliquity', 'Equatorial'
    ],
    [   equatorial_to_ecliptic => 'rm_sky_equatorial_to_ecliptic',
        'right_ascension declination obliquity', 'Ecliptic'
    ],
    [   equatorial_to_horizontal => 'rm_sky_equatorial_to_horizontal',
        'hour_angle declination latitude', 'Horizontal'
    ],
    [   horizontal_to_equatorial => 'rm_sky_horizontal_to_equatorial',
        'azimuth altitude latitude', 'HourAngleDeclination'
    ],
    [   parallactic_angle => 'rm_sky_parallactic_angle',
        'hour_angle declination latitude', 'double'
    ],
    [ greenwich_mean_sidereal_time => 'rm_sky_greenwich_mean_sidereal_time', 'jd_ut1', 'double' ],
    [   greenwich_apparent_sidereal_time => 'rm_sky_greenwich_apparent_sidereal_time',
        'jd_ut1 jd_tt', 'double'
    ],
    [ angular_separation => 'rm_sky_angular_separation', 'ra1 dec1 ra2 dec2', 'double' ],
    [   precess_equatorial => 'rm_sky_precess_equatorial',
        'right_ascension declination jd_tt_from jd_tt_to', 'Equatorial'
    ],
    [   equatorial_to_galactic => 'rm_sky_equatorial_to_galactic',
        'right_ascension declination', 'Galactic'
    ],
    [   galactic_to_equatorial => 'rm_sky_galactic_to_equatorial',
        'longitude latitude', 'Equatorial'
    ],
    [   phase_angle => 'rm_sky_phase_angle',
        'elongation sun_distance_km moon_distance_km', 'double'
    ],
    [ illuminated_fraction => 'rm_sky_illuminated_fraction', 'phase_angle', 'double' ],
    [   bright_limb_angle => 'rm_sky_bright_limb_angle',
        'sun_right_ascension sun_declination moon_right_ascension moon_declination',
        'double'
    ],
    [ geocentric_observer => 'rm_sky_geocentric_observer', 'latitude height_m', 'Observer' ],
    [   topocentric_equatorial => 'rm_sky_topocentric_equatorial',
        'right_ascension declination distance_km latitude height_m local_sidereal_time',
        'Equatorial'
    ],
    [   refraction_from_apparent => 'rm_sky_refraction_from_apparent',
        'altitude pressure_hpa temperature_c', 'double'
    ],
    [   refraction_from_true => 'rm_sky_refraction_from_true',
        'altitude pressure_hpa temperature_c', 'double'
    ],
    [   rise_transit_set => 'rm_sky_rise_transit_set',
        'jd_ut1_start delta_t latitude longitude body', 'DayEvents'
    ],
);

our @EXPORT_OK = map { $_->[0] } @TABLE;

sub _error_of {
    my ($detail) = @_;
    my $code     = $detail->code;
    my $kind     = $code & 255;
    my $name     = Math::RiceMath::Sky::Error->kind_name_of($kind);
    my $class    = 'Math::RiceMath::Sky::Error::' . join q{}, map {ucfirst} split /_/msx, $name;
    $class = 'Math::RiceMath::Sky::Error::UnknownError'
        if !$class->isa('Math::RiceMath::Sky::Error');
    my %f = (
        status    => $code,
        kind      => $kind,
        kind_name => $name,
        field     => ( split /\0/msx, $detail->field,  2 )[0],
        reason    => ( split /\0/msx, $detail->reason, 2 )[0],
        position  => $code >= 256 ? ( $code >> 8 ) - 1 : undef,
    );
    my $present = $detail->set;
    my @bits    = (
        [ 1,  'expected' ],
        [ 2,  'found' ],
        [ 4,  'index' ],
        [ 8,  'expected_value' ],
        [ 16, 'found_value' ]
    );

    for my $bit (@bits) {
        my $method = $bit->[1];
        $f{$method} = $detail->$method if $present & $bit->[0];
    }
    return ( $class, %f );
}

# A Perl code ref as the C callback: returns (ra, dec, standard_altitude). A die is kept,
# the closure writes NaN, and the call throws the kept exception again.
sub _body_closure {
    my ( $ffi, $body, $saved ) = @_;
    croak 'body must be a code ref' if ref $body ne 'CODE';
    return $ffi->closure(
        sub {
            my ( undef, $jd_tt, $out ) = @_;
            my @state;
            my $ok = eval { @state = $body->($jd_tt); 1 };
            if ( !$ok ) {
                ${$saved} = $@;
                @state = ( ( 'NaN' + 0 ) x 3 );
            }
            return 1 if @state != 3;
            my $packed = pack 'd3', @state[ 0 .. 2 ];
            require FFI::Platypus::Memory;
            require FFI::Platypus::Buffer;
            my ( $ptr, $size ) = FFI::Platypus::Buffer::scalar_to_buffer($packed);
            FFI::Platypus::Memory::memcpy( $out, $ptr, $size );
            return 0;
        }
    );
}

sub _make {
    my ( $name, $c_name, $arg_text, $result ) = @_;
    my @spec   = map { [ split /:/msx ] } split /\s+/msx, $arg_text;
    my @names  = map { $_->[0] } @spec;
    my $is_cb  = $names[-1] eq 'body';
    my @in     = map { $_->[1] // 'double' } grep { $_->[0] ne 'body' } @spec;
    my $scalar = exists $SCALAR{$result};
    my @out_ty = $scalar ? $result . q{*} : 'rec_' . $result . q{*};
    my $function;
    return sub {
        croak "$name: expected " . scalar(@names) . ' arguments' if @_ != @names;
        my @args = @_;
        my $ffi  = ffi();
        $function
            //= $ffi->function( $c_name =>
                [ @in, ( $is_cb ? ( 'body_fn', 'opaque' ) : () ), @out_ty, 'rec_Detail*' ] =>
                'int' );
        my ( $saved, @cb );
        if ($is_cb) {
            my $body = pop @args;
            @cb = ( _body_closure( $ffi, $body, \$saved ), undef );
        }
        my $detail = record_class('Detail')->new;
        my $out    = $scalar ? 0 : record_class($result)->new;
        my $code   = $function->( @args, @cb, $scalar ? \$out : $out, $detail );
        die $saved           if defined $saved;        ## no critic (ErrorHandling::RequireCarping) -- preserve callback exception
        _throw_args($detail) if $code != 0;
        return $out          if $scalar;
        return { map { $_ => $out->$_ } fields_of($result) };
    };
}

sub _throw_args {
    my ($detail) = @_;
    my ( $class, %f ) = _error_of($detail);
    die $class->new(%f);    ## no critic (ErrorHandling::RequireCarping) -- throw structured exception
}

for my $row (@TABLE) {
    my $code = _make( @{$row} );
    no strict 'refs';       ## no critic (TestingAndDebugging::ProhibitNoStrict) -- table install
    *{ $row->[0] } = $code;
}

1;

__END__

=head1 NAME

Math::RiceMath::Sky - Perl binding of the ricemath-sky C library

=head1 SYNOPSIS

    use Math::RiceMath::Sky qw(mean_obliquity nutation);
    my $eps = mean_obliquity(2451545.0);
    my $nu  = nutation(2451545.0);    # { longitude => ..., obliquity => ... }

=head1 DESCRIPTION

This module binds the C library built by the C<capi/> crate with
L<FFI::Platypus>. Angles are radians; Julian days are in the scale of the
argument name (C<jd_tt>, C<jd_ut1>). A function with a struct result returns a
hash ref with the field names of the C struct.

=head1 FUNCTIONS

=head2 mean_obliquity

C<mean_obliquity($jd_tt)>: mean obliquity of the ecliptic, radians.

=head2 nutation

C<nutation($jd_tt)>: hash ref C<longitude>, C<obliquity>.

=head2 ecliptic_to_equatorial

C<ecliptic_to_equatorial($longitude, $latitude, $obliquity)>: hash ref
C<right_ascension>, C<declination>.

=head2 equatorial_to_ecliptic

C<equatorial_to_ecliptic($right_ascension, $declination, $obliquity)>: hash ref
C<longitude>, C<latitude>.

=head2 equatorial_to_horizontal

C<equatorial_to_horizontal($hour_angle, $declination, $latitude)>: hash ref
C<azimuth>, C<altitude>.

=head2 horizontal_to_equatorial

C<horizontal_to_equatorial($azimuth, $altitude, $latitude)>: hash ref
C<hour_angle>, C<declination>.

=head2 parallactic_angle

C<parallactic_angle($hour_angle, $declination, $latitude)>: radians.

=head2 greenwich_mean_sidereal_time

C<greenwich_mean_sidereal_time($jd_ut1)>: radians.

=head2 greenwich_apparent_sidereal_time

C<greenwich_apparent_sidereal_time($jd_ut1, $jd_tt)>: radians.

=head2 angular_separation

C<angular_separation($ra1, $dec1, $ra2, $dec2)>: radians.

=head2 precess_equatorial

C<precess_equatorial($right_ascension, $declination, $jd_tt_from, $jd_tt_to)>:
hash ref C<right_ascension>, C<declination>.

=head2 equatorial_to_galactic

C<equatorial_to_galactic($right_ascension, $declination)>: hash ref
C<longitude>, C<latitude>.

=head2 galactic_to_equatorial

C<galactic_to_equatorial($longitude, $latitude)>: hash ref C<right_ascension>,
C<declination>.

=head2 phase_angle

C<phase_angle($elongation, $sun_distance_km, $moon_distance_km)>: radians.

=head2 illuminated_fraction

C<illuminated_fraction($phase_angle)>: fraction.

=head2 bright_limb_angle

C<bright_limb_angle($sun_right_ascension, $sun_declination,
$moon_right_ascension, $moon_declination)>: radians.

=head2 geocentric_observer

C<geocentric_observer($latitude, $height_m)>: hash ref C<rho_sin>, C<rho_cos>.

=head2 topocentric_equatorial

C<topocentric_equatorial($right_ascension, $declination, $distance_km,
$latitude, $height_m, $local_sidereal_time)>: hash ref C<right_ascension>,
C<declination>.

=head2 refraction_from_apparent

C<refraction_from_apparent($altitude, $pressure_hpa, $temperature_c)>: radians.

=head2 refraction_from_true

C<refraction_from_true($altitude, $pressure_hpa, $temperature_c)>: radians.

=head2 rise_transit_set

C<rise_transit_set($jd_ut1_start, $delta_t, $latitude, $longitude, $body)>:
hash ref C<rise>, C<transit>, C<set>, C<has_rise>, C<has_transit>, C<has_set>.
C<$body> is a code ref that gets C<$jd_tt> and returns C<(right_ascension,
declination, standard_altitude)>. A C<die> in it is caught, stops the search and
is thrown again unchanged after the C call.

=head1 ERRORS

A non-zero C status throws a subclass of L<Math::RiceMath::Sky::Error>
(C<InvalidInput>, C<NoValue>, C<NoConvergence>, C<NullPointer>, C<Panic>,
C<UnknownError>) with C<status>, C<kind>, C<kind_name>, C<field>, C<reason>,
C<position> and the numbers that C<set> marks. A missing library throws
C<Math::RiceMath::Sky::Error::LibraryNotFound>.

=head1 LICENSE

MIT OR Apache-2.0

=cut
