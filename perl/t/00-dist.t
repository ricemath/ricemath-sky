use strict;
use warnings;
use Test2::V0;
use File::Find ();
use File::Spec ();
use FindBin ();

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

open my $fh, '<', File::Spec->catfile( $root, 'MANIFEST' ) or die "MANIFEST: $!";
my %listed = map { s/\s+\z//msx; $_ => 1 } grep { /\S/msx } <$fh>;
close $fh;

# Build artefacts of a local "perl Makefile.PL" are not dist files.
my @missing_in_manifest = grep { !$listed{$_} } sort keys %on_disk;
my @missing_on_disk     = grep { !$on_disk{$_} } sort keys %listed;
is( \@missing_in_manifest, [], 'every file of perl/ is in MANIFEST' );
is( \@missing_on_disk,     [], 'every MANIFEST line exists' );

my $cargo = File::Spec->catfile( $root, File::Spec->updir, 'Cargo.toml' );
open my $cfh, '<', $cargo or die "Cargo.toml: $!";
my $cargo_version;
while ( my $line = <$cfh> ) {
    if ( $line =~ /^version\s*=\s*"([^"]+)"/msx ) { $cargo_version = $1; last; }
}
close $cfh;

require_ok('Math::RiceMath::Sky');
is( $Math::RiceMath::Sky::VERSION, $cargo_version, '$VERSION equals the Cargo.toml version' );

done_testing;
