package main;

use strict;
use warnings;
use Carp qw(croak);
use Test2::V0;
use File::Spec ();
use FindBin    ();

use Math::RiceMath::Sky::FFI          ();
use Math::RiceMath::Sky::LocalEclipse qw(local_solar_eclipse);

plan( skip_all => 'FFI::Platypus is not installed' ) if !eval { require FFI::Platypus; 1 };
plan( skip_all => 'no native library found: set RICEMATH_SKY_LIB' )
    if !eval { Math::RiceMath::Sky::FFI::library_path(); 1 };

# The references of the Rust test tests/local_solar_eclipse.rs, with its tolerances.
my $file = File::Spec->catfile( $FindBin::Bin, File::Spec->updir, File::Spec->updir,
    qw(tests reference local_solar_eclipse.tsv) );
plan( skip_all => 'repository checkout required' ) if !-e $file;

sub values_of {
    my ($e) = @_;
    return ( kind => 0 ) if !$e;
    my %got = ( kind => $e->{kind} + 1, magnitude => $e->{magnitude}, ratio => $e->{moon_sun_ratio} );
    my @short = qw(max c1 c2 c3 c4);
    for my $key (qw(maximum first_contact second_contact third_contact fourth_contact)) {
        my $name = shift @short;
        @got{ $name, "${name}_alt" } = @{ $e->{$key} }{qw(jd_tt sun_altitude)} if $e->{$key};
    }
    return %got;
}

my $rows = 0;
open my $fh, '<', $file or croak "$file: $!";
chomp( my @lines = grep {/\Alocal_solar_eclipse\t/msx} <$fh> );
close $fh or croak "$file: $!";
for my $line (@lines) {
    my ( undef, $name, @args ) = split /\t/msx, $line;
    my @input = splice @args, 0, 5;
    my ( $o, undef, $tolerance, $x ) = @args;
    my %values = values_of( scalar local_solar_eclipse(@input) );
    my $got    = $values{$name};
    $rows++;
    ok( defined $got
            && abs( $got - $o ) <= $tolerance
            && abs( $got - $x ) <= $tolerance + abs( $x - $o ),
        "row $rows $name"
        )
        || diag($line);
}
cmp_ok( $rows, q{>}, 50, 'reference rows' );

my $error = dies { local_solar_eclipse( 2460409.26, 69.0, 1.6, 0.0, 0.0 ) };
isa_ok( $error, ['Math::RiceMath::Sky::Error::InvalidInput'], 'bad latitude' );
like( dies { local_solar_eclipse(1) }, qr/expected[ ]5[ ]arguments/msx, 'argument count' );

done_testing;

1;
