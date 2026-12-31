package main;
use strict;
use warnings;
use Carp qw(croak);
use Test2::V0;
use FindBin             ();
use File::Spec          ();
use Math::RiceMath::Sky qw(sun_times);

# Given generated clock-day rows, when sun_times runs, then all events match their tolerance.
my $path = File::Spec->catfile( $FindBin::Bin, '..', '..', 'tests', 'data', 'whole_task.tsv' );
open my $fh, '<', $path or croak "$path: $!";
my @lines = <$fh>;
close $fh;
my $checked = 0;
for my $line (@lines) {
    next if $line !~ /^sun_times\t/msx;
    chomp $line;
    my ( undef, $field, @rest ) = split /\t/msx, $line;
    my @args = @rest[ 0 .. 5 ];
    my $got  = sun_times(@args);
    if ( $rest[6] eq '-' ) {
        is( $got->{ 'has_' . $field }, 0, "$field is absent" );
        ok( $got->{$field} != $got->{$field}, "$field is NaN" );
    }
    else {
        is( $got->{ 'has_' . $field }, 1, "$field exists" );
        ok( abs( $got->{$field} - $rest[6] ) <= $rest[7], "$field within tolerance" );
    }
    $checked++;
}
is( $checked, 45, 'all generated rows replayed' );

# Given polar days and invalid input, when called, then length, kind and typed error agree.
for my $case ( [ 6, 1, 24 ], [ 12, 2, 0 ] ) {
    my $got = sun_times( 2026, $case->[0], 21, 1, 69.65, 18.96 );
    is( $got->{kind},       $case->[1], 'polar kind' );
    is( $got->{day_length}, $case->[2], 'polar length' );
}
my $err = dies { sun_times( 2026, 2, 31, 0, 0, 0 ) };
isa_ok( $err, ['Math::RiceMath::Sky::Error::InvalidInput'] );
is( $err->field, 'day', 'date validation' );
done_testing;
1;
