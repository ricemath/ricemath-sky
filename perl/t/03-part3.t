package main;

use strict;
use warnings;
use Carp qw(croak);
use Test2::V0;
use File::Spec ();
use FindBin    ();

use Math::RiceMath::Sky;

# The exact values below follow from the calendar and Unix definitions. The bits of
# the Rust core are not in this file: they need one run of the Rust functions.
my $nan = 'nan' + 0;
my $jd  = 2451545.0;
my $ut  = 2460000.5;

my %fields = (
    calendar_date    => [qw(year month day)],
    gregorian_easter => [qw(month day)],
    moon_position    =>
        [qw(longitude latitude distance parallax apparent_longitude right_ascension declination)],
    moon_topocentric => [qw(right_ascension declination)],
    moon_horizontal  => [qw(azimuth altitude)],
    moon_rise_set    => [qw(rise transit set has_rise has_transit has_set)],
    sun_position   => [qw(true_longitude apparent_longitude distance right_ascension declination)],
    sun_horizontal => [qw(azimuth altitude)],
    moon_illumination  => [qw(elongation phase_angle illuminated_fraction)],
    next_moon_quarter  => [qw(quarter jd_tt)],
    next_moon_apsis    => [qw(perigee jd_tt distance)],
    next_moon_node     => [qw(ascending jd_tt)],
    lunar_shadow_radii => [qw(umbra penumbra)],
    next_lunar_eclipse => [qw(kind jd_tt separation umbral_magnitude penumbral_magnitude)],
    next_solar_eclipse => [qw(kind jd_tt axis_distance)],
    sun_rise_set       => [qw(rise transit set has_rise has_transit has_set)],
    twilight           => [qw(rise transit set has_rise has_transit has_set)],
);

my %inputs = (
    julian_day           => [ [ 2000, 1, 1.5 ],                  [ 1858, 11, 17.0 ] ],
    calendar_date        => [ [$jd],                             [$ut] ],
    delta_t              => [ [1990.0],                          [2024.5] ],
    tt_from_ut1          => [ [ $jd, 63.8 ],                     [ $ut, 69.0 ] ],
    ut1_from_tt          => [ [ $jd, 63.8 ],                     [ $ut, 69.0 ] ],
    day_of_week          => [ [$jd],                             [2440587.5] ],
    day_of_year          => [ [ 2024, 3, 1 ],                    [ 2023, 12, 31 ] ],
    gregorian_easter     => [ [2024],                            [2025] ],
    jd_from_unix         => [ [0.0],                             [86400.0] ],
    unix_from_jd         => [ [2440587.5],                       [2440588.5] ],
    moon_position        => [ [$jd],                             [$ut] ],
    moon_topocentric     => [ [ $ut, 69.0, 0.8985, 0.0, 100.0 ], [ $jd, 64.0, -0.5, 1.0, 0.0 ] ],
    moon_horizontal      => [ [ $ut, 69.0, 0.8985, 0.0, 100.0 ], [ $jd, 64.0, -0.5, 1.0, 0.0 ] ],
    moon_rise_set        => [ [ $ut, 69.0, 0.8985, 0.0 ],        [ $jd, 64.0, -0.5, 1.0 ] ],
    sun_position         => [ [$jd],                             [$ut] ],
    equation_of_time     => [ [$jd],                             [$ut] ],
    sun_hour_angle       => [ [ $ut, 69.0, 0.0 ],                [ $jd, 64.0, 1.0 ] ],
    sun_horizontal       => [ [ $ut, 69.0, 0.8985, 0.0 ],        [ $jd, 64.0, -0.5, 1.0 ] ],
    moon_illumination    => [ [$jd],                             [$ut] ],
    next_moon_quarter    => [ [$jd],                             [$ut] ],
    next_moon_apsis      => [ [$jd],                             [$ut] ],
    next_moon_node       => [ [$jd],                             [$ut] ],
    lunar_shadow_radii   => [ [$jd],                             [$ut] ],
    next_lunar_eclipse   => [ [$jd],                             [$ut] ],
    next_solar_eclipse   => [ [$jd],                             [$ut] ],
    sun_rise_set         => [ [ $ut, 69.0, 0.8985, 0.0 ],        [ $jd, 64.0, -0.5, 1.0 ] ],
    twilight             => [ [ $ut, 69.0, 0.8985, 0.0, 0 ],     [ $jd, 64.0, -0.5, 1.0, 2 ] ],
    next_solar_longitude => [ [ $jd, 1.0 ],                      [ $ut, 4.0 ] ],
    equinox_solstice     => [ [ 2024, 0 ],                       [ 2025, 3 ] ],
);

