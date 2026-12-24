package main;

use strict;
use warnings;
use Carp qw(croak);
use Test2::V0;
use File::Basename      qw(dirname);
use File::Spec          ();
use Math::RiceMath::Sky qw(
    angular_separation equatorial_to_horizontal ecliptic_to_equatorial julian_day
    illuminated_fraction phase_angle
);

my $root = File::Spec->catdir( dirname( File::Spec->rel2abs(__FILE__) ),
    File::Spec->updir, File::Spec->updir );
my $tsv    = File::Spec->catfile( $root, 'tests', 'data', 'uncertain_reference.tsv' );
my %FIELDS = (
    ecliptic_to_equatorial   => [qw(right_ascension declination)],
    equatorial_to_horizontal => [qw(azimuth altitude)],
);
my %CALL = (
    angular_separation       => \&angular_separation,
    ecliptic_to_equatorial   => \&ecliptic_to_equatorial,
    equatorial_to_horizontal => \&equatorial_to_horizontal,
    illuminated_fraction     => \&illuminated_fraction,
    phase_angle              => \&phase_angle,
);

# Given a standalone tarball, the repository reference data is absent.
plan( skip_all => 'repository checkout required for the uncertainty reference' ) if !-e $tsv;

open my $fh, '<', $tsv or croak "$tsv: $!";
my @rows = grep { !/^\#/msx && !/^function\t/msx } <$fh>;
close $fh or croak "$tsv: $!";
cmp_ok( scalar @rows, q{>}, 0, 'reference rows were read' );

# Given the reference rows, nominal bits equal the plain call and the gradient matches.
for my $line (@rows) {
    chomp $line;
    my ( $name, $out, @cols ) = split /\t/msx, $line, -1;
    my @x     = grep {length} @cols[ 0 .. 3 ];
    my @g     = grep {length} @cols[ 4 .. 7 ];
    my @arg   = map  { { value => $_, std_dev => 0.001 } } @x;
    my $plain = $CALL{$name}->(@x);
    my $got   = $CALL{$name}->(@arg);
    my $key   = $FIELDS{$name}[$out];
    my ( $p, $m ) = defined $key ? ( $plain->{$key}, $got->{$key} ) : ( $plain, $got );
    is( $m->{value}, $p, "$name output $out: nominal equals plain" );

    for my $i ( 0 .. $#g ) {
        ok( abs( $m->{gradient}[$i] - $g[$i] ) <= 1e-9 * ( 1 + abs $g[$i] ), "$name g[$i]" );
    }

    # Variance from the gradient, independent inputs.
    my $var = 0;
    $var += ( $m->{gradient}[$_] * 0.001 )**2 for 0 .. $#x;
    ok( abs( $m->{std_dev}**2 - $var ) <= 1e-9 * ( 1 + $var ), "$name variance from gradient" );
}

# Given all-zero deviations, std_dev is 0.
is( illuminated_fraction( { value => 0.5, std_dev => 0 } )->{std_dev}, 0, 'zero deviation' );

# Given julian_day, only the day is measured and the plain arguments stay.
is( julian_day( 2024, 3, { value => 20.0, std_dev => 0.1 } )->{value},
    julian_day( 2024, 3, 20.0 ),
    'julian_day day'
);

# Given bad records, the error names the reason.
like( dies { illuminated_fraction( { value => 0.5, std_dev => -1 } ) },
    qr/std_dev/msx, 'negative std_dev' );
like( dies { illuminated_fraction( { value => 0.5 } ) }, qr/std_dev/msx, 'missing std_dev' );
my $uncertain_object = bless {}, 'Math::RiceMath::Uncertain';
like( dies { illuminated_fraction($uncertain_object) }, qr/correlation/imsx, 'Uncertain object' );

done_testing;
1;
