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

    # Part 3: time, moon, moon_events, sun, phases, sun_events.
    [   julian_day => 'rm_sky_julian_day',
        'year:sint32 month:uint32 day', 'double'
    ],
    [ calendar_date => 'rm_sky_calendar_date', 'jd',             'CalendarDate' ],
    [ delta_t       => 'rm_sky_delta_t',       'year',           'double' ],
    [ tt_from_ut1   => 'rm_sky_tt_from_ut1',   'jd_ut1 delta_t', 'double' ],
    [ ut1_from_tt   => 'rm_sky_ut1_from_tt',   'jd_tt delta_t',  'double' ],
    [ day_of_week   => 'rm_sky_day_of_week',   'jd',             'uint32' ],
    [   day_of_year => 'rm_sky_day_of_year',
        'year:sint32 month:uint32 day:uint32', 'uint32'
    ],
    [ gregorian_easter => 'rm_sky_gregorian_easter', 'year:sint32', 'MonthDay' ],
    [ jd_from_unix     => 'rm_sky_jd_from_unix',     'seconds',     'double' ],
    [ unix_from_jd     => 'rm_sky_unix_from_jd',     'jd',          'double' ],
    [ moon_position    => 'rm_sky_moon_position',    'jd_tt',       'MoonPosition' ],
    [   moon_topocentric => 'rm_sky_moon_topocentric',
        'jd_ut1 delta_t latitude longitude height_m', 'Equatorial'
    ],
    [   moon_horizontal => 'rm_sky_moon_horizontal',
        'jd_ut1 delta_t latitude longitude height_m', 'Horizontal'
    ],
    [   moon_rise_set => 'rm_sky_moon_rise_set',
        'jd_ut1_start delta_t latitude longitude', 'DayEvents'
    ],
    [ sun_position     => 'rm_sky_sun_position',     'jd_tt',                    'SunPosition' ],
    [ equation_of_time => 'rm_sky_equation_of_time', 'jd_tt',                    'double' ],
    [ sun_hour_angle   => 'rm_sky_sun_hour_angle',   'jd_ut1 delta_t longitude', 'double' ],
    [   sun_horizontal => 'rm_sky_sun_horizontal',
        'jd_ut1 delta_t latitude longitude', 'Horizontal'
    ],
    [ moon_illumination  => 'rm_sky_moon_illumination',  'jd_tt', 'MoonIllumination' ],
    [ next_moon_quarter  => 'rm_sky_next_moon_quarter',  'jd_tt', 'MoonQuarter' ],
    [ next_moon_apsis    => 'rm_sky_next_moon_apsis',    'jd_tt', 'MoonApsis' ],
    [ next_moon_node     => 'rm_sky_next_moon_node',     'jd_tt', 'MoonNode' ],
    [ lunar_shadow_radii => 'rm_sky_lunar_shadow_radii', 'jd_tt', 'ShadowRadii' ],
    [ next_lunar_eclipse => 'rm_sky_next_lunar_eclipse', 'jd_tt', 'LunarEclipse' ],
    [ next_solar_eclipse => 'rm_sky_next_solar_eclipse', 'jd_tt', 'SolarEclipse' ],
    [   sun_rise_set => 'rm_sky_sun_rise_set',
        'jd_ut1_start delta_t latitude longitude', 'DayEvents'
    ],
    [   twilight => 'rm_sky_twilight',
        'jd_ut1_start delta_t latitude longitude kind:sint32', 'DayEvents'
    ],
    [ next_solar_longitude => 'rm_sky_next_solar_longitude', 'jd_tt longitude',      'double' ],
    [ equinox_solstice     => 'rm_sky_equinox_solstice',     'year:sint32 k:uint32', 'double' ],
);

my %SCALAR = ( double => 1, uint32 => 1 );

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
    my $easter = $name eq 'gregorian_easter';
    my @out_ty
        = $easter ? ( 'uint32*', 'uint32*' ) : $scalar ? $result . q{*} : 'rec_' . $result . q{*};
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
        my ( $month, $day ) = ( 0, 0 );
        my @outputs = $easter ? ( \$month, \$day ) : ( $scalar ? \$out : $out );
        my $code    = $function->( @args, @cb, @outputs, $detail );
        die $saved                              if defined $saved;    ## no critic (ErrorHandling::RequireCarping) -- preserve callback exception
        _throw_args($detail)                    if $code != 0;
        return { month => $month, day => $day } if $easter;
        return $out                             if $scalar;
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

=head2 julian_day

C<julian_day($year, $month, $day)>: Julian day of a Gregorian calendar date; the
day may have a fraction.

=head2 calendar_date

C<calendar_date($jd)>: hash ref C<year>, C<month>, C<day>.

