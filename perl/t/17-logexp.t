package main;
use strict;
use warnings;
use Test2::V0;
use FindBin ();
use lib "$FindBin::Bin/lib";
use Fixture                          ();
use Math::RiceMath::Padic::Logexp    ();
use Math::RiceMath::Padic::Valuation ();
use Math::RiceMath::Padic::Gamma     ();
my $P      = 'Math::RiceMath::Padic::Padic';
my @groups = (
    [   Logexp =>
            qw(log exp principal_unit unit_power principal_root nth_root_count is_nth_power nth_root)
    ],
    [   Valuation =>
            qw(valuation rational_valuation factorial_valuation binomial_valuation padic_abs)
    ],
    [ Gamma => qw(morita_gamma factorial_unit factorial_padic binomial_padic) ]
);
my %api;

for my $g (@groups) {
    my ( $m, @f ) = @{$g};
    $api{$_} = "Math::RiceMath::Padic::$m"->can($_) for @f;
}

sub value {
    my ( $p, $s ) = @_;
    my ( $v, $u, $r, $q ) = split /[:@]/msx, $s;
    return $P->new( $q // $p, $v, $u, $r );
}

sub execute {
    my ($r) = @_;
    my ( $f, $p ) = @{$r}{qw(function p)};
    my @args = Fixture::fields( $r->{args} );
    @args = ( $r->{x}, $r->{arg} // $r->{n} ) if !exists $r->{args} && exists $r->{x};
    @args = ( $r->{n}, $r->{prec} )           if $f =~ m{\Afactorial_(?:unit|padic)\z}msx;
    @args = @{$r}{qw(n k prec)} if $f eq 'binomial_padic';
    if (   $f eq 'nth_root_count'
        || $f =~ m{valuation\z|\Apadic_abs\z|\Afactorial_|\Abinomial_padic\z}msx )
    {
        @args = ( $r->{n} ) if $f eq 'nth_root_count';
        return $api{$f}->( $p, @args );
    }
    $args[0] = value( $p, $args[0] );
    $args[1] = value( $p, $args[1] ) if $f eq 'unit_power';
    return $api{$f}->(@args);
}
my %count;
for my $file (qw(fixtures/exact data/unit_power data/nth_root data/factorial)) {
    for my $r ( @{ Fixture::read_rows("$FindBin::Bin/../../tests/$file.tsv") } ) {
        my $f = $r->{function};
        next if !exists $api{$f};
        $count{$f}++;
        my $got = eval { execute($r) };
        my $err = $@;
        if ( defined $r->{error} ) {
            ok( Fixture::error_ok( $r->{error}, $err ), "$f error $r->{error}" );
            next;
        }
        is( $err, q{}, "$f success" );
        $got = join q{:}, $got->valuation, $got->unit, $got->precision
            if ref($got) eq $P;
        $got = join q{;}, @{$got} if ref($got) eq 'ARRAY';
        is( "$got", $r->{o}, "$f exact result" );
    }
}
my @counts = ( 99, 112, 35, 245, 161, 10, 10, 43, 93, 44, 62, 55, 44, 119, 193, 189, 235 );
my @names;
for my $g (@groups) { my ( $module, @functions ) = @{$g}; push @names, @functions }
is( $count{ $names[$_] }, $counts[$_], "$names[$_] all rows replayed" ) for 0 .. $#names;
subtest 'Rust edge inputs' => sub {
    my $x   = $P->new( 5, 0, 6, 5 );
    my $one = $P->new( 5, 0, 1, 5 );
    is( $api{log}->($one)->unit,                                0,         'log one' );
    is( dies { $api{exp}->( $P->new( 2, 1, 1, 8 ) ) }->kind,    'NoValue', 'exp boundary' );
    is( $api{principal_unit}->( $P->new( 2, -3, 7, 4 ) )->unit, 9,         'binary sign' );
    is( $api{unit_power}->( $x, $P->zero( 5, 0 ) )->precision,  1,         'exponent uncertainty' );
    is( $api{principal_root}->( $x, 1 ),                        $x,  'principal root identity' );
    is( dies { $api{nth_root_count}->( 4, 0 ) }->name,          'p', 'prime checked first' );
    is( dies { $api{is_nth_power}->( $P->zero( 5, 0 ), 1 ) }->kind, 'NoValue', 'zero power' );
    is( $api{nth_root}->( $x, 1 ),                                  $x,        'root identity' );
    is( $api{valuation}->( 2, -96 ),                                5,         'negative integer' );
    is( $api{rational_valuation}->( 3, 2, 27 ),                     -3, 'negative valuation' );
    is( "" . $api{factorial_valuation}->( 2, '18446744073709551615' ),
        '18446744073709551551', 'u64 endpoint' );
    is( $api{binomial_valuation}->( 2, 30, 0 ),                   0,        'binomial endpoint' );
    is( $api{padic_abs}->( 3, 0, 1 ),                             [ 0, 1 ], 'zero norm' );
    is( $api{morita_gamma}->( $P->new( 2, 0, 3, 2 ) )->precision, 1,        'gamma cap' );
    is( $api{factorial_unit}->( 2, 0, 3 )->unit,                  1, 'empty factorial unit' );
    is( $api{factorial_padic}->( 2, 0, 3 )->valuation,            0, 'empty factorial' );
    is( $api{binomial_padic}->( 2, '18446744073709551615', 0, 20 )->unit, 1, 'large binomial' );
};
done_testing;
1;
