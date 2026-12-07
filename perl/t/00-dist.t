package main;

use strict;
use warnings;
use Carp qw(croak);
use Test2::V0;
use File::Find ();
use File::Spec ();
use FindBin    ();

my $root = File::Spec->catdir( $FindBin::Bin, File::Spec->updir );

my %on_disk;
File::Find::find(
    {   no_chdir => 1,
        wanted   => sub {
            return if -d $_;
            my $rel = File::Spec->abs2rel( $_, $root );
            $rel =~ s{\\}{/}gmsx;
            $on_disk{$rel} = 1;
        },
    },
    $root,
);

open my $fh, '<', File::Spec->catfile( $root, 'MANIFEST' ) or croak "MANIFEST: $!";
my %listed;
while ( my $line = <$fh> ) {
    $line =~ s/\s+\z//msx;
    next if $line !~ /\S/msx;
    $listed{$line} = 1;
}
close $fh;

my @missing_in_manifest = grep { !$listed{$_} } sort keys %on_disk;
my @missing_on_disk     = grep { !$on_disk{$_} } sort keys %listed;
is( \@missing_in_manifest, [], 'every file of perl/ is in MANIFEST' );
is( \@missing_on_disk,     [], 'every MANIFEST line exists' );

my $cargo = File::Spec->catfile( $root, File::Spec->updir, 'Cargo.toml' );
open my $cfh, '<', $cargo or croak "Cargo.toml: $!";
my $cargo_version;
while ( my $line = <$cfh> ) {
    if ( $line =~ /^version\s*=\s*"([^"]+)"/msx ) { $cargo_version = $1; last; }
}
close $cfh;

ok( lives { require Math::RiceMath::Sky; }, 'module loads' );
is( $Math::RiceMath::Sky::VERSION, $cargo_version, '$VERSION equals the Cargo.toml version' );

done_testing;

1;