=head2 delta_t

C<delta_t($year)>: delta T in seconds for a decimal year.

=head2 tt_from_ut1

C<tt_from_ut1($jd_ut1, $delta_t)>: Julian day TT.

=head2 ut1_from_tt

C<ut1_from_tt($jd_tt, $delta_t)>: Julian day UT1.

=head2 day_of_week

C<day_of_week($jd)>: 0 for Sunday to 6 for Saturday.

=head2 day_of_year

C<day_of_year($year, $month, $day)>: ordinal day, 1 to 366.

=head2 gregorian_easter

C<gregorian_easter($year)>: hash ref C<month>, C<day>.

=head2 jd_from_unix

C<jd_from_unix($seconds)>: Julian day of Unix seconds.

=head2 unix_from_jd

C<unix_from_jd($jd)>: Unix seconds of a Julian day.

=head2 moon_position

C<moon_position($jd_tt)>: hash ref C<longitude>, C<latitude>, C<distance> (km),
C<parallax>, C<apparent_longitude>, C<right_ascension>, C<declination>.

=head2 moon_topocentric

C<moon_topocentric($jd_ut1, $delta_t, $latitude, $longitude, $height_m)>: hash
ref C<right_ascension>, C<declination>.

=head2 moon_horizontal

C<moon_horizontal($jd_ut1, $delta_t, $latitude, $longitude, $height_m)>: hash
ref C<azimuth>, C<altitude>.

=head2 moon_rise_set

C<moon_rise_set($jd_ut1_start, $delta_t, $latitude, $longitude)>: hash ref as
for L</rise_transit_set>.

=head2 sun_position

C<sun_position($jd_tt)>: hash ref C<true_longitude>, C<apparent_longitude>,
C<distance> (au), C<right_ascension>, C<declination>.

=head2 equation_of_time

C<equation_of_time($jd_tt)>: radians.

=head2 sun_hour_angle

C<sun_hour_angle($jd_ut1, $delta_t, $longitude)>: radians.

=head2 sun_horizontal

C<sun_horizontal($jd_ut1, $delta_t, $latitude, $longitude)>: hash ref
C<azimuth>, C<altitude>.

=head2 moon_illumination

C<moon_illumination($jd_tt)>: hash ref C<elongation>, C<phase_angle>,
C<illuminated_fraction>.

=head2 next_moon_quarter

C<next_moon_quarter($jd_tt)>: hash ref C<quarter> (0 new, 1 first quarter, 2
full, 3 last quarter), C<jd_tt>.

=head2 next_moon_apsis

C<next_moon_apsis($jd_tt)>: hash ref C<perigee> (1 or 0), C<jd_tt>, C<distance>.

=head2 next_moon_node

C<next_moon_node($jd_tt)>: hash ref C<ascending> (1 or 0), C<jd_tt>.

=head2 lunar_shadow_radii

C<lunar_shadow_radii($jd_tt)>: hash ref C<umbra>, C<penumbra>, radians.

=head2 next_lunar_eclipse

C<next_lunar_eclipse($jd_tt)>: hash ref C<kind> (0 penumbral, 1 partial, 2
total), C<jd_tt>, C<separation>, C<umbral_magnitude>, C<penumbral_magnitude>.

=head2 next_solar_eclipse

C<next_solar_eclipse($jd_tt)>: hash ref C<kind> (0 partial, 1 annular, 2
total), C<jd_tt>, C<axis_distance>.

=head2 sun_rise_set

C<sun_rise_set($jd_ut1_start, $delta_t, $latitude, $longitude)>: hash ref as
for L</rise_transit_set>.

=head2 twilight

C<twilight($jd_ut1_start, $delta_t, $latitude, $longitude, $kind)>: C<$kind> is
0 civil, 1 nautical or 2 astronomical; hash ref as for L</rise_transit_set>.

=head2 next_solar_longitude

C<next_solar_longitude($jd_tt, $longitude)>: Julian day TT.

=head2 equinox_solstice

C<equinox_solstice($year, $k)>: Julian day TT; C<$k> is 0 March equinox, 1 June
solstice, 2 September equinox, 3 December solstice.

=head1 ERRORS

A non-zero C status throws a subclass of L<Math::RiceMath::Sky::Error>
(C<InvalidInput>, C<NoValue>, C<NoConvergence>, C<NullPointer>, C<Panic>,
C<UnknownError>) with C<status>, C<kind>, C<kind_name>, C<field>, C<reason>,
C<position> and the numbers that C<set> marks. A missing library throws
C<Math::RiceMath::Sky::Error::LibraryNotFound>.

=head1 LICENSE

MIT OR Apache-2.0

=cut
