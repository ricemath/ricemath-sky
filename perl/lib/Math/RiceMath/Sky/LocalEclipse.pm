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
    my ( $has_eclipse, $has_second, $has_third, $kind, $max_jd, $max_alt, $magnitude, $ratio, @c )
        = unpack 'l4 d12', $buffer;
    return if !$has_eclipse;
    my $contact = sub { return { jd_tt => $_[0], sun_altitude => $_[1] } };
    return {
        kind           => $kind,
        maximum        => $contact->( $max_jd, $max_alt ),
        magnitude      => $magnitude,
        moon_sun_ratio => $ratio,
        first_contact  => $contact->( @c[ 0, 1 ] ),
        second_contact => $has_second ? $contact->( @c[ 2, 3 ] ) : undef,
        third_contact  => $has_third  ? $contact->( @c[ 4, 5 ] ) : undef,
        fourth_contact => $contact->( @c[ 6, 7 ] ),
    };
}

1;

__END__

=head1 NAME

Math::RiceMath::Sky::LocalEclipse - local circumstances of a solar eclipse

=head1 SYNOPSIS

    use Math::RiceMath::Sky::LocalEclipse qw(local_solar_eclipse);
    my $e = local_solar_eclipse( 2460409.26, 69.0, 0.5721, -1.6895, 150.0 );

=head1 FUNCTIONS

=head2 local_solar_eclipse

C<( $jd_tt, $delta_t, $latitude, $longitude, $height_m )>: TT Julian day near the eclipse,
TT - UT1 in seconds, radians (longitude east positive), metres. Returns C<undef> when the disks
do not overlap within C<jd_tt> +/- 0.25 day. Otherwise returns a hash reference with C<kind>
(0 partial, 1 annular, 2 total), C<magnitude>, C<moon_sun_ratio>, and the contacts C<maximum>,
C<first_contact>, C<second_contact>, C<third_contact> (both C<undef> for a partial eclipse) and
C<fourth_contact>, each with C<jd_tt> and C<sun_altitude> (radians, no refraction).
A bad input throws C<Math::RiceMath::Sky::Error::InvalidInput>.

Example (the inputs of the synopsis):

    my $e = local_solar_eclipse( 2460409.26, 69.0, 0.5721, -1.6895, 150.0 );
    printf "magnitude %.3f\n", $e->{magnitude} if defined $e;

=cut
