package main;

use strict;
use warnings;
use Carp qw(croak);
use Test2::V0;
use File::Spec ();
use FindBin    ();

use Math::RiceMath::Sky;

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

# Paired inputs and IEEE-754 big-endian hex fields from one direct Rust core run.
my %inputs;
my %bits;
while ( my $line = <DATA> ) {
    chomp $line;
    my ( $name, $args, $expected ) = split /[|]/msx, $line;
    my $index = @{ $inputs{$name} //= [] };
    push @{ $inputs{$name} }, [ split /,/msx, $args ];
    $bits{"$name:$index"} = $expected;
}

my @part3 = @Math::RiceMath::Sky::EXPORT_OK[ 21 .. $#Math::RiceMath::Sky::EXPORT_OK ];
is( [ sort keys %inputs ], [ sort @part3 ], 'the 29 functions of part 3 have inputs' );

for my $name ( sort keys %inputs ) {
    my $code  = Math::RiceMath::Sky->can($name) or croak "no $name";
    my $index = 0;
    for my $args ( @{ $inputs{$name} } ) {
        my $got    = $code->( @{$args} );
        my @values = $fields{$name} ? @{$got}{ @{ $fields{$name} } } : ($got);
        my $actual = join q{,}, map { unpack 'H*', pack 'd>', $_ } @values;
        is( $actual, $bits{"$name:$index"}, "$name input $index: Rust core bits" );
        ++$index;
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
    like( $text, qr/^=(?:head2|item)\s+\Q$name\E\s*$/msx, "POD for $name" );
}

done_testing;

1;

__DATA__
julian_day|2000,1,1.5|4142b42c80000000
julian_day|1858,11,17.0|41424f8040000000
calendar_date|2451545.0|409f400000000000,3ff0000000000000,3ff8000000000000
calendar_date|2460000.5|409f9c0000000000,4000000000000000,4039000000000000
delta_t|1990.0|404c728398a65493
delta_t|2024.5|40528abfe4bcad9b
tt_from_ut1|2451545.0,63.8|4142b42c8018325e
tt_from_ut1|2460000.5,69.0|4142c4b0401a2b3c
ut1_from_tt|2451545.0,63.8|4142b42c7fe7cda2
ut1_from_tt|2460000.5,69.0|4142c4b03fe5d4c4
day_of_week|2451545.0|4018000000000000
day_of_week|2440587.5|4010000000000000
day_of_year|2024,3,1|404e800000000000
day_of_year|2023,12,31|4076d00000000000
gregorian_easter|2024|4008000000000000,403f000000000000
gregorian_easter|2025|4010000000000000,4034000000000000
jd_from_unix|0.0|41429ec5c0000000
jd_from_unix|86400.0|41429ec640000000
unix_from_jd|2440587.5|0000000000000000
unix_from_jd|2440588.5|40f5180000000000
moon_position|2451545.0|400f2e617087dbae,3fb71b021f44adc9,411890333fe27113,3f903ac241ff4770,400f2e3dc63e715f,400f0f1a4a73e091,bfc858638d67f6b3
moon_position|2460000.5|3fe594711bc5ecfa,3f71b625d8e638e3,41174f8fb6860d66,3f911a03f49ec3c6,3fe59411873ab142,3fe433e706ba0f69,3fd0531f350e7f82
moon_topocentric|2460000.5,69.0,0.8985,0.0,100.0|3fe3e821dffbf350,3fcee3b1a70095d6
moon_topocentric|2451545.0,64.0,-0.5,1.0,0.0|400ef552ed874596,bfc742d382b73b00
moon_horizontal|2460000.5,69.0,0.8985,0.0,100.0|401508f2abd1161d,bfbb22a8bbac9113
moon_horizontal|2451545.0,64.0,-0.5,1.0,0.0|401147e3e2e27ae2,bfd2f93638f1122e
moon_rise_set|2460000.5,69.0,0.8985,0.0|4142c4b06fb7bbef,4142c4b098c464e7,7ff8000000000000,3ff0000000000000,3ff0000000000000,0000000000000000
moon_rise_set|2451545.0,64.0,-0.5,1.0|4142b42cb6302f8f,4142b42cd9a9b6f1,4142b42cfd8a66af,3ff0000000000000,3ff0000000000000,3ff0000000000000
sun_position|2451545.0|40139309bc94d9d8,401392ddcc212d34,3fef77433fb72060,4013a3206380780c,bfd9ba41d8c0d3e9
sun_position|2460000.5|401777324379f4f4,4017770afb0802cc,3fefabd657c6c356,401796bf0c40f8cf,bfc4b5408d7c6304
equation_of_time|2451545.0|bf8d7ef273ca6a00
equation_of_time|2460000.5|bfad5cbdf4650b80
sun_hour_angle|2460000.5,69.0,0.0|4008ac80d2a132fe
sun_hour_angle|2451545.0,64.0,1.0|3fef89e1c29eb298
sun_horizontal|2460000.5,69.0,0.8985,0.0|4018cbc8c5a09dde,bfeaa467df5b130e
sun_horizontal|2451545.0,64.0,-0.5,1.0|401255389888ca92,3fe5f64b7fa0d32e
moon_illumination|2451545.0|3feff38db5baaf9c,4001206050230256,3fcd767f70462bbd
moon_illumination|2460000.5|3ff175cf4198c91b,40006262685d7c20,3fd14d2725746ad6
next_moon_quarter|2451545.0|0000000000000000,4142b42f21531abd
next_moon_quarter|2460000.5|3ff0000000000000,4142c4b16b52ca47
next_moon_apsis|2451545.0|0000000000000000,4142b42e022b7959,4118ce3881577666
next_moon_apsis|2460000.5|0000000000000000,4142c4b3a018ef23,4118c60e5a0fb683
next_moon_node|2451545.0|0000000000000000,4142b42fe1011ccf
next_moon_node|2460000.5|0000000000000000,4142c4b76f8af18d
lunar_shadow_radii|2451545.0|3f8750abc725dc85,3f958a8f4a012644
lunar_shadow_radii|2460000.5|3f89285f075a83e0,3f966600b74dbb50
next_lunar_eclipse|2451545.0|4000000000000000,4142b4365953e488,3f7558e3c76332a6,3ff55cca893a8f13,4002b12d69706f9c
next_lunar_eclipse|2460000.5|0000000000000000,4142c4d31cd4278a,3f91c5d2de65ea7c,bfa2f5c3ed41a4c5,3fefc44794f6ca91
next_solar_eclipse|2451545.0|0000000000000000,4142b43e04842c60,3ff3930b550557dd
next_solar_eclipse|2460000.5|4000000000000000,4142c4cb56f48760,3fd94d919320de30
sun_rise_set|2460000.5,69.0,0.8985,0.0|4142c4b064d49387,4142c4b081295e3e,4142c4b09d91bb9a,3ff0000000000000,3ff0000000000000,3ff0000000000000
sun_rise_set|2451545.0,64.0,-0.5,1.0|4142b42cc6cd8419,4142b42cebf5105d,4142b42c9113fef4,3ff0000000000000,3ff0000000000000,3ff0000000000000
twilight|2460000.5,69.0,0.8985,0.0,0|4142c4b061d55d17,4142c4b081295e3e,4142c4b0a0924b13,3ff0000000000000,3ff0000000000000,3ff0000000000000
twilight|2451545.0,64.0,-0.5,1.0,2|4142b42cbe7743c7,4142b42cebf5105d,4142b42c996a597c,3ff0000000000000,3ff0000000000000,3ff0000000000000
next_solar_longitude|2451545.0,1.0|4142b47137253e61
next_solar_longitude|2460000.5,4.0|4142c5322d19d443
equinox_solstice|2024,0|4142c572d0615807
equinox_solstice|2025,3|4142c6b390265f2b
