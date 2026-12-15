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

our $VERSION   = 'v0.1.1';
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

Math::RiceMath::Padic - exact p-adic arithmetic, roots, logarithms and quadratic forms in pure Perl

=head1 VERSION

This document describes version v0.1.1.

=head1 SYNOPSIS

    use strict;
    use warnings;
    use Math::RiceMath::Padic ();
    use Math::RiceMath::Padic::Convert   qw(from_rational);
    use Math::RiceMath::Padic::Expansion qw(to_rational);
    use Math::RiceMath::Padic::Valuation qw(valuation);

    my $x = from_rational( 5, 1, 3, 4 );    # 1/3 in Q_5, 4 digits
    printf "unit=%d precision=%d\n", $x->unit, $x->precision;
    my ( $num, $den ) = to_rational($x);
    print "reconstructed: $num/$den\n";
    print 'v_5(250) = ', valuation( 5, 250 ), "\n";

This program prints:

    unit=417 precision=4
    reconstructed: 1/3
    v_5(250) = 3

=head1 DESCRIPTION

This library calculates with p-adic numbers. A p-adic number is
C<p^val * unit + O(p^(val + prec))>. It is known to a fixed number of digits.
The library gives exact results for each digit it keeps.

The library has field arithmetic, conversion from integers and fractions,
digit and Mahler expansions, Hensel lifting and roots of polynomials,
square roots, Hilbert symbols and quadratic forms, logarithms, powers and
roots, valuations and the Morita gamma function.

The library is pure Perl. It needs Perl 5.20 or newer. It has no runtime
dependency outside the Perl core.

=head1 INSTALLATION

Run this command:

    cpanm Math::RiceMath::Padic

The library needs Perl 5.20 or newer. To install from an unpacked tarball, run
C<perl Makefile.PL>, C<make>, C<make test> and C<make install>.

=head1 EXPORTS

This module exports nothing by default. C<@EXPORT_OK> holds the package names
of the submodules. Each submodule has its own C<@EXPORT_OK> with its function
names. Import the functions from the submodule:

    use Math::RiceMath::Padic::Arith qw(add mul);

=head1 FUNCTIONS

Loading C<Math::RiceMath::Padic> loads all submodules. Each C<=head2> below is
one submodule from C<@EXPORT_OK>. Each C<=head3> is one function. Values
are C<Math::RiceMath::Padic::Padic> objects unless the text says other.
See L</ERRORS> for the errors. See F<docs/perl.md> in the repository for an
example with output for each function.

=head2 Math::RiceMath::Padic::Error

The error classes. See L</ERRORS>. The module has no function to import.

=head2 Math::RiceMath::Padic::Padic

The value type. It has no function to import. Create a value with
C<< Math::RiceMath::Padic::Padic->new( $p, $val, $unit, $prec ) >>.
The methods are C<prime>, C<valuation>, C<unit>, C<precision>,
C<absolute_precision> and C<is_zero>. C<new> throws C<InvalidInput> for the
first bad input. C<zero( $p, $absolute_precision )> gives the zero
C<O(p^absolute_precision)>.

    my $x = Math::RiceMath::Padic::Padic->new( 5, -1, 417, 4 );
    print $x->valuation, "\n";    # -1

=head2 Math::RiceMath::Padic::Arith

Field arithmetic. Each function takes values of the same prime. A different
prime throws C<InvalidInput> named C<b>.

=head3 add

C<add( $a, $b )> returns the sum. It is known to the smaller absolute
precision.

=head3 sub_

C<sub_( $a, $b )> returns the difference. The Rust name C<sub> is not possible
in Perl, so the name is C<sub_>.

=head3 neg

C<neg( $x )> returns the additive inverse.

=head3 mul

C<mul( $a, $b )> returns the product with the smaller relative precision.
It throws C<NoValue> when the valuation is out of range.

=head3 div

C<div( $a, $b )> returns the quotient. It throws C<NoValue> when C<$b> is zero.

=head3 inverse

C<inverse( $x )> returns the multiplicative inverse. It throws C<NoValue> for
a zero.

=head3 pow

C<pow( $x, $e )> returns the integer power. The exponent can be any 64-bit
integer.

    use Math::RiceMath::Padic::Convert qw(from_integer);
    use Math::RiceMath::Padic::Arith   qw(add);
    my $s = add( from_integer( 5, 12, 4 ), from_integer( 5, 7, 4 ) );
    print $s->unit, "\n";    # 19

=head2 Math::RiceMath::Padic::Convert

Values from integers and fractions. Integers can have up to 128 bits. Give
them as numbers or as decimal text.

=head3 from_integer

C<from_integer( $p, $n, $prec )> returns the integer C<$n> known modulo
C<p^$prec>. It throws C<InvalidInput> for a bad prime or precision.

=head3 from_rational

C<from_rational( $p, $num, $den, $prec )> returns the fraction C<$num/$den>
known modulo C<p^$prec>. It throws C<InvalidInput> for bad input.

    my $x = from_rational( 5, 1, 3, 4 );
    print $x->unit, "\n";    # 417

