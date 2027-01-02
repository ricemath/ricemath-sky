package main;

use strict;
use warnings;
use Test2::V0;
use Math::RiceMath::Sky qw(mean_obliquity greenwich_mean_sidereal_time illuminated_fraction
    tt_from_ut1 ut1_from_tt
    mean_obliquity_batch greenwich_mean_sidereal_time_batch illuminated_fraction_batch
    tt_from_ut1_batch ut1_from_tt_batch);

# name | batch call | scalar call | number of arrays | first valid input | invalid input
my @CASES = (
    [ 'mean_obliquity',               \&mean_obliquity_batch,               \&mean_obliquity,               1, 2451545.0, 1e30 ],
    [ 'greenwich_mean_sidereal_time', \&greenwich_mean_sidereal_time_batch, \&greenwich_mean_sidereal_time, 1, 2451545.0, 9**9**9 ],
    [ 'illuminated_fraction',         \&illuminated_fraction_batch,         \&illuminated_fraction,         1, 0.5,       9**9**9 ],
    [ 'tt_from_ut1',                  \&tt_from_ut1_batch,                  \&tt_from_ut1,                  2, 2451545.0, 9**9**9 ],
    [ 'ut1_from_tt',                  \&ut1_from_tt_batch,                  \&ut1_from_tt,                  2, 2451545.0, 9**9**9 ],
);

sub bits {
    my ($value) = @_;
    return unpack 'H*', pack 'd>', $value;
}

sub scalar_bits {
    my ( $scalar, $in, $i ) = @_;
    return bits( $scalar->( map { $_->[$i] } @{$in} ) );
}

sub inputs {
    my ( $count, $start, $length ) = @_;
    my @first = map { $start + 0.01 * $_ } 0 .. $length - 1;
    return $count == 1 ? ( \@first ) : ( \@first, [ map { 69.0 + 0.001 * $_ } 0 .. $length - 1 ] );
}

for my $case (@CASES) {
    my ( $name, $batch, $scalar, $count, $start, $bad ) = @{$case};

    # Given valid inputs of each length, the batch result has the same bits as the scalar call.
    for my $length ( 0, 1, 64, 65 ) {
        my @in = inputs( $count, $start, $length );
        my ( $out, $error ) = $batch->(@in);
        is( scalar @{$out}, $length, "$name: length $length" );
        is( $error, undef, "$name: no error for length $length" );
        my @want = map { scalar_bits( $scalar, \@in, $_ ) } 0 .. $length - 1;
        is( [ map { bits($_) } @{$out} ], \@want, "$name: bits equal for length $length" );
    }

    # Given one invalid element, it is NaN and the first error carries its index.
    my @in = inputs( $count, $start, 5 );
    $in[0][3] = $bad;
    my ( $out, $error ) = $batch->(@in);
    ok( $out->[3] != $out->[3], "$name: invalid element is NaN" );
    isa_ok( $error, ['Math::RiceMath::Sky::Error::InvalidInput'], "$name: error class" );
    is( $error->index, 3, "$name: index of the invalid element" );
    for my $i ( 0, 1, 2, 4 ) {
        is( bits( $out->[$i] ), bits( $scalar->( map { $_->[$i] } @in ) ), "$name: valid element $i" );
    }
}

done_testing;

1;
