package Math::RiceMath::Padic::Error;

use strict;
use warnings;

use overload
    q{""} => sub { return $_[0]->message },
    q{==} => sub { return Scalar::Util::refaddr( $_[0] ) == Scalar::Util::refaddr( $_[1] ) },
    q{eq} => sub { return "$_[0]" eq "$_[1]" },
    fallback => 1;
use Scalar::Util ();

our $VERSION = '0.1.0';

sub new {
    my ( $class, %field ) = @_;
    return bless {%field}, $class;
}

sub throw {
    my ( $class, %field ) = @_;
    die $class->new(%field);
}

sub kind    { return $_[0]{kind} }
sub message { return $_[0]{message} }
sub name    { return $_[0]{name} }
sub reason  { return $_[0]{reason} }

package Math::RiceMath::Padic::Error::InvalidInput;

use strict;
use warnings;

our @ISA = ('Math::RiceMath::Padic::Error');    ## no critic (ProhibitExplicitISA)

sub new {
    my ( $class, %field ) = @_;
    $field{kind}    = 'InvalidInput';
    $field{message} = "invalid input $field{name}: $field{reason}";
    return bless {%field}, $class;
}

package Math::RiceMath::Padic::Error::NoValue;

use strict;
use warnings;

our @ISA = ('Math::RiceMath::Padic::Error');    ## no critic (ProhibitExplicitISA)

sub new {
    my ( $class, %field ) = @_;
    $field{kind}    = 'NoValue';
    $field{message} = "no value: $field{reason}";
    return bless {%field}, $class;
}

1;

__END__

=head1 NAME

Math::RiceMath::Padic::Error - the error classes of Math::RiceMath::Padic

=head1 SYNOPSIS

    use Math::RiceMath::Padic::Error;
    eval { Math::RiceMath::Padic::Error::NoValue->throw( reason => 'r' ) };
    print "$@\n";    # no value: r

=head1 DESCRIPTION

The base class has one subclass for each variant of the Rust C<Error>. An object
stringifies to the text of the Rust C<Display>.

=head1 METHODS

=head2 throw

Class method. Builds the object from the named fields and dies with it.

=head2 kind

C<InvalidInput> or C<NoValue>.

=head2 message

The text of the Rust C<Display>.

=head2 name

The argument name of an C<InvalidInput> error.

=head2 reason

What is wrong.

=head1 LICENSE

MIT OR Apache-2.0

=cut
