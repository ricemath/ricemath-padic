<?php

declare(strict_types=1);

namespace RiceMath\Padic;

use FFI\CData;

/**
 * Exact p-adic operations through the C library.
 *
 * Unsigned 64-bit values are PHP integers that hold the raw bits. Signed 128-bit inputs are a PHP
 * integer or an Int128. A failed call throws PadicException.
 */
final class Padic
{
    private const U32_MAX = 0xFFFFFFFF;

    private function __construct()
    {
    }

    // ---- helpers ----

    private static function u32(int $n, string $field): int
    {
        if ($n < 0 || $n > self::U32_MAX) {
            throw PadicException::invalid($field, 'the value is not an unsigned 32-bit integer');
        }
        return $n;
    }

    private static function capacity(int $n): int
    {
        if ($n < 0) {
            throw PadicException::invalid('capacity', 'the capacity is negative');
        }
        return $n;
    }

    /** Call a C function; the last argument is a new error detail. Return nothing on code 0. */
    private static function run(string $function, mixed ...$args): void
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_padic_error_detail');
        $code = $ffi->$function(...$args, ...[\FFI::addr($detail)]);
        if ($code === 0) {
            return;
        }
        $field = \FFI::string($detail->field);
        $reason = \FFI::string($detail->reason);
        throw new PadicException(
            ErrorKind::fromCode($detail->code !== 0 ? $detail->code : $code),
            $detail->code,
            $detail->set,
            $detail->expected,
            $detail->found,
            $detail->index,
            $detail->expected_value,
            $detail->found_value,
            $field,
            $reason,
        );
    }

    private static function newValue(): CData
    {
        return Library::ffi()->new('rm_padic_value');
    }

    private static function fill(CData $target, Value $v): void
    {
        $target->p = $v->p;
        $target->unit = $v->unit;
        $target->val = $v->val;
        $target->prec = self::u32($v->prec, 'prec');
    }

    private static function inValue(Value $v): CData
    {
        $c = self::newValue();
        self::fill($c, $v);
        return $c;
    }

    private static function readValue(CData $c): Value
    {
        return new Value($c->p, $c->unit, $c->val, $c->prec);
    }

    /** @param list<Value> $values */
    private static function inValues(array $values): CData
    {
        $array = Library::ffi()->new('rm_padic_value[' . max(1, count($values)) . ']');
        foreach (array_values($values) as $i => $v) {
            self::fill($array[$i], $v);
        }
        return $array;
    }

    private static function inInt128(int|Int128 $n): CData
    {
        $n = is_int($n) ? Int128::fromInt($n) : $n;
        $c = Library::ffi()->new('rm_padic_int128');
        $c->lo = $n->lo;
        $c->hi = $n->hi;
        return $c;
    }

    private static function readInt128(CData $c): Int128
    {
        return new Int128($c->lo, $c->hi);
    }

    /** @param list<int> $numbers */
    private static function inInts(string $type, array $numbers): CData
    {
        $array = Library::ffi()->new($type . '[' . max(1, count($numbers)) . ']');
        foreach (array_values($numbers) as $i => $n) {
            $array[$i] = $n;
        }
        return $array;
    }

    private static function unary(string $function, Value $x): Value
    {
        $out = self::newValue();
        self::run($function, \FFI::addr(self::inValue($x)), \FFI::addr($out));
        return self::readValue($out);
    }

    private static function binary(string $function, Value $a, Value $b): Value
    {
        $out = self::newValue();
        self::run($function, \FFI::addr(self::inValue($a)), \FFI::addr(self::inValue($b)), \FFI::addr($out));
        return self::readValue($out);
    }

    private static function withCount(string $function, mixed ...$args): int
    {
        $count = Library::ffi()->new('size_t');
        self::run($function, ...$args, ...[\FFI::addr($count)]);
        return $count->cdata;
    }

    // ---- arithmetic ----

    public static function add(Value $a, Value $b): Value
    {
        return self::binary('rm_padic_add', $a, $b);
    }

    public static function sub(Value $a, Value $b): Value
    {
        return self::binary('rm_padic_sub', $a, $b);
    }

    public static function mul(Value $a, Value $b): Value
    {
        return self::binary('rm_padic_mul', $a, $b);
    }

    public static function div(Value $a, Value $b): Value
    {
        return self::binary('rm_padic_div', $a, $b);
    }

    public static function neg(Value $x): Value
    {
        return self::unary('rm_padic_neg', $x);
    }

    public static function inverse(Value $x): Value
    {
        return self::unary('rm_padic_inverse', $x);
    }

    public static function pow(Value $x, int $e): Value
    {
        $out = self::newValue();
        self::run('rm_padic_pow', \FFI::addr(self::inValue($x)), $e, \FFI::addr($out));
        return self::readValue($out);
    }

    public static function log(Value $x): Value
    {
        return self::unary('rm_padic_log', $x);
    }

    public static function exp(Value $x): Value
    {
        return self::unary('rm_padic_exp', $x);
    }

    public static function moritaGamma(Value $x): Value
    {
        return self::unary('rm_padic_morita_gamma', $x);
    }

    public static function sqrt(Value $x): Value
    {
        return self::unary('rm_padic_sqrt', $x);
    }

    public static function isSquare(Value $x): bool
    {
        $out = Library::ffi()->new('int32_t');
        self::run('rm_padic_is_square', \FFI::addr(self::inValue($x)), \FFI::addr($out));
        return $out->cdata !== 0;
    }

    public static function teichmuller(int $p, int $a, int $prec): Value
    {
        $out = self::newValue();
        self::run('rm_padic_teichmuller', $p, $a, self::u32($prec, 'prec'), \FFI::addr($out));
        return self::readValue($out);
    }

    // ---- constructors and conversion ----

    public static function fromInteger(int $p, int|Int128 $n, int $prec): Value
    {
        $out = self::newValue();
        self::run('rm_padic_from_integer', $p, \FFI::addr(self::inInt128($n)), self::u32($prec, 'prec'), \FFI::addr($out));
        return self::readValue($out);
    }

    public static function fromRational(int $p, int|Int128 $num, int|Int128 $den, int $prec): Value
    {
        $out = self::newValue();
        self::run(
            'rm_padic_from_rational',
            $p,
            \FFI::addr(self::inInt128($num)),
            \FFI::addr(self::inInt128($den)),
            self::u32($prec, 'prec'),
            \FFI::addr($out),
        );
        return self::readValue($out);
    }

    /** Make a value and let the C library check it. */
    public static function newPadic(int $p, int $val, int $unit, int $prec): Value
    {
        $out = self::newValue();
        self::run('rm_padic_new', $p, $val, $unit, self::u32($prec, 'prec'), \FFI::addr($out));
        return self::readValue($out);
    }

    public static function zero(int $p, int $absolutePrecision): Value
    {
        $out = self::newValue();
        self::run('rm_padic_zero', $p, $absolutePrecision, \FFI::addr($out));
        return self::readValue($out);
    }

    // ---- valuations ----

    public static function valuation(int $p, int|Int128 $n): int
    {
        $out = Library::ffi()->new('uint32_t');
        self::run('rm_padic_valuation', $p, \FFI::addr(self::inInt128($n)), \FFI::addr($out));
        return $out->cdata;
    }

    public static function rationalValuation(int $p, int|Int128 $num, int|Int128 $den): int
    {
        $out = Library::ffi()->new('int32_t');
        self::run(
            'rm_padic_rational_valuation',
            $p,
            \FFI::addr(self::inInt128($num)),
            \FFI::addr(self::inInt128($den)),
            \FFI::addr($out),
        );
        return $out->cdata;
    }

    public static function factorialValuation(int $p, int $n): int
    {
        $out = Library::ffi()->new('uint64_t');
        self::run('rm_padic_factorial_valuation', $p, $n, \FFI::addr($out));
        return $out->cdata;
    }

    public static function binomialValuation(int $p, int $n, int $k): int
    {
        $out = Library::ffi()->new('uint64_t');
        self::run('rm_padic_binomial_valuation', $p, $n, $k, \FFI::addr($out));
        return $out->cdata;
    }

    public static function padicAbs(int $p, int|Int128 $num, int|Int128 $den): Rational
    {
        $ffi = Library::ffi();
        $outNum = $ffi->new('rm_padic_int128');
        $outDen = $ffi->new('rm_padic_int128');
        self::run(
            'rm_padic_padic_abs',
            $p,
            \FFI::addr(self::inInt128($num)),
            \FFI::addr(self::inInt128($den)),
            \FFI::addr($outNum),
            \FFI::addr($outDen),
        );
        return new Rational(self::readInt128($outNum), self::readInt128($outDen));
    }

    // ---- expansion ----

    /** @return list<int> */
    public static function digits(Value $x, int $capacity = 62): array
    {
        $out = Library::ffi()->new('uint64_t[' . max(1, self::capacity($capacity)) . ']');
        $n = self::withCount('rm_padic_digits', \FFI::addr(self::inValue($x)), $out, $capacity);
        return self::ints($out, $n);
    }

    /** @param list<int> $digits */
    public static function fromDigits(int $p, int $val, array $digits): Value
    {
        $out = self::newValue();
        self::run('rm_padic_from_digits', $p, $val, self::inInts('uint64_t', $digits), count($digits), \FFI::addr($out));
        return self::readValue($out);
    }

    public static function toRational(Value $x): Rational
    {
        $ffi = Library::ffi();
        $outNum = $ffi->new('rm_padic_int128');
        $outDen = $ffi->new('rm_padic_int128');
        self::run('rm_padic_to_rational', \FFI::addr(self::inValue($x)), \FFI::addr($outNum), \FFI::addr($outDen));
        return new Rational(self::readInt128($outNum), self::readInt128($outDen));
    }

    /** @return list<int> */
    private static function ints(CData $array, int $n): array
    {
        $list = [];
        for ($i = 0; $i < $n; ++$i) {
            $list[] = $array[$i];
        }
        return $list;
    }

    /** @return list<Value> */
    private static function values(CData $array, int $n): array
    {
        $list = [];
        for ($i = 0; $i < $n; ++$i) {
            $list[] = self::readValue($array[$i]);
        }
        return $list;
    }

    // ---- polynomials ----

    /**
     * @param list<int> $coeffs constant term first
     * @return list<int>
     */
    public static function rootsModP(int $p, array $coeffs, int $capacity): array
    {
        $out = Library::ffi()->new('uint64_t[' . max(1, self::capacity($capacity)) . ']');
        $n = self::withCount('rm_padic_roots_mod_p', $p, self::inInts('int64_t', $coeffs), count($coeffs), $out, $capacity);
        return self::ints($out, $n);
    }

    /** @param list<int> $coeffs constant term first */
    public static function henselLift(int $p, array $coeffs, int $a0, int $prec): Value
    {
        $out = self::newValue();
        self::run(
            'rm_padic_hensel_lift',
            $p,
            self::inInts('int64_t', $coeffs),
            count($coeffs),
            $a0,
            self::u32($prec, 'prec'),
            \FFI::addr($out),
        );
        return self::readValue($out);
    }

    /** @param list<int> $coeffs constant term first */
    public static function henselLiftGeneral(int $p, array $coeffs, int $a0, int $k, int $prec): Value
    {
        $out = self::newValue();
        self::run(
            'rm_padic_hensel_lift_general',
            $p,
            self::inInts('int64_t', $coeffs),
            count($coeffs),
            $a0,
            self::u32($k, 'k'),
            self::u32($prec, 'prec'),
            \FFI::addr($out),
        );
        return self::readValue($out);
    }

    /**
     * @param list<int> $coeffs constant term first
     * @return list<Value>
     */
    public static function simpleRoots(int $p, array $coeffs, int $prec, int $capacity): array
    {
        return self::rootList('rm_padic_simple_roots', $p, $coeffs, $prec, $capacity);
    }

    /**
     * @param list<int> $coeffs constant term first
     * @return list<Value>
     */
    public static function rootsInZp(int $p, array $coeffs, int $prec, int $capacity): array
    {
        return self::rootList('rm_padic_roots_in_zp', $p, $coeffs, $prec, $capacity);
    }

    /**
     * @param list<int> $coeffs
     * @return list<Value>
     */
    private static function rootList(string $function, int $p, array $coeffs, int $prec, int $capacity): array
    {
        $out = Library::ffi()->new('rm_padic_value[' . max(1, self::capacity($capacity)) . ']');
        $n = self::withCount($function, $p, self::inInts('int64_t', $coeffs), count($coeffs), self::u32($prec, 'prec'), $out, $capacity);
        return self::values($out, $n);
    }

    /**
     * @param list<int> $coeffs constant term first
     * @return list<Vertex>
     */
    public static function newtonPolygon(int $p, array $coeffs, int $capacity): array
    {
        $out = Library::ffi()->new('rm_padic_vertex[' . max(1, self::capacity($capacity)) . ']');
        $n = self::withCount('rm_padic_newton_polygon', $p, self::inInts('int64_t', $coeffs), count($coeffs), $out, $capacity);
        $list = [];
        for ($i = 0; $i < $n; ++$i) {
            $list[] = new Vertex($out[$i]->degree, $out[$i]->valuation);
        }
        return $list;
    }

    /**
     * @param list<int> $coeffs constant term first
     * @return list<RootValuation>
     */
    public static function rootValuations(int $p, array $coeffs, int $capacity): array
    {
        $out = Library::ffi()->new('rm_padic_root_valuation[' . max(1, self::capacity($capacity)) . ']');
        $n = self::withCount('rm_padic_root_valuations', $p, self::inInts('int64_t', $coeffs), count($coeffs), $out, $capacity);
        $list = [];
        for ($i = 0; $i < $n; ++$i) {
            $list[] = new RootValuation($out[$i]->numerator, $out[$i]->denominator, $out[$i]->multiplicity);
        }
        return $list;
    }

    // ---- Mahler ----

    /**
     * @param list<Value> $values
     * @return list<Value>
     */
    public static function mahlerCoefficients(array $values, int $capacity): array
    {
        return self::valueList('rm_padic_mahler_coefficients', $values, $capacity);
    }

    /**
     * @param list<Value> $values
     * @return list<Value>
     */
    public static function mahlerValues(array $values, int $capacity): array
    {
        return self::valueList('rm_padic_mahler_values', $values, $capacity);
    }

    /**
     * @param list<Value> $values
     * @return list<Value>
     */
    private static function valueList(string $function, array $values, int $capacity): array
    {
        $out = Library::ffi()->new('rm_padic_value[' . max(1, self::capacity($capacity)) . ']');
        $n = self::withCount($function, self::inValues($values), count($values), $out, $capacity);
        return self::values($out, $n);
    }

    // ---- factorials, binomials, roots ----

    public static function factorialUnit(int $p, int $n, int $prec): Value
    {
        return self::pnPrec('rm_padic_factorial_unit', $p, $n, $prec);
    }

    public static function factorialPadic(int $p, int $n, int $prec): Value
    {
        return self::pnPrec('rm_padic_factorial_padic', $p, $n, $prec);
    }

    private static function pnPrec(string $function, int $p, int $n, int $prec): Value
    {
        $out = self::newValue();
        self::run($function, $p, $n, self::u32($prec, 'prec'), \FFI::addr($out));
        return self::readValue($out);
    }

    public static function binomialPadic(int $p, int $n, int $k, int $prec): Value
    {
        $out = self::newValue();
        self::run('rm_padic_binomial_padic', $p, $n, $k, self::u32($prec, 'prec'), \FFI::addr($out));
        return self::readValue($out);
    }

    public static function principalUnit(Value $x): Value
    {
        return self::unary('rm_padic_principal_unit', $x);
    }

    public static function unitPower(Value $x, Value $a): Value
    {
        return self::binary('rm_padic_unit_power', $x, $a);
    }

    public static function principalRoot(Value $x, int $n): Value
    {
        $out = self::newValue();
        self::run('rm_padic_principal_root', \FFI::addr(self::inValue($x)), $n, \FFI::addr($out));
        return self::readValue($out);
    }

    public static function nthRootCount(int $p, int $n): int
    {
        $out = Library::ffi()->new('uint64_t');
        self::run('rm_padic_nth_root_count', $p, $n, \FFI::addr($out));
        return $out->cdata;
    }

    public static function isNthPower(Value $x, int $n): bool
    {
        $out = Library::ffi()->new('int32_t');
        self::run('rm_padic_is_nth_power', \FFI::addr(self::inValue($x)), $n, \FFI::addr($out));
        return $out->cdata !== 0;
    }

    public static function nthRoot(Value $x, int $n): Value
    {
        $out = self::newValue();
        self::run('rm_padic_nth_root', \FFI::addr(self::inValue($x)), $n, \FFI::addr($out));
        return self::readValue($out);
    }

    // ---- quadratic forms ----

    public static function hilbertSymbol(Value $a, Value $b): int
    {
        $out = Library::ffi()->new('int32_t');
        self::run('rm_padic_hilbert_symbol', \FFI::addr(self::inValue($a)), \FFI::addr(self::inValue($b)), \FFI::addr($out));
        return $out->cdata;
    }

    public static function squareClass(Value $x): Int128
    {
        $out = Library::ffi()->new('rm_padic_int128');
        self::run('rm_padic_square_class', \FFI::addr(self::inValue($x)), \FFI::addr($out));
        return self::readInt128($out);
    }

    /** @param list<Value> $diag */
    public static function formDiscriminant(array $diag): Int128
    {
        $out = Library::ffi()->new('rm_padic_int128');
        self::run('rm_padic_form_discriminant', self::inValues($diag), count($diag), \FFI::addr($out));
        return self::readInt128($out);
    }

    /** @param list<Value> $diag */
    public static function hasseInvariant(array $diag): int
    {
        $out = Library::ffi()->new('int32_t');
        self::run('rm_padic_hasse_invariant', self::inValues($diag), count($diag), \FFI::addr($out));
        return $out->cdata;
    }

    /** @param list<Value> $diag */
    public static function isIsotropic(array $diag): bool
    {
        $out = Library::ffi()->new('int32_t');
        self::run('rm_padic_is_isotropic', self::inValues($diag), count($diag), \FFI::addr($out));
        return $out->cdata !== 0;
    }

    // ---- status ----

    public static function errorKind(int $code): int
    {
        return Library::ffi()->rm_padic_error_kind($code);
    }

    public static function errorKindName(int $code): string
    {
        return Library::ffi()->rm_padic_error_kind_name($code);
    }

    public static function version(): string
    {
        return Library::ffi()->rm_padic_version();
    }
}
