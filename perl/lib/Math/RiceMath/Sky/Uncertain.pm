package Math::RiceMath::Sky::Uncertain;

use strict;
use warnings;

use Carp                     qw(carp croak);
use Scalar::Util             qw(blessed looks_like_number);
use Math::RiceMath::Sky::FFI qw(ffi record_class fields_of);

our $VERSION = 'v0.1.2';

# name => [ number of measured inputs, output names (a record name gives its fields) ].
# The measured inputs are the last arguments; any earlier ones stay plain numbers.
my %SPEC = (
    julian_day                       => [ 1, ['value'] ],
    delta_t                          => [ 1, ['value'] ],
    sun_position                     => [ 1, 'SunPosition' ],
    moon_illumination                => [ 1, 'MoonIllumination' ],
    illuminated_fraction             => [ 1, ['value'] ],
    angular_separation               => [ 4, ['value'] ],
    mean_obliquity                   => [ 1, ['value'] ],
    nutation                         => [ 1, 'Nutation' ],
    ecliptic_to_equatorial           => [ 3, 'Equatorial' ],
    equatorial_to_ecliptic           => [ 3, 'Ecliptic' ],
    equatorial_to_horizontal         => [ 3, 'Horizontal' ],
    horizontal_to_equatorial         => [ 3, 'HourAngleDeclination' ],
    parallactic_angle                => [ 3, ['value'] ],
    greenwich_mean_sidereal_time     => [ 1, ['value'] ],
    greenwich_apparent_sidereal_time => [ 2, ['value'] ],
    precess_equatorial               => [ 4, 'Equatorial' ],
    equatorial_to_galactic           => [ 2, 'Galactic' ],
    galactic_to_equatorial           => [ 2, 'Equatorial' ],
    phase_angle                      => [ 3, ['value'] ],
    bright_limb_angle                => [ 4, ['value'] ],
    moon_topocentric                 => [ 5, 'Equatorial' ],
    moon_horizontal                  => [ 5, 'Horizontal' ],
    geocentric_observer              => [ 2, 'Observer' ],
    topocentric_equatorial           => [ 6, 'Equatorial' ],
    refraction_from_apparent         => [ 3, ['value'] ],
    refraction_from_true             => [ 3, ['value'] ],
    equation_of_time                 => [ 1, ['value'] ],
    sun_hour_angle                   => [ 3, ['value'] ],
    sun_horizontal                   => [ 4, 'Horizontal' ],
    tt_from_ut1                      => [ 2, ['value'] ],
    ut1_from_tt                      => [ 2, ['value'] ],
    jd_from_unix                     => [ 1, ['value'] ],
    unix_from_jd                     => [ 1, ['value'] ],
    moon_position                    => [ 1, 'MoonPosition' ],
    lunar_shadow_radii               => [ 1, [qw(umbra penumbra)] ],
    next_moon_quarter                => [ 1, ['jd_tt'] ],
    next_moon_apsis                  => [ 1, ['jd_tt'] ],
    next_moon_node                   => [ 1, ['jd_tt'] ],
    next_lunar_eclipse               => [ 1, ['jd_tt'] ],
    next_solar_eclipse               => [ 1, ['jd_tt'] ],
    next_solar_longitude             => [ 2, ['value'] ],
);

my $NOTE_NEAR_LIMIT  = 1;
my $NOTE_UNAVAILABLE = 2;

sub has_uncertain {
    my ($name) = @_;
    return exists $SPEC{$name};
}

sub _outputs {
    my ($spec) = @_;
    return ref $spec ? @{$spec} : fields_of($spec);
}

# One argument: a plain number, or a record { value => ..., std_dev => ... }.
sub _split {
    my ( $name, $label, $arg ) = @_;
    if ( !ref $arg ) {
        return ( $arg, 0 );
    }
    if ( blessed $arg && ( $arg->isa('Math::RiceMath::Uncertain') || ref($arg) =~ /Uncertain/msx ) )
    {
        croak "$name: argument $label is a RiceMath Uncertain object. "
            . 'Its correlations with the other inputs would be lost. '
            . 'Pass a { value => ..., std_dev => ... } record and use the returned '
            . 'gradient with your own correlation matrix';
    }
    croak "$name: argument $label must be a number or a { value => ..., std_dev => ... } record"
        if ref $arg ne 'HASH';
    croak "$name: argument $label needs a numeric value"
        if !defined $arg->{value} || !looks_like_number( $arg->{value} );
    croak "$name: argument $label needs a numeric std_dev (a number from 0 up)"
        if !defined $arg->{std_dev} || !looks_like_number( $arg->{std_dev} );
    return ( $arg->{value}, $arg->{std_dev} );
}

