package Math::RiceMath::Padic;

use strict;
use warnings;

use Exporter 'import';

use Math::RiceMath::Padic::Error;
use Math::RiceMath::Padic::Padic;
use Math::RiceMath::Padic::Arith;

our $VERSION   = '0.1.0';
our @EXPORT_OK = qw(
    Math::RiceMath::Padic::Error
    Math::RiceMath::Padic::Padic
    Math::RiceMath::Padic::Arith
);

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

It loads L<Math::RiceMath::Padic::Error> (the error classes) and
L<Math::RiceMath::Padic::Padic> (the value type). Their package names are in
C<@EXPORT_OK> as names of modules; they export no sub.

L<Math::RiceMath::Padic::Arith> holds the field arithmetic: C<add>, C<sub_>,
C<neg>, C<mul>, C<div>, C<inverse> and C<pow>.

=head1 LICENSE

MIT OR Apache-2.0

=cut