my @part3 = @Math::RiceMath::Sky::EXPORT_OK[ 21 .. $#Math::RiceMath::Sky::EXPORT_OK ];
is( [ sort keys %inputs ], [ sort @part3 ], 'the 29 functions of part 3 have inputs' );

for my $name ( sort keys %inputs ) {
    my $code = Math::RiceMath::Sky->can($name) or croak "no $name";
    for my $args ( @{ $inputs{$name} } ) {
        my $got = $code->( @{$args} );
        if ( my $want = $fields{$name} ) {
            is( [ sort keys %{$got} ], [ sort @{$want} ], "$name: result fields" );
            ok( ( grep { $_ == $_ } values %{$got} ) == @{$want}, "$name: no NaN value" )
                if $name !~ /rise_set|twilight/msx;
        }
        else {
            ok( $got == $got, "$name: a number" );
        }
    }
}

is( Math::RiceMath::Sky::julian_day( 2000, 1, 1.5 ), $jd, 'julian_day of J2000' );
is( Math::RiceMath::Sky::calendar_date($jd),
    { year => 2000, month => 1, day => 1.5 },
    'calendar_date of J2000'
);
is( Math::RiceMath::Sky::day_of_week($jd),          6,  'J2000 is a Saturday' );
is( Math::RiceMath::Sky::day_of_year( 2024, 3, 1 ), 61, 'day of year in a leap year' );
is( Math::RiceMath::Sky::gregorian_easter(2024),    { month => 3, day => 31 }, 'Easter 2024' );
is( Math::RiceMath::Sky::gregorian_easter(2025),    { month => 4, day => 20 }, 'Easter 2025' );
is( Math::RiceMath::Sky::jd_from_unix(0.0),         2440587.5, 'Unix epoch as a Julian day' );
is( Math::RiceMath::Sky::unix_from_jd(2440588.5),   86400.0,   'one day after the Unix epoch' );
is( Math::RiceMath::Sky::ut1_from_tt( Math::RiceMath::Sky::tt_from_ut1( $jd, 64.0 ), 64.0 ),
    float( $jd, tolerance => 1e-9 ),
    'UT1 and TT round trip'
);
my $moon = Math::RiceMath::Sky::next_moon_quarter($jd);
ok( $moon->{quarter} >= 0 && $moon->{quarter} <= 3 && $moon->{jd_tt} > $jd, 'quarter after J2000' );

# One error case per module: the class and the fields of the C detail.
my @errors = (
    [ time        => 'julian_day',        [ 2000, 13, 1.0 ],           'month',        1 ],
    [ moon        => 'moon_position',     [$nan],                      'jd_tt',        0 ],
    [ moon_events => 'moon_rise_set',     [ $nan, 69.0, 0.8985, 0.0 ], 'jd_ut1_start', 0 ],
    [ sun         => 'sun_position',      [$nan],                      'jd_tt',        0 ],
    [ phases      => 'next_moon_quarter', [$nan],                      'jd_tt',        0 ],
    [ sun_events  => 'equinox_solstice',  [ 2024, 4 ],                 'k',            1 ],
);
for my $case (@errors) {
    my ( $module, $name, $args, $field, $position ) = @{$case};
    my $error = dies { Math::RiceMath::Sky->can($name)->( @{$args} ) };
    isa_ok( $error, ['Math::RiceMath::Sky::Error::InvalidInput'], "$module: class" );
    is( $error->field,     $field,                      "$module: field" );
    is( $error->position,  $position,                   "$module: position" );
    is( $error->status,    1 + 256 * ( $position + 1 ), "$module: status" );
    is( $error->kind_name, 'invalid_input',             "$module: kind name" );
}

# Every exported name has POD.
my $file
    = File::Spec->catfile( $FindBin::Bin, File::Spec->updir, 'lib', 'Math', 'RiceMath', 'Sky.pm' );
open my $fh, '<', $file or croak "Sky.pm: $!";
my $text = do { local $/ = undef; <$fh> };
close $fh;
for my $name (@Math::RiceMath::Sky::EXPORT_OK) {
    like( $text, qr/^=head2\s+\Q$name\E\s*$/msx, "POD for $name" );
}

done_testing;

1;
