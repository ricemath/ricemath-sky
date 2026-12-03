package main;

use strict;
use warnings;
use Carp qw(croak);
use Test2::V0;
use File::Spec ();
use FindBin    ();

use Math::RiceMath::Sky;

# The Rust bits of each function are checked by the gate step that replays the fixtures
# (RICEMATH_SKY_RESULTS); these tests check the binding: shapes, identities and errors.
my $pi  = 3.14159265358979323846;
my $nan = 'nan' + 0;
my $jd  = 2451545.0;

my %result_fields = (
    nutation => [qw(longitude obliquity)],
    ecliptic_to_equatorial => [qw(right_ascension declination)],
    equatorial_to_ecliptic => [qw(longitude latitude)],
    equatorial_to_horizontal => [qw(azimuth altitude)],
    horizontal_to_equatorial => [qw(hour_angle declination)],
    precess_equatorial => [qw(right_ascension declination)],
    equatorial_to_galactic => [qw(longitude latitude)],
    galactic_to_equatorial => [qw(right_ascension declination)],
    geocentric_observer => [qw(rho_sin rho_cos)],
    topocentric_equatorial => [qw(right_ascension declination)],
);

my %inputs = (
    mean_obliquity => [ [$jd], [ $jd + 36525 ] ],
    nutation => [ [$jd], [ $jd + 1000 ] ],
    ecliptic_to_equatorial => [ [ 1.0, 0.1, 0.409 ], [ 4.0, -0.3, 0.409 ] ],
    equatorial_to_ecliptic => [ [ 1.0, 0.1, 0.409 ], [ 4.0, -0.3, 0.409 ] ],
    equatorial_to_horizontal => [ [ 0.5, 0.2, 0.9 ], [ 3.0, -0.4, -0.5 ] ],
    horizontal_to_equatorial => [ [ 1.0, 0.5, 0.9 ], [ 4.0, 0.2, -0.5 ] ],
    parallactic_angle => [ [ 0.5, 0.2, 0.9 ], [ 2.0, -0.3, 0.4 ] ],
    greenwich_mean_sidereal_time => [ [$jd], [ $jd + 0.5 ] ],
    greenwich_apparent_sidereal_time => [ [ $jd, $jd + 0.0008 ], [ $jd + 1, $jd + 1.0008 ] ],
    angular_separation => [ [ 0.0, 0.0, 0.0, 1.0 ], [ 1.0, 0.2, 2.0, -0.3 ] ],
    precess_equatorial => [ [ 1.0, 0.1, $jd, $jd + 3652.5 ], [ 3.0, -0.2, $jd, $jd - 3652.5 ] ],
    equatorial_to_galactic => [ [ 1.0, 0.1 ], [ 4.0, -0.5 ] ],
    galactic_to_equatorial => [ [ 1.0, 0.1 ], [ 4.0, -0.5 ] ],
    phase_angle => [ [ 1.0, 1.496e8, 384400 ], [ 2.5, 1.496e8, 380000 ] ],
    illuminated_fraction => [ [1.0], [2.5] ],
    bright_limb_angle => [ [ 1.0, 0.2, 1.5, 0.1 ], [ 4.0, -0.2, 3.5, 0.3 ] ],
    geocentric_observer => [ [ 0.9, 100 ], [ -0.5, 2000 ] ],
    topocentric_equatorial => [ [ 1.0, 0.1, 384400, 0.9, 100, 2.0 ], [ 3.0, -0.2, 380000, -0.5, 0, 1.0 ] ],
    refraction_from_apparent => [ [ 0.5, 1013.25, 10 ], [ 0.1, 900, -5 ] ],
    refraction_from_true => [ [ 0.5, 1013.25, 10 ], [ 0.1, 900, -5 ] ],
);

