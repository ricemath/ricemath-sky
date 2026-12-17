package main;

use strict;
use warnings;
use Carp qw(croak);
use Test2::V0;
use File::Spec ();
use FindBin    ();

use Math::RiceMath::Sky::FFI          ();
use Math::RiceMath::Sky::LocalEclipse qw(local_solar_eclipse);

my $native_reason;
if ( !eval { require FFI::Platypus; 1 } ) {
    $native_reason = 'FFI::Platypus is not installed';
}
elsif ( !eval { Math::RiceMath::Sky::FFI::library_path(); 1 } ) {
    $native_reason = 'no native library found: set RICEMATH_SKY_LIB';
}
plan( skip_all => $native_reason ) if defined $native_reason;

# The references of the Rust test tests/local_solar_eclipse.rs, with its tolerances.
my $file = File::Spec->catfile( $FindBin::Bin, File::Spec->updir, File::Spec->updir,
    qw(tests reference local_solar_eclipse.tsv) );
plan( skip_all => 'repository checkout required' ) if !-e $file;

my %contact_of = (
    max => 'maximum',
    c1  => 'first_contact',
    c2  => 'second_contact',
    c3  => 'third_contact',
    c4  => 'fourth_contact',
);

sub value_of {
    my ( $e, $name ) = @_;
    return $e ? $e->{kind} + 1 : 0 if $name eq 'kind';
    return                         if !$e;
    return $e->{magnitude}         if $name eq 'magnitude';
    return $e->{moon_sun_ratio}    if $name eq 'ratio';
    my ( $point, $altitude ) = $name =~ /\A(max|c[1-4])(_alt)?\z/msx;
    my $contact = defined $point ? $e->{ $contact_of{$point} } : undef;
    return if !$contact;
    return $contact->{ $altitude ? 'sun_altitude' : 'jd_tt' };
}

my $rows = 0;
open my $fh, '<', $file or croak "$file: $!";
chomp( my @lines = grep {/\Alocal_solar_eclipse\t/msx} <$fh> );
close $fh or croak "$file: $!";
for my $line (@lines) {
    my ( undef, $name, @args ) = split /\t/msx, $line;
    my @input = splice @args, 0, 5;
    my ( $o, undef, $tolerance, $x ) = @args;
    my $got = value_of( scalar local_solar_eclipse(@input), $name );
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
