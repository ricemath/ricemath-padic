package Math::RiceMath::Padic;

use strict;
use warnings;

use Exporter 'import';

our $VERSION   = '0.1.0';
our @EXPORT_OK = ();

1;

__END__

=head1 NAME

Math::RiceMath::Padic - exact p-adic arithmetic in pure Perl

=head1 SYNOPSIS

    use Math::RiceMath::Padic ();
    print "$Math::RiceMath::Padic::VERSION\n";

=head1 DESCRIPTION

A pure-Perl port of the public functions of the C<padic> crate. It needs no
compiler and no module outside the Perl core. Later releases add the
functions.

=head1 LICENSE

MIT OR Apache-2.0

=cut
