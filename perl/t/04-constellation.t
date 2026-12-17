package main;

use strict;
use warnings;
use Test2::V0;
use Math::RiceMath::Sky;
use Math::RiceMath::Sky::FFI ();

plan( skip_all => 'C library not found' ) if !defined Math::RiceMath::Sky::FFI::find_library();

my $pi = 3.141592653589793;
my $j2 = 2451545.0;

# Made-up rows, as in tests/constellations.rs and go/constellations_test.go.
sub row {
    my ( $lo, $hi, $dec, $name ) = @_;
    return { ra_low => $lo, ra_high => $hi, dec_low => $dec, abbreviation => $name };
}
my $table = [
    row( 0, 2 * $pi,  1,       'Cap' ),
    row( 0, 3,       -0.5,     'Eas' ),
    row( 3, 2 * $pi, -0.5,     'Wes' ),
    row( 0, 2 * $pi, -$pi / 2, 'Sou' ),
];

# Given made-up rows, when looking up B1875.0 places, then the first row with included low edges wins.
for my $case (
    [ 2,            1.2, 'Cap' ],
    [ 2,            1,   'Cap' ],
    [ 2,            0.9, 'Eas' ],
    [ 0,            0,   'Eas' ],
    [ 3,            0,   'Wes' ],
    [ 2.999,       -0.5, 'Eas' ],
    [ 5,           -0.6, 'Sou' ],
    [ 2 * $pi + 4,  0,   'Wes' ],
    [ -1,           0,   'Wes' ],
    )
{
    my ( $ra, $dec, $want ) = @{$case};
    is( Math::RiceMath::Sky::constellation_at_b1875( $ra, $dec, $table ), $want, "b1875 $ra $dec" );
}
is( Math::RiceMath::Sky::constellation_at_b1875( 1, 0, [] ), undef, 'no rows gives undef' );

# Given one row for the whole sky, when looking up a J2000.0 place, then the label returns.
my $all = [ row( 0, 2 * $pi, -$pi / 2, 'Aaa' ) ];
is( Math::RiceMath::Sky::constellation_at( 1, 0.5, $j2, $all ), 'Aaa', 'any epoch' );

# Given a narrow row at the precessed place, then only the matching epoch finds it.
my $jd_b1875 = 2415020.31352 + -25 * 365.242198781;
my $place    = Math::RiceMath::Sky::precess_equatorial( 1, 0.5, $j2, $jd_b1875 );
my $narrow   = [
    row($place->{right_ascension} - 1e-6,
        $place->{right_ascension} + 1e-6,
        $place->{declination} - 1e-6,
        'Hit'
    )
];
is( Math::RiceMath::Sky::constellation_at( 1, 0.5, $j2, $narrow ), 'Hit', 'precessed place found' );
is( Math::RiceMath::Sky::constellation_at( 1, 0.5, $jd_b1875, $narrow ),
    undef, 'unprecessed place missed' );

# Given bad inputs, when looking up, then InvalidInput names the argument in order.
my $bad = [ row( 0, 1, 0, 'Aaa' ), row( 0, 1, 0.5, 'Bbb' ) ];
for my $case (
    [ 'NaN' + 0, 9, $j2,       'right_ascension' ],
    [ 0,         2, $j2,       'declination' ],
    [ 0,         0, $j2 + 1e9, 'jd_tt' ],
    [ 0,         0, $j2,       'boundaries' ],
    )
{
    my ( $ra, $dec, $jd, $field ) = @{$case};
    my $error = dies { Math::RiceMath::Sky::constellation_at( $ra, $dec, $jd, $bad ) };
    isa_ok( $error, ['Math::RiceMath::Sky::Error::InvalidInput'], "error for $field" );
    is( $error->field, $field, "field $field" );
}

# Given a wrong call shape, then an ordinary exception follows.
ok( dies { Math::RiceMath::Sky::constellation_at( 1, 0.5, $j2 ) }, 'argument count' );
ok( dies { Math::RiceMath::Sky::constellation_at_b1875( 1, 0.5, [ row( 0, 1, 0, 'Ab' ) ] ) },
    'label length' );

done_testing;

1;
