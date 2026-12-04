package Math::RiceMath::Sky::FFI;

use strict;
use warnings;

use Exporter 'import';
use File::Basename ();
use File::Spec     ();
use Math::RiceMath::Sky::Error;

our $VERSION   = '0.1.0';
our @EXPORT_OK = qw(ffi library_path record_class fields_of);

my $DOUBLE = 'double';
my %LAYOUT = (
    Equatorial           => [ $DOUBLE => 'right_ascension', $DOUBLE => 'declination' ],
    Horizontal           => [ $DOUBLE => 'azimuth',         $DOUBLE => 'altitude' ],
    Nutation             => [ $DOUBLE => 'longitude',       $DOUBLE => 'obliquity' ],
    Observer             => [ $DOUBLE => 'rho_sin',         $DOUBLE => 'rho_cos' ],
    Ecliptic             => [ $DOUBLE => 'longitude',       $DOUBLE => 'latitude' ],
    HourAngleDeclination => [ $DOUBLE => 'hour_angle',      $DOUBLE => 'declination' ],
    Galactic             => [ $DOUBLE => 'longitude',       $DOUBLE => 'latitude' ],
    DayEvents            => [
        $DOUBLE => 'rise',
        $DOUBLE => 'transit',
        $DOUBLE => 'set',
        sint32  => 'has_rise',
        sint32  => 'has_transit',
        sint32  => 'has_set',
    ],
    CalendarDate => [ sint32 => 'year', uint32 => 'month', $DOUBLE => 'day' ],
    SunPosition  => [
        $DOUBLE => 'true_longitude',
        $DOUBLE => 'apparent_longitude',
        $DOUBLE => 'distance',
        $DOUBLE => 'right_ascension',
        $DOUBLE => 'declination',
    ],
    MoonPosition => [
        $DOUBLE => 'longitude',
        $DOUBLE => 'latitude',
        $DOUBLE => 'distance',
        $DOUBLE => 'parallax',
        $DOUBLE => 'apparent_longitude',
        $DOUBLE => 'right_ascension',
        $DOUBLE => 'declination',
    ],
    MoonIllumination =>
        [ $DOUBLE => 'elongation', $DOUBLE => 'phase_angle', $DOUBLE => 'illuminated_fraction' ],
    MoonQuarter  => [ sint32  => 'quarter',   $DOUBLE => 'jd_tt' ],
    MonthDay     => [ uint32  => 'month',     uint32  => 'day' ],
    ShadowRadii  => [ $DOUBLE => 'umbra',     $DOUBLE => 'penumbra' ],
    MoonApsis    => [ sint32  => 'perigee',   $DOUBLE => 'jd_tt', $DOUBLE => 'distance' ],
    MoonNode     => [ sint32  => 'ascending', $DOUBLE => 'jd_tt' ],
    LunarEclipse => [
        sint32  => 'kind',
        $DOUBLE => 'jd_tt',
        $DOUBLE => 'separation',
        $DOUBLE => 'umbral_magnitude',
        $DOUBLE => 'penumbral_magnitude',
    ],
    SolarEclipse => [ sint32 => 'kind', $DOUBLE => 'jd_tt', $DOUBLE => 'axis_distance' ],
    Detail       => [
        sint32        => 'code',
        uint32        => 'set',
        uint64        => 'expected',
        uint64        => 'found',
        uint64        => 'index',
        $DOUBLE       => 'expected_value',
        $DOUBLE       => 'found_value',
        'string(32)'  => 'field',
        'string(128)' => 'reason',
    ],
);

