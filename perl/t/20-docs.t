package main;
use strict;
use warnings;
use Carp qw(croak);
use Test2::V0;
use File::Spec            ();
use FindBin               ();
use Math::RiceMath::Padic ();

sub read_text {
    my ($path) = @_;
    open my $fh, '<', $path or croak "$path: $!";
    local $/ = undef;
    my $text = <$fh>;
    close $fh or croak "close $path: $!";
    return $text;
}

my $root   = File::Spec->catdir( $FindBin::Bin, '..', '..' );
my $doc    = read_text( File::Spec->catfile( $root, 'docs', 'perl.md' ) );
my $script = File::Spec->catfile( $root, 'perl', 'examples', 'example.pl' );
my ($code) = $doc =~ m{```perl\n(.*?)```}msx;
is( $code, read_text($script), 'document Perl block equals the example script' );
my $marker = '<!-- expected output of perl/examples/example.pl -->';
my ($expected) = $doc =~ m{\Q$marker\E\n\n```text\n(.*?)```}msx;
ok( defined $expected, 'expected output marker has a text block' );
open my $run, '-|', $^X, "-I$root/perl/lib", $script or croak "run example: $!";
my @actual = <$run>;
ok( close $run, 'example exits successfully' );
my @expected = split /(?<=\n)/msx, $expected // q{};
is( scalar @actual, scalar @expected, 'example output line count' );

for my $i ( 0 .. $#expected ) {
    is( $actual[$i], $expected[$i], 'example output line ' . ( $i + 1 ) );
}

for my $module ( 'Math::RiceMath::Padic', @Math::RiceMath::Padic::EXPORT_OK ) {
    like( $doc, qr/\Q$module\E/msx, "$module documented" );
    next if $module eq 'Math::RiceMath::Padic';
    my $path      = File::Spec->catfile( $root, 'perl', 'lib', split /::/msx, $module ) . '.pm';
    my $source    = read_text($path);
    my ($exports) = $source =~ m{our\s+\@EXPORT_OK\s*=\s*qw\((.*?)\)}msx;
    my @names     = split /\s+/msx, $exports // q{};
    for my $name ( grep {length} @names ) {
        like( $doc, qr/`\Q$name\E`/msx, "$module export $name documented" );
    }
}

done_testing;
1;