# Returns a code ref that runs the uncertain form. $throw throws the structured error of a detail.
sub make {
    my ( $name, $c_name, $names, $types, $throw ) = @_;
    my ( $n, $outspec ) = @{ $SPEC{$name} };
    my @outs  = _outputs($outspec);
    my $m     = @outs;
    my $plain = @{$names} - $n;
    my $function;
    return sub {
        croak "$name: expected " . scalar( @{$names} ) . ' arguments' if @_ != @{$names};
        my @args = @_;
        my @lead = splice @args, 0, $plain;
        my ( @x, @u );
        for my $i ( 0 .. $n - 1 ) {
            my ( $v, $s ) = _split( $name, $names->[ $plain + $i ], $args[$i] );
            push @x, $v;
            push @u, $s;
        }
        my $ffi = ffi();
        $function //= $ffi->function(
            $c_name => [
                @{$types}[ 0 .. $plain - 1 ],
                "double[$n]", "double[$n]", 'opaque',
                "double[$m]", "double[$m]", "sint32[$m]", 'double[' . ( $m * $n ) . ']',
                'rec_Detail*'
            ] => 'int'
        );
        my $detail = record_class('Detail')->new;
        my ( @ov, @os, @on, @og );
        @ov = (0) x $m;
        @os = (0) x $m;
        @on = (0) x $m;
        @og = (0) x ( $m * $n );
        my $code = $function->( @lead, \@x, \@u, undef, \@ov, \@os, \@on, \@og, $detail );
        $throw->($detail) if $code != 0;
        my ( %result, %unavailable );

        for my $k ( 0 .. $m - 1 ) {
            my $kind = $on[$k] & 255;
            my $at   = ( $on[$k] >> 8 ) - 1;
            my $in   = $at >= 0 ? $names->[ $plain + $at ] : q{};
            if ( $kind == $NOTE_UNAVAILABLE ) {
                $unavailable{ $outs[$k] } = 'no single slope with respect to ' . $in;
                $result{ $outs[$k] }
                    = { value => undef, std_dev => undef, gradient => undef };
                next;
            }
            carp "$name: near_limit: input $in is near a limit" if $kind == $NOTE_NEAR_LIMIT;
            $result{ $outs[$k] } = {
                value    => $ov[$k],
                std_dev  => $os[$k],
                gradient => [ @og[ $k * $n .. $k * $n + $n - 1 ] ],
            };
        }
        if ( $m == 1 && $outs[0] eq 'value' ) {
            my $one = $result{value};
            $one->{unavailable} = {%unavailable} if %unavailable;
            return $one;
        }
        $result{unavailable} = \%unavailable if %unavailable;
        return \%result;
    };
}

1;

__END__

=head1 NAME

Math::RiceMath::Sky::Uncertain - internal: the measured form of the Sky functions

=head1 DESCRIPTION

Internal. A function of L<Math::RiceMath::Sky> that gets a C<{ value =E<gt> ..., std_dev =E<gt> ... }>
record in place of a number calls the C<_propagate> export of the C library. Inputs are independent.
It returns C<value>, C<std_dev> and C<gradient> for each output.

=head2 has_uncertain

C<has_uncertain($name)> is true when the named function has a measured form. Example:
C<has_uncertain('next_solar_longitude')>. The name is a function name string; an unknown name
gives false and no error is raised. It takes no unit (degree, radian or day) value.

=head2 make

C<make($name, $c_name, $names, $types, $throw)> returns a code ref for the measured form.
Example: C<< $f->({ value => 2451545.0, std_dev => 0.5 }) >>. Values keep their plain units
(radians, degrees or Julian days). C<std_dev> uses the same unit and must be finite and in the
range 0 or more, or the call raises an error.

=cut