# The record classes are made on first use, so that this file compiles
# without FFI::Platypus. Each class has its own `define`, because
# record_layout_1 reads the package of its caller.
{

    package Math::RiceMath::Sky::Rec::Equatorial;    ## no critic (Modules::ProhibitMultiplePackages) -- C record layout

    sub define {
        require FFI::Platypus::Record;
        return FFI::Platypus::Record::record_layout_1( @{ $LAYOUT{Equatorial} } );
    }
}
{

    package Math::RiceMath::Sky::Rec::Horizontal;    ## no critic (Modules::ProhibitMultiplePackages) -- C record layout

    sub define {
        require FFI::Platypus::Record;
        return FFI::Platypus::Record::record_layout_1( @{ $LAYOUT{Horizontal} } );
    }
}
{

    package Math::RiceMath::Sky::Rec::Nutation;      ## no critic (Modules::ProhibitMultiplePackages) -- C record layout

    sub define {
        require FFI::Platypus::Record;
        return FFI::Platypus::Record::record_layout_1( @{ $LAYOUT{Nutation} } );
    }
}
{

    package Math::RiceMath::Sky::Rec::Observer;      ## no critic (Modules::ProhibitMultiplePackages) -- C record layout

    sub define {
        require FFI::Platypus::Record;
        return FFI::Platypus::Record::record_layout_1( @{ $LAYOUT{Observer} } );
    }
}
{

    package Math::RiceMath::Sky::Rec::Ecliptic;      ## no critic (Modules::ProhibitMultiplePackages) -- C record layout

    sub define {
        require FFI::Platypus::Record;
        return FFI::Platypus::Record::record_layout_1( @{ $LAYOUT{Ecliptic} } );
    }
}
{

    package Math::RiceMath::Sky::Rec::HourAngleDeclination;    ## no critic (Modules::ProhibitMultiplePackages) -- C record layout

    sub define {
        require FFI::Platypus::Record;
        return FFI::Platypus::Record::record_layout_1( @{ $LAYOUT{HourAngleDeclination} } );
    }
}
{

    package Math::RiceMath::Sky::Rec::Galactic;                ## no critic (Modules::ProhibitMultiplePackages) -- C record layout

    sub define {
        require FFI::Platypus::Record;
        return FFI::Platypus::Record::record_layout_1( @{ $LAYOUT{Galactic} } );
    }
}
{

    package Math::RiceMath::Sky::Rec::DayEvents;               ## no critic (Modules::ProhibitMultiplePackages) -- C record layout

    sub define {
        require FFI::Platypus::Record;
        return FFI::Platypus::Record::record_layout_1( @{ $LAYOUT{DayEvents} } );
    }
}
{

    package Math::RiceMath::Sky::Rec::Detail;                  ## no critic (Modules::ProhibitMultiplePackages) -- C record layout

    sub define {
        require FFI::Platypus::Record;
        return FFI::Platypus::Record::record_layout_1( @{ $LAYOUT{Detail} } );
    }
}

{

    package Math::RiceMath::Sky::Rec::CalendarDate;            ## no critic (Modules::ProhibitMultiplePackages) -- C record layout

    sub define {
        require FFI::Platypus::Record;
        return FFI::Platypus::Record::record_layout_1( @{ $LAYOUT{CalendarDate} } );
    }
}
{

    package Math::RiceMath::Sky::Rec::SunPosition;             ## no critic (Modules::ProhibitMultiplePackages) -- C record layout

    sub define {
        require FFI::Platypus::Record;
        return FFI::Platypus::Record::record_layout_1( @{ $LAYOUT{SunPosition} } );
    }
}
{

    package Math::RiceMath::Sky::Rec::MoonPosition;            ## no critic (Modules::ProhibitMultiplePackages) -- C record layout

    sub define {
        require FFI::Platypus::Record;
        return FFI::Platypus::Record::record_layout_1( @{ $LAYOUT{MoonPosition} } );
    }
}
{

    package Math::RiceMath::Sky::Rec::MoonIllumination;        ## no critic (Modules::ProhibitMultiplePackages) -- C record layout

    sub define {
        require FFI::Platypus::Record;
        return FFI::Platypus::Record::record_layout_1( @{ $LAYOUT{MoonIllumination} } );
    }
}
{

    package Math::RiceMath::Sky::Rec::MoonQuarter;             ## no critic (Modules::ProhibitMultiplePackages) -- C record layout

    sub define {
        require FFI::Platypus::Record;
        return FFI::Platypus::Record::record_layout_1( @{ $LAYOUT{MoonQuarter} } );
    }
}
{

    package Math::RiceMath::Sky::Rec::MonthDay;                ## no critic (Modules::ProhibitMultiplePackages) -- C record layout

    sub define {
        require FFI::Platypus::Record;
        return FFI::Platypus::Record::record_layout_1( @{ $LAYOUT{MonthDay} } );
    }
}
{

    package Math::RiceMath::Sky::Rec::ShadowRadii;             ## no critic (Modules::ProhibitMultiplePackages) -- C record layout

    sub define {
        require FFI::Platypus::Record;
        return FFI::Platypus::Record::record_layout_1( @{ $LAYOUT{ShadowRadii} } );
    }
}
{

    package Math::RiceMath::Sky::Rec::MoonApsis;               ## no critic (Modules::ProhibitMultiplePackages) -- C record layout

    sub define {
        require FFI::Platypus::Record;
        return FFI::Platypus::Record::record_layout_1( @{ $LAYOUT{MoonApsis} } );
    }
}
{

    package Math::RiceMath::Sky::Rec::MoonNode;                ## no critic (Modules::ProhibitMultiplePackages) -- C record layout

    sub define {
        require FFI::Platypus::Record;
        return FFI::Platypus::Record::record_layout_1( @{ $LAYOUT{MoonNode} } );
    }
}
{

    package Math::RiceMath::Sky::Rec::LunarEclipse;            ## no critic (Modules::ProhibitMultiplePackages) -- C record layout

    sub define {
        require FFI::Platypus::Record;
        return FFI::Platypus::Record::record_layout_1( @{ $LAYOUT{LunarEclipse} } );
    }
}
{

    package Math::RiceMath::Sky::Rec::SolarEclipse;            ## no critic (Modules::ProhibitMultiplePackages) -- C record layout

    sub define {
        require FFI::Platypus::Record;
        return FFI::Platypus::Record::record_layout_1( @{ $LAYOUT{SolarEclipse} } );
    }
}