for my $name ( sort keys %inputs ) {
    for my $args ( @{ $inputs{$name} } ) {
        my $got = Math::RiceMath::Sky->can($name)->( @{$args} );
        if ( my $fields = $result_fields{$name} ) {
            is( [ sort keys %{$got} ], [ sort @{$fields} ], "$name: result fields" );
            ok( ( !grep { $_ != $_ } values %{$got} ), "$name: no NaN" );
        }
        else {
            ok( $got == $got, "$name: a number" );
        }
    }
}

is( Math::RiceMath::Sky::angular_separation( 0.0, 0.0, 0.0, 1.0 ), 1.0, 'separation of 1 rad' );
is( Math::RiceMath::Sky::illuminated_fraction(0.0), 1.0, 'full phase' );

# Round trips of the frame functions.
my $eq = Math::RiceMath::Sky::ecliptic_to_equatorial( 1.0, 0.1, 0.409 );
my $ec = Math::RiceMath::Sky::equatorial_to_ecliptic( @{$eq}{qw(right_ascension declination)}, 0.409 );
is( [ map { sprintf '%.12f', $ec->{$_} } qw(longitude latitude) ], [ '1.000000000000', '0.100000000000' ], 'ecliptic round trip' );
my $ga = Math::RiceMath::Sky::equatorial_to_galactic( 1.0, 0.1 );
my $e2 = Math::RiceMath::Sky::galactic_to_equatorial( @{$ga}{qw(longitude latitude)} );
is( [ map { sprintf '%.9f', $e2->{$_} } qw(right_ascension declination) ], [ '1.000000000', '0.100000000' ], 'galactic round trip' );

# Callback: a fixed body, a failing body and an exception that passes through unchanged.
my $events = Math::RiceMath::Sky::rise_transit_set( 2460000.5, 69.0, 1.0, 0.0, sub { return ( 0.0, 0.1, -0.01 ) } );
is( [ sort keys %{$events} ], [qw(has_rise has_set has_transit rise set transit)], 'event fields' );
my $boom = dies { Math::RiceMath::Sky::rise_transit_set( 2460000.5, 69.0, 1.0, 0.0, sub { die "boom\n" } ) };
is( $boom, "boom\n", 'a die in the body is thrown again unchanged' );

# Errors: one case per module, with the fields of the C detail.
my @cases = (
    [ 'frames',       'mean_obliquity',       [$nan],              0 ],
    [ 'illumination', 'illuminated_fraction', [$nan],              0 ],
    [ 'parallax',     'geocentric_observer',  [ 9.0, 0.0 ],        0 ],
    [ 'refraction',   'refraction_from_true', [ $nan, 1000, 10 ],  0 ],
    [ 'riseset',      'rise_transit_set',     [ 2460000.5, 69.0, 9.0, 0.0, sub { return ( 0, 0, 0 ) } ], 2 ],
);
for my $case (@cases) {
    my ( $module, $name, $args, $position ) = @{$case};
    my $error = dies { Math::RiceMath::Sky->can($name)->( @{$args} ) };
    isa_ok( $error, ['Math::RiceMath::Sky::Error::InvalidInput'], "$module: class" );
    is( $error->kind,      1,                       "$module: kind" );
    is( $error->kind_name, 'invalid_input',         "$module: kind_name" );
    is( $error->position,  $position,               "$module: position" );
    is( $error->status,    1 + 256 * ( $position + 1 ), "$module: status" );
    ok( length $error->field && length $error->reason, "$module: field and reason" );
    like( "$error", qr/invalid_input/msx, "$module: stringifies" );
}

# Every exported name has POD.
my $file = File::Spec->catfile( $FindBin::Bin, File::Spec->updir, 'lib', 'Math', 'RiceMath', 'Sky.pm' );
open my $fh, '<', $file or croak "Sky.pm: $!";
my $text = do { local $/ = undef; <$fh> };
close $fh;
for my $name (@Math::RiceMath::Sky::EXPORT_OK) {
    like( $text, qr/^=head2\s+\Q$name\E\s*$/msx, "POD for $name" );
}
is( scalar @Math::RiceMath::Sky::EXPORT_OK, 21, 'the 21 functions of this row' );

done_testing;

1;
