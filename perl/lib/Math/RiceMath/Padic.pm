package Math::RiceMath::Padic;

use strict;
use warnings;

use Exporter 'import';

use Math::RiceMath::Padic::Error;
use Math::RiceMath::Padic::Padic;
use Math::RiceMath::Padic::Arith;
use Math::RiceMath::Padic::Convert;
use Math::RiceMath::Padic::Expansion;
use Math::RiceMath::Padic::Hensel;
use Math::RiceMath::Padic::Roots;
use Math::RiceMath::Padic::Logexp;
use Math::RiceMath::Padic::Valuation;
use Math::RiceMath::Padic::Gamma;

our $VERSION   = '0.1.0';
our @EXPORT_OK = qw(
    Math::RiceMath::Padic::Error
    Math::RiceMath::Padic::Padic
    Math::RiceMath::Padic::Arith
    Math::RiceMath::Padic::Convert
    Math::RiceMath::Padic::Expansion
    Math::RiceMath::Padic::Hensel
    Math::RiceMath::Padic::Roots
    Math::RiceMath::Padic::Logexp
    Math::RiceMath::Padic::Valuation
    Math::RiceMath::Padic::Gamma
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

L<Math::RiceMath::Padic::Convert> makes values from integers and fractions
(C<from_integer>, C<from_rational>). L<Math::RiceMath::Padic::Expansion> holds
C<digits>, C<from_digits>, C<to_rational>, C<mahler_coefficients> and
C<mahler_values>.

L<Math::RiceMath::Padic::Hensel> holds polynomial roots and Newton polygons;
its POD describes all seven functions.

L<Math::RiceMath::Padic::Roots> holds C<sqrt>, C<is_square>, C<teichmuller>,
C<hilbert_symbol>, C<square_class>, C<form_discriminant>, C<hasse_invariant>
and C<is_isotropic>; its POD gives their inputs, precision and errors.

L<Math::RiceMath::Padic::Logexp> holds logarithms, exponentials and general roots;
L<Math::RiceMath::Padic::Valuation> holds valuations and exact norms;
L<Math::RiceMath::Padic::Gamma> holds gamma and factorial operations.
Their POD describes each function, precision rule and error.

=head1 LICENSE

MIT OR Apache-2.0

=cut