sub record_class { return "Math::RiceMath::Sky::Rec::$_[0]" }

sub fields_of {
    my ($name) = @_;
    my @pairs = @{ $LAYOUT{$name} };
    return map { $pairs[ 2 * $_ + 1 ] } 0 .. $#pairs / 2;
}

sub library_path {
    my $lib  = 'libricemath_sky_capi.' . ( $^O eq 'darwin' ? 'dylib' : 'so' );
    my $here = File::Basename::dirname( File::Spec->rel2abs(__FILE__) );
    my $root = File::Spec->catdir( $here, ( File::Spec->updir ) x 5 );
    my $env  = $ENV{RICEMATH_SKY_LIB};
    my $dflt = File::Spec->catfile( $root, 'target', 'release', $lib );
    return $env if defined $env && length $env && -f $env;
    return $dflt if -f $dflt && !( defined $env && length $env );
    Math::RiceMath::Sky::Error::LibraryNotFound->throw(
        kind_name => 'library_not_found',
        reason    => "RICEMATH_SKY_LIB=" . ( $env // q{(unset)} ) . "; fallback=$dflt",
    );
    return;
}

my $FFI;

sub ffi {
    return $FFI if $FFI;
    require FFI::Platypus;
    FFI::Platypus->VERSION('2.00');
    my $ffi = FFI::Platypus->new( api => 2, lib => [ library_path() ] );
    for my $name ( sort keys %LAYOUT ) {
        record_class($name)->can('define')->();
        $ffi->type( 'record(' . record_class($name) . ')' => "rec_$name" );
    }
    $ffi->type( '(opaque,double,opaque)->int' => 'body_fn' );
    $FFI = $ffi;
    return $FFI;
}

1;

__END__

=head1 NAME

Math::RiceMath::Sky::FFI - internal FFI::Platypus plumbing

=head1 DESCRIPTION

Internal. It finds the C library, defines the record classes of the result
structs and of the error detail, and gives the shared FFI::Platypus object.
FFI::Platypus loads on the first call of C<ffi>.

=head1 FUNCTIONS

=head2 library_path

The library file: the path in C<RICEMATH_SKY_LIB>, else
F<target/release/libricemath_sky_capi.so> (C<.dylib> on macOS) under the
repository root. It throws C<Math::RiceMath::Sky::Error::LibraryNotFound>
that names both places when neither exists.

=head2 ffi

The shared FFI::Platypus object (C<< api => 2 >>) with the record types.

=head2 record_class

The record class of a layout name.

=head2 fields_of

The field names of a layout, in order.

=cut