=head2 Math::RiceMath::Padic::Expansion

Digits, fractions and Mahler coefficients. An output buffer is an array
reference. The function writes into it.

=head3 digits

C<digits( $x, \@out )> writes the base-p digits, lowest first. It returns the
digit count.

=head3 from_digits

C<from_digits( $p, $val, \@digits )> builds a value from digits.

=head3 to_rational

C<to_rational( $x )> returns the list C<( $num, $den )> as L<Math::BigInt>
objects.

=head3 mahler_coefficients

C<mahler_coefficients( \@values, \@out )> writes the Mahler coefficients and
returns the count.

=head3 mahler_values

C<mahler_values( \@coeffs, \@out )> is the inverse of C<mahler_coefficients>.
It returns the count.

    my ( $num, $den ) = to_rational( from_rational( 5, 1, 3, 4 ) );
    print "$num/$den\n";    # 1/3

=head2 Math::RiceMath::Padic::Hensel

Polynomial roots and Newton polygons. A polynomial is an array reference of
1 to 33 coefficients, constant term first. An output buffer must hold at least
the degree. For polygons it must hold the coefficient count. Each function
that fills a buffer returns the count written. Functions throw C<InvalidInput>
or C<NoValue>. Absolute precision must satisfy C<p^prec E<lt>= 2^62>. The
trial functions need C<p E<lt>= 2^20>.

=head3 roots_mod_p

C<roots_mod_p( $p, \@coeffs, \@out )> writes the residue roots in ascending
order.

=head3 hensel_lift

C<hensel_lift( $p, \@coeffs, $a0, $prec )> lifts a simple root C<$a0>
(with C<$a0 E<lt> $p>) and returns one value.

=head3 hensel_lift_general

