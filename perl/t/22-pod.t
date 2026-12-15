package main;
use strict;
use warnings;
use Carp qw(croak);
use Test2::V0;
use File::Find ();
use File::Spec ();
use File::Temp qw(tempfile);
use FindBin    ();
use Pod::Checker;
use Math::RiceMath::Padic ();

sub read_text {
    my ($path) = @_;
    open my $fh, '<', $path or croak "$path: $!";
    local $/ = undef;
    my $text = <$fh>;
    close $fh or croak "close $path: $!";
    return $text;
}

my $root = File::Spec->catdir( $FindBin::Bin, q{..} );
my $lib  = File::Spec->catdir( $root,         'lib' );
my @modules;
File::Find::find( { wanted => sub { push @modules, $_ if m{[.]pm\z}msx }, no_chdir => 1 }, $lib );
@modules = sort @modules;
ok( scalar(@modules) >= 11, 'found the module files' );

for my $file (@modules) {
    my $checker = Pod::Checker->new( -warnings => 2 );
    open my $null, '>', File::Spec->devnull or croak "devnull: $!";
    $checker->parse_from_file( $file, $null );
    close $null or croak 'close devnull';
    is( $checker->num_errors,   0, "$file: no POD errors" );
    is( $checker->num_warnings, 0, "$file: no POD warnings" );
}

my $main     = File::Spec->catfile( $lib, 'Math', 'RiceMath', 'Padic.pm' );
my $text     = read_text($main);
my @required = (
    'NAME',                      'VERSION',  'SYNOPSIS',  'DESCRIPTION',
    'INSTALLATION',              'EXPORTS',  'FUNCTIONS', 'ERRORS',
    'NUMBER TYPES AND ACCURACY', 'SEE ALSO', 'SUPPORT',   'AUTHOR',
    'COPYRIGHT AND LICENSE',
);
my @found = $text =~ m{^=head1[ ]+(.+?)[ ]*$}gmsx;
is( \@found, \@required, 'the 13 required head1 sections are present in order' );
like( $text, qr{https://justanyone[.]com}msx, 'author site is named' );

my ($pod) = $text =~ m{^__END__\n(.*)\z}msx;
$pod //= q{};
for my $name (@Math::RiceMath::Padic::EXPORT_OK) {
    my ($body) = $pod =~ m{^=head2[ ]+\Q$name\E[ ]*\n(.*?)(?=^=head[12][ ]|\z)}msx;
    ok( defined $body && $body =~ m{\S}msx, "$name has a documented head2 section" );
}

my ($synopsis) = $pod =~ m{^=head1[ ]SYNOPSIS\n(.*?)^=head1[ ]}msx;
my $code       = join q{}, map {s/\A[ ]{4}//msxr} grep {m{\A[ ]{4}\S}msx} split /(?<=\n)/msx,
    ( $synopsis // q{} ) =~ s{\nThis[ ]program[ ]prints:.*}{}msxr;
ok( length $code, 'synopsis has code' );
unlike(
    $code,
    qr{\A\s*print\s+"\$Math::RiceMath::Padic::VERSION}msx,
    'synopsis is not only the version'
);
my ( $fh, $file ) = tempfile( 'synopsis-XXXXXX', TMPDIR => 1, UNLINK => 1 );
print {$fh} $code or croak "write $file: $!";
close $fh         or croak "close $file: $!";
open my $run, '-|', $^X, "-I$lib", $file or croak "run synopsis: $!";
my $out = do { local $/ = undef; <$run> };
ok( close($run),           'synopsis exits 0' );
ok( length( $out // q{} ), 'synopsis prints output' );
my ($printed) = $synopsis =~ m{This[ ]program[ ]prints:\n\n(.*)}msx;
my $expect    = join q{}, map {s/\A[ ]{4}//msxr} split /(?<=\n)/msx, $printed // q{};
$expect =~ s/\n+\z/\n/msx;
is( $out, $expect, 'synopsis prints the documented text' );

my $changes = read_text( File::Spec->catfile( $root, 'Changes' ) );
( my $version = $Math::RiceMath::Padic::VERSION ) =~ s/\Av//msx;
like( $changes, qr/\bv?\Q$version\E\b/msx, 'Changes mentions the current version' );

done_testing;
1;
