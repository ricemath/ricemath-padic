use strict;
use warnings;
use Test2::V0;
use File::Find ();
use File::Spec ();
use FindBin ();

my $root = File::Spec->catdir( $FindBin::Bin, File::Spec->updir );

my @files;
File::Find::find(
    {   no_chdir => 1,
        wanted   => sub {
            return if -d $File::Find::name;
            my $rel = File::Spec->abs2rel( $File::Find::name, $root );
            $rel =~ s{\\}{/}gmsx;
            push @files, $rel;
        },
    },
    $root
);
@files = sort grep { !m{^blib/|^Makefile$|^pm_to_blib|^MYMETA|^Makefile\.old$}msx } @files;

open my $fh, '<', File::Spec->catfile( $root, 'MANIFEST' ) or die "MANIFEST: $!";
my @listed = sort grep { length } map { s/\s+\z//msxr } <$fh>;
close $fh or die "close: $!";

is( \@files, \@listed, 'every file of perl/ is in MANIFEST and every line exists' );

my $cargo = File::Spec->catfile( $root, File::Spec->updir, 'Cargo.toml' );
open my $cf, '<', $cargo or die "Cargo.toml: $!";
my $version;
while ( my $line = <$cf> ) {
    if ( $line =~ m{^version\s*=\s*"([^"]+)"}msx ) { $version = $1; last }
}
close $cf or die "close: $!";

require Math::RiceMath::Padic;
is( $Math::RiceMath::Padic::VERSION, $version, '$VERSION equals Cargo.toml' );
ok( Math::RiceMath::Padic->can('import'), 'the module loads' );

done_testing;