C<hensel_lift_general( $p, \@coeffs, $a0, $k, $prec )> needs
C<$a0 E<lt> p^$k> and C<v_p(f(a0)) E<gt> 2 v_p(f'(a0))>. It returns one value.

=head3 simple_roots

C<simple_roots( $p, \@coeffs, $prec, \@out )> lifts all simple residue roots.

=head3 newton_polygon

C<newton_polygon( $p, \@coeffs, \@out )> gives the lower-hull
C<[index, valuation]> pairs.

=head3 root_valuations

C<root_valuations( $p, \@coeffs, \@out )> gives ascending reduced
C<[numerator, denominator, multiplicity]> triples. It omits zero roots.

=head3 roots_in_zp

C<roots_in_zp( $p, \@coeffs, $prec, \@out )> finds the roots in C<Z_p>,
ordered by successive digits. Repeated roots are unresolved.

    my @out = (0) x 2;
    my $count = roots_mod_p( 5, [ -1, 0, 1 ], \@out );
    print "$count @out\n";    # 2 1 4

=head2 Math::RiceMath::Padic::Roots

Square roots, square classes and quadratic forms. The diagonal functions take
an array reference of 1 to 8 nonzero values of one prime. At prime 2 they need
at least three digits. A length or prime error throws C<InvalidInput> named
C<diag>. Zeros and too little binary precision throw C<NoValue>.

=head3 sqrt

C<sqrt( $x )> returns the chosen square root. At an odd prime it is the
smaller residue. At 2 it is C<1 mod 4>. An odd valuation or a nonsquare unit
throws C<NoValue>.

=head3 is_square

C<is_square( $x )> returns 1 or 0. A zero is a square.

=head3 teichmuller

C<teichmuller( $p, $a, $prec )> lifts C<0 E<lt>= $a E<lt> $p> to a root of
unity. It throws C<InvalidInput> for a bad prime, residue or precision.

=head3 hilbert_symbol

C<hilbert_symbol( $a, $b )> returns 1 or -1 for nonzero values of one prime.

=head3 square_class

C<square_class( $x )> returns the square class of a nonzero value.

=head3 form_discriminant

C<form_discriminant( \@diag )> returns the square class of the determinant.

=head3 hasse_invariant

C<hasse_invariant( \@diag )> multiplies the Hilbert symbols of all pairs.

=head3 is_isotropic

C<is_isotropic( \@diag )> returns 1 when the form has a nonzero zero vector.

    print is_square( from_integer( 5, 4, 4 ) ), "\n";    # 1

=head2 Math::RiceMath::Padic::Logexp

Exact logarithms, powers and roots. Integers can be decimal text.

=head3 log

C<log( $x )> is the Iwasawa logarithm. A zero throws C<NoValue>.

=head3 exp

C<exp( $x )> needs valuation of at least 1 (at least 2 at prime 2). Otherwise
it throws C<NoValue>.

=head3 principal_unit

C<principal_unit( $x )> removes valuation and torsion. A zero throws
C<NoValue>.

=head3 unit_power

C<unit_power( $x, $a )> raises a principal base to a same-prime exponent.

=head3 principal_root

C<principal_root( $x, $n )> needs a principal base and a positive C<$n> coprime
to p.

=head3 nth_root_count

C<nth_root_count( $p, $n )> counts the roots of unity by C<gcd( n, p - 1 )>.

=head3 is_nth_power

C<is_nth_power( $x, $n )> tests a nonzero value.

=head3 nth_root

C<nth_root( $x, $n )> returns the root with the smallest residue at an odd
prime. It needs C<p E<lt>= 2^20>. A bad prime or C<$n> throws C<InvalidInput>.
A zero or a non-power throws C<NoValue>.

    print is_nth_power( from_integer( 5, 4, 4 ), 2 ), "\n";    # 1

=head2 Math::RiceMath::Padic::Valuation

Exact valuations and norms. Each function checks the prime first. A zero
valuation argument throws C<NoValue>.

=head3 valuation

C<valuation( $p, $n )> returns the valuation of a nonzero integer.

=head3 rational_valuation

C<rational_valuation( $p, $num, $den )> subtracts the valuation of the
denominator. A zero denominator throws C<InvalidInput> named C<den>.

=head3 factorial_valuation

C<factorial_valuation( $p, $n )> uses Legendre's sum.

=head3 binomial_valuation

C<binomial_valuation( $p, $n, $k )> subtracts factorial valuations. C<$k>
greater than C<$n> throws C<NoValue>.

=head3 padic_abs

C<padic_abs( $p, $num, $den )> returns an array reference
C<[ numerator, denominator ]>. A zero gives C<[ 0, 1 ]>.

    print valuation( 5, 250 ), "\n";    # 3

=head2 Math::RiceMath::Padic::Gamma

The Morita gamma function and factorial units. The prime must not exceed
C<2^20>.

=head3 morita_gamma

C<morita_gamma( $x )> uses the signed product on C<Z_p>. A negative valuation
or no known digit throws C<NoValue>.

=head3 factorial_unit

C<factorial_unit( $p, $n, $prec )> returns C<n!> with the factors of p
removed.

=head3 factorial_padic

C<factorial_padic( $p, $n, $prec )> restores the valuation.

=head3 binomial_padic

C<binomial_padic( $p, $n, $k, $prec )> divides factorial units. C<$k> greater
than C<$n> throws C<InvalidInput>.

    my $f = factorial_unit( 5, 10, 2 );
    print $f->unit, "\n";    # 2

=head1 ERRORS

Each function dies with an object of a class under
C<Math::RiceMath::Padic::Error>. The base class
C<Math::RiceMath::Padic::Error> has the methods C<kind>, C<message>, C<name>
and C<reason>. An object stringifies to its message. C<throw> builds the
object and dies with it.

=over 4

=item C<Math::RiceMath::Padic::Error::InvalidInput>

Thrown when an input is outside its domain. The fields are C<name> (the
argument) and C<reason>. C<kind> is C<InvalidInput>.

=item C<Math::RiceMath::Padic::Error::NoValue>

Thrown when no value exists, for example a zero where a unit is needed. The
field is C<reason>. C<kind> is C<NoValue>.

=back

    my $ok = eval { Math::RiceMath::Padic::Valuation::valuation( 5, 0 ); 1 };
    print $@->kind, "\n" if !$ok;    # NoValue

=head1 NUMBER TYPES AND ACCURACY

Integers can reach 128 bits. Give them as Perl numbers or as decimal text.
Products and powers use L<Math::BigInt>, so the digits are exact. The function
C<to_rational> returns C<Math::BigInt> objects. The function C<padic_abs>
returns C<Math::BigInt> components when the numbers are large.

Every result is exact for the digits it keeps. The result is known to the
precision that the function rule gives, for example the smaller absolute
precision for a sum. Absolute precision is limited to C<p^prec E<lt>= 2^62>.
The Gamma functions limit it to C<2^20>. Valuations must stay within C<2^30>.

=head1 SEE ALSO

L<Math::RiceMath::Padic::Error>, L<Math::RiceMath::Padic::Padic>,
L<Math::RiceMath::Padic::Arith>, L<Math::RiceMath::Padic::Convert>,
L<Math::RiceMath::Padic::Expansion>, L<Math::RiceMath::Padic::Hensel>,
L<Math::RiceMath::Padic::Roots>, L<Math::RiceMath::Padic::Logexp>,
L<Math::RiceMath::Padic::Valuation>, L<Math::RiceMath::Padic::Gamma>,
L<Math::RiceMath>.

L<https://github.com/ricemath/ricemath-padic/blob/HEAD/docs/perl.md>

L<https://ricemath.com/>

=head1 SUPPORT

Report bugs at L<https://github.com/ricemath/ricemath-padic/issues>.
Read this documentation at L<https://metacpan.org/pod/Math::RiceMath::Padic>.

=head1 AUTHOR

Kevin J. Rice <info@ricemath.com>

=head1 COPYRIGHT AND LICENSE

Copyright (c) Kevin J. Rice. See L<https://justanyone.com>.

This library is free software. You can use it under the terms of
MIT OR Apache-2.0.

=cut
