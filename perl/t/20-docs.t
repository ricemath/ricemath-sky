package main;

use strict;
use warnings;
use Carp qw(croak);
use Test2::V0;
use File::Spec ();
use FindBin    ();
use Math::RiceMath::Sky;

my $root = File::Spec->catdir( $FindBin::Bin, File::Spec->updir, File::Spec->updir );

sub read_text {
    my ($path) = @_;
    open my $fh, '<', $path or croak "$path: $!";
    local $/ = undef;
    my $text = <$fh>;
    close $fh or croak "$path: $!";
    return $text;
}

my $document = read_text( File::Spec->catfile( $root, 'docs', 'perl.md' ) );
my $example  = File::Spec->catfile( $root, 'perl', 'examples', 'example.pl' );
my ($code)   = $document =~ / ^```perl\n (.*?) ^```\s*$ /gmsx;
is( $code, read_text($example), 'Perl block equals the example script' );

my $marker         = '<!-- expected output of perl/examples/example.pl -->';
my ($after_marker) = $document                =~ /\Q$marker\E(.*)/msx;
my ($expected)     = ( $after_marker // q{} ) =~ / \A\s*```text\n (.*?) ^```\s*$ /gmsx;
ok( defined $expected, 'expected output marker has a text block' );
open my $run, '-|', $^X, '-I' . File::Spec->catdir( $root, 'perl', 'lib' ), $example
    or croak "run example: $!";
my $actual = do { local $/ = undef; <$run> };
ok( close($run), 'example exits successfully' );
is( $actual, $expected, 'example output equals the documented text block' );
my @actual_lines   = split /\n/msx, $actual   // q{}, -1;
my @expected_lines = split /\n/msx, $expected // q{}, -1;
my $last_index     = $#actual_lines > $#expected_lines ? $#actual_lines : $#expected_lines;

for my $index ( 0 .. $last_index ) {
    is( $actual_lines[$index], $expected_lines[$index], 'example output line ' . ( $index + 1 ) );
}
for my $name (@Math::RiceMath::Sky::EXPORT_OK) {
    like( $document, qr/^\|\s*`\Q$name\E`\s*\|/msx, "API table documents $name" );
}

done_testing;

1;
