package Math::RiceMath::Sky::LocalEclipse;

use strict;
use warnings;

use Carp qw(croak);
use Exporter 'import';
use Math::RiceMath::Sky      ();
use Math::RiceMath::Sky::FFI qw(ffi record_class);

our $VERSION   = 'v0.1.1';
our @EXPORT_OK = qw(local_solar_eclipse);

# Size of rm_sky_local_eclipse (four int32, twelve doubles).
my $SIZE = 112;

sub local_solar_eclipse {
    my @args = @_;
    croak 'local_solar_eclipse: expected 5 arguments' if @args != 5;
    my @types    = ( ('double') x 5, 'opaque', 'rec_Detail*' );
    my $function = ffi()->function( 'rm_sky_local_solar_eclipse' => \@types => 'int' );
    require FFI::Platypus::Buffer;
    my $buffer = "\0" x $SIZE;
    my ($ptr)  = FFI::Platypus::Buffer::scalar_to_buffer($buffer);
    my $detail = record_class('Detail')->new;

    if ( $function->( @args, $ptr, $detail ) != 0 ) {
        Math::RiceMath::Sky::_throw_args($detail);    ## no critic (Subroutines::ProtectPrivateSubs) -- same distribution
    }
    my ( $has_eclipse, $has_second, $has_third, $kind, @values ) = unpack 'l4 d12', $buffer;
    return if !$has_eclipse;
    my ( $max_jd, $max_alt, $magnitude, $ratio, @contacts ) = @values;
    my $contact = sub {
        my ( $jd_tt, $altitude ) = @_;
        return { jd_tt => $jd_tt, sun_altitude => $altitude };
    };
    return {
        kind           => $kind,
        maximum        => $contact->( $max_jd, $max_alt ),
        magnitude      => $magnitude,
        moon_sun_ratio => $ratio,
        first_contact  => $contact->( @contacts[ 0, 1 ] ),
        second_contact => $has_second ? $contact->( @contacts[ 2, 3 ] ) : undef,
        third_contact  => $has_third  ? $contact->( @contacts[ 4, 5 ] ) : undef,
        fourth_contact => $contact->( @contacts[ 6, 7 ] ),
    };
}

1;

__END__

=head1 NAME

Math::RiceMath::Sky::LocalEclipse - local circumstances of a solar eclipse

=head1 SYNOPSIS

    use Math::RiceMath::Sky::LocalEclipse qw(local_solar_eclipse);
    my $e = local_solar_eclipse( 2460409.26, 69.0, 0.5721, -1.6895, 150.0 );
    printf "%.4f\n", $e->{magnitude} if $e;

=head1 DESCRIPTION

Contact times and magnitude of a solar eclipse for one observer, through the C library.
Nothing is exported by default.

=head1 FUNCTIONS

=head2 local_solar_eclipse

C<local_solar_eclipse( $jd_tt, $delta_t, $latitude, $longitude, $height_m )>. C<jd_tt> is a TT
Julian day near the eclipse, within 365250 days of J2000.0. C<delta_t> is TT - UT1 in seconds.
C<latitude> (geodetic, north positive) and C<longitude> (east positive) are radians.
C<height_m> is in metres, from -10000 to 100000.

Returns C<undef> (an empty list in list context) when the disks do not overlap for the
observer within C<jd_tt> +/- 0.25 day. Otherwise returns a hash reference with C<kind>
(0 partial, 1 annular, 2 total), C<maximum>, C<magnitude> (fraction of the Sun diameter
covered), C<moon_sun_ratio> (Moon diameter over Sun diameter), C<first_contact>,
C<second_contact>, C<third_contact> and C<fourth_contact>. The second and third contacts are
C<undef> for a partial eclipse. Each contact and C<maximum> is a hash reference with C<jd_tt>
(TT Julian day) and C<sun_altitude> (radians, without refraction; negative below the horizon).

A bad input throws C<Math::RiceMath::Sky::Error::InvalidInput>. C<NoConvergence> means that a
contact is outside the search window.

Example:

    my $e = local_solar_eclipse( 2460409.26, 69.0, 0.5721, -1.6895, 150.0 );
    printf "first contact %.4f\n", $e->{first_contact}{jd_tt} if $e;

=cut
