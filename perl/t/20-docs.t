package main;
use strict;
use warnings;
use Carp qw(croak);
use Test2::V0;
use File::Spec ();
use FindBin ();
use Math::RiceMath::Padic ();

sub read_text {
    my ($path) = @_;
    open my $fh, '<', $path or croak "$path: $!";
    local $/;
    my $text = <$fh>;
    close $fh or croak "close $path: $!";
    return $text;
}

my $root = File::Spec->catdir( $FindBin::Bin, '..', '..' );
my $doc = read_text( File::Spec->catfile( $root, 'docs', 'perl.md' ) );
my $script = File::Spec->catfile( $root, 'perl', 'examples', 'example.pl' );
my ($code) = $doc =~ m{```perl\n(.*?)```}msx;
is( $code, read_text($script), 'document Perl block equals the example script' );
my ($expected) = $doc =~ m{<!--\ expected\ output\ of\ perl/examples/example\.pl\ -->\n\n```text\n(.*?)```}msx;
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
    my $exports = $module->can('import') ? $module->can('import') : undef;
    next if !$exports || $module eq 'Math::RiceMath::Padic';
    # The export arrays belong to the loaded API packages, not to user input.
    my $names = do { no strict 'refs'; \@{ $module . '::EXPORT_OK' } };
    for my $name ( @{$names} ) {
        like( $doc, qr/`\Q$name\E`/msx, "$module export $name documented" );
    }
}

done_testing;
1;
