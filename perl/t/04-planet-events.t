package main;

use strict;
use warnings;
use Test2::V0;

use Math::RiceMath::Sky::FFI          ();
use Math::RiceMath::Sky::PlanetEvents qw(next_apsis_kepler next_apsis_search planet_transit_search);

my $native_reason;
if ( !eval { require FFI::Platypus; 1 } ) {
    $native_reason = 'FFI::Platypus is not installed';
}
elsif ( !eval { Math::RiceMath::Sky::FFI::library_path(); 1 } ) {
    $native_reason = 'no native library found: set RICEMATH_SKY_LIB';
}
plan( skip_all => $native_reason ) if defined $native_reason;

# The references are the closed forms of tests/planet_events.rs, with its cases and tolerances.
my $pi  = 4 * atan2 1, 1;
my $tau = 2 * $pi;
my $t0  = 2_451_600.25;

sub near {
    my ( $got, $want, $tolerance, $name ) = @_;
    return ok( abs( $got - $want ) <= $tolerance, $name ) || diag("$got, want $want");
}

# The distance of the two-body orbit with perihelion at $t0.
sub radius {
    my ( $a, $e, $period, $jd ) = @_;
    my $turns = ( $jd - $t0 ) / $period;
    my $mean  = $tau * ( $turns - POSIX::floor($turns) );
    my $x     = $e > 0.8 ? $pi : $mean;
    for ( 1 .. 60 ) {
        $x -= ( $x - $e * sin($x) - $mean ) / ( 1 - $e * cos $x );
    }
    return $a * ( 1 - $e * cos $x );
}
require POSIX;

for my $case ( [ 0.387, 0.2056, 87.969, 5 ], [ 1.0, 0.0167, 365.26, 10 ] ) {
    my ( $a, $e, $p, $step ) = @{$case};
    for my $kind ( [ 0, 1.0, 1 - $e ], [ 1, 0.5, 1 + $e ] ) {
        my ( $apsis, $phase, $factor ) = @{$kind};
        my $want = $t0 + $phase * $p;
        my $k    = next_apsis_kepler( $t0 + 1, $apsis, $t0, 0.0, $tau / $p, $a, $e );
        near( $k->{jd_tt},    $want,        1e-8,  "kepler $p $apsis time" );
        near( $k->{distance}, $a * $factor, 1e-15, "kepler $p $apsis distance" );
        my $s = next_apsis_search( $t0 + 1, $apsis, $step, sub { radius( $a, $e, $p, $_[0] ) } );
        near( $s->{jd_tt},    $want,        2e-7 * $p + 1e-4, "search $p $apsis time" );
        near( $s->{distance}, $a * $factor, 1e-12 * $a,       "search $p $apsis distance" );
    }
}

my ( $au_km, $sun_km, $planet_km, $rate, $mid )
    = ( 149_597_870.7, 700_000, 6_000, 0.02, 2_458_800.3 );
my @query = ( $mid - 0.9, $mid + 1.1, $sun_km, $planet_km );
my $sun   = sub { return ( 0.0, 0.0, 1.0 ) };

sub planet {
    my ( $b, $distance ) = @_;
    return sub {
        my $ra = -$rate * ( $_[0] - $mid );
        return ( $ra - $tau * POSIX::floor( $ra / $tau ), $b, $distance );
    };
}
sub asin { my ($x) = @_; return atan2 $x, sqrt 1 - $x * $x }

my $b    = 0.002;
my $s    = asin( $sun_km / $au_km );
my $p    = asin( $planet_km / ( 0.7 * $au_km ) );
my $half = sub {
    my $x = cos( $_[0] ) / cos $b;
    return atan2( sqrt( 1 - $x * $x ), $x ) / $rate;
};
my $t = planet_transit_search( @query, $sun, planet( $b, 0.7 ) );
is( [ @{$t}{qw(has_transit has_interior)} ], [ 1, 1 ], 'transit with interior contacts' );
near( $t->{greatest},         $mid,                      1e-4,  'greatest' );
near( $t->{min_separation},   $b,                        1e-10, 'least separation' );
near( $t->{exterior_ingress}, $mid - $half->( $s + $p ), 1e-6,  'first contact' );
near( $t->{interior_ingress}, $mid - $half->( $s - $p ), 1e-6,  'second contact' );
near( $t->{interior_egress},  $mid + $half->( $s - $p ), 1e-6,  'third contact' );
near( $t->{exterior_egress},  $mid + $half->( $s + $p ), 1e-6,  'last contact' );
is( planet_transit_search( @query, $sun, planet( 0.02, 0.7 ) )->{has_transit}, 0, 'miss' );

my $error = dies { next_apsis_kepler( $t0, 2, $t0, 0, 1, 1, 0 ) };
isa_ok( $error, ['Math::RiceMath::Sky::Error::InvalidInput'], 'bad apsis code' );
is( $error->field, 'apsis', 'bad apsis field' );
is( dies {
        next_apsis_search( $t0, 0, 1, sub { die "mine\n" } )
    },
    "mine\n",
    'callback exception passes'
);
isa_ok(
    dies {
        next_apsis_search( $t0, 0, 1, sub { return 1.0 } )
    },
    ['Math::RiceMath::Sky::Error::NoConvergence'],
    'no extremum'
);

done_testing;

1;
