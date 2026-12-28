<?php

declare(strict_types=1);

require __DIR__ . '/bootstrap.php';

use RiceMath\Padic\Int128;
use RiceMath\Padic\Padic;
use RiceMath\Padic\PadicException;
use RiceMath\Padic\RootValuation;
use RiceMath\Padic\Value;
use RiceMath\Padic\Vertex;

// Replay of the results in the data of the Java test, with the same exact bits (no tolerance).
// Layout letters: v value, j int128, s small number (the bits of a double), u raw 64-bit,
// capital letter an array; jj a fraction; T vertices; R root valuations.
// A row is: R, mode, function number, label, input slots, output slots, status, field.

const FUNCTIONS = [
    ['add', 'vv', 'v', [], 0], ['sub', 'vv', 'v', [], 0], ['mul', 'vv', 'v', [], 0],
    ['div', 'vv', 'v', [], 0], ['neg', 'v', 'v', [], 0], ['inverse', 'v', 'v', [], 0],
    ['log', 'v', 'v', [], 0], ['exp', 'v', 'v', [], 0], ['moritaGamma', 'v', 'v', [], 0],
    ['sqrt', 'v', 'v', [], 0], ['pow', 'vi', 'v', [], 0], ['isSquare', 'v', 's', [], 0],
    ['teichmuller', 'uus', 'v', [], 0], ['fromInteger', 'ujs', 'v', [], 0],
    ['fromRational', 'ujjs', 'v', [], 0], ['valuation', 'uj', 's', [], 0],
    ['rationalValuation', 'ujj', 's', [], 0], ['factorialValuation', 'uu', 'u', [], 0],
    ['binomialValuation', 'uuu', 'u', [], 0], ['padicAbs', 'ujj', 'jj', [], 0],
    ['digits', 'v', 'U', [], 62], ['fromDigits', 'usU', 'v', [], 0], ['toRational', 'v', 'jj', [], 0],
    ['rootsModP', 'uI', 'U', [], 32], ['henselLift', 'uusI', 'v', [0, 3, 1, 2], 0],
    ['simpleRoots', 'usI', 'V', [0, 2, 1], 32], ['mahlerCoefficients', 'V', 'V', [], -1],
    ['mahlerValues', 'V', 'V', [], -1], ['henselLiftGeneral', 'uussI', 'v', [0, 4, 1, 2, 3], 0],
    ['newtonPolygon', 'uI', 'T', [], 33], ['rootValuations', 'uI', 'R', [], 33],
    ['rootsInZp', 'usI', 'V', [0, 2, 1], 32], ['factorialUnit', 'uus', 'v', [], 0],
    ['factorialPadic', 'uus', 'v', [], 0], ['binomialPadic', 'uuus', 'v', [], 0],
    ['principalUnit', 'v', 'v', [], 0], ['unitPower', 'vv', 'v', [], 0],
    ['principalRoot', 'vu', 'v', [], 0], ['nthRootCount', 'uu', 'u', [], 0],
    ['isNthPower', 'vu', 's', [], 0], ['nthRoot', 'vu', 'v', [], 0],
    ['hilbertSymbol', 'vv', 's', [], 0], ['squareClass', 'v', 'j', [], 0],
    ['formDiscriminant', 'V', 'j', [], 0], ['hasseInvariant', 'V', 's', [], 0],
    ['isIsotropic', 'V', 's', [], 0],
];

function slotBits(string $hex): int
{
    return unpack('J', hex2bin(str_pad($hex, 16, '0', STR_PAD_LEFT)))[1];
}

/** @return list<int> */
function slots(string $text): array
{
    return $text === '-' ? [] : array_map(slotBits(...), explode(',', $text));
}

function small(int $bits): int
{
    return (int) unpack('d', pack('q', $bits))[1];
}

function smallBits(int $n): int
{
    return unpack('q', pack('d', (float) $n))[1];
}

function takeValue(array &$rest): Value
{
    $p = array_shift($rest);
    $unit = array_shift($rest);
    $val = small(array_shift($rest));
    $prec = small(array_shift($rest));
    return new Value($p, $unit, $val, $prec);
}

function take(array &$rest, string $type): mixed
{
    if ($type === 'V') {
        $values = [];
        while ($rest !== []) {
            $values[] = takeValue($rest);
        }
        return $values;
    }
    if ($type === 'U' || $type === 'I') {
        $all = $rest;
        $rest = [];
        return $all;
    }
    return match ($type) {
        'v' => takeValue($rest),
        'j' => new Int128(array_shift($rest), array_shift($rest)),
        's' => small(array_shift($rest)),
        default => array_shift($rest),
    };
}

/** @param list<int> $out */
function encodeOne(array &$out, mixed $value, string $type): void
{
    if ($value instanceof Value) {
        array_push($out, $value->p, $value->unit, smallBits($value->val), smallBits($value->prec));
    } elseif ($value instanceof Vertex) {
        array_push($out, smallBits($value->degree), smallBits($value->valuation));
    } elseif ($value instanceof RootValuation) {
        array_push($out, $value->numerator, $value->denominator, smallBits($value->multiplicity));
    } elseif ($value instanceof Int128) {
        array_push($out, $value->lo, $value->hi);
    } elseif ($type === 's') {
        $out[] = smallBits(is_bool($value) ? (int) $value : $value);
    } else {
        $out[] = $value;
    }
}

/** @return list<int> */
function encode(mixed $value, string $layout): array
{
    $out = [];
    if ($layout === 'jj') {
        encodeOne($out, $value->numerator, 'j');
        encodeOne($out, $value->denominator, 'j');
    } elseif (ctype_upper($layout)) {
        foreach ($value as $item) {
            encodeOne($out, $item, strtolower($layout));
        }
    } else {
        encodeOne($out, $value, $layout);
    }
    return $out;
}

/** @param array<int, true> $covered */
function replay(array $row, array &$covered): void
{
    $number = (int) $row[2];
    $covered[$number] = true;
    [$name, $input, $output, $order, $capacity] = FUNCTIONS[$number < 15 ? $number : $number - 2];
    $rest = slots($row[4]);
    $decoded = [];
    foreach (str_split($input) as $type) {
        $decoded[] = take($rest, $type);
    }
    check($rest === [], 'unconsumed input slots');
    $args = $order === [] ? $decoded : array_map(static fn (int $i): mixed => $decoded[$i], $order);
    if ($capacity !== 0) {
        $args[] = $capacity === -1 ? count($args[0]) : $capacity;
    }
    $status = (int) $row[6];
    try {
        $value = Padic::$name(...$args);
    } catch (PadicException $error) {
        $field = $error->field === '' ? '-' : $error->field;
        check($status !== 0 && $error->getCode() === $status && $field === $row[7], 'different error: ' . $error->getMessage());
        return;
    }
    check($status === 0, 'expected a failure with status ' . $status);
    $actual = encode($value, $output);
    check($actual === slots($row[5]), 'different result bits: ' . implode(',', $actual) . ' != ' . $row[5]);
}

$lines = file($argv[1] ?? '', FILE_IGNORE_NEW_LINES) ?: [];
$count = 0;
$end = -1;
$covered = [];
foreach ($lines as $line) {
    if (str_starts_with($line, "R\t")) {
        try {
            replay(explode("\t", $line), $covered);
        } catch (Throwable $error) {
            check(false, $line . ' -> ' . $error->getMessage());
        }
        ++$count;
    } elseif (str_starts_with($line, 'END ')) {
        $end = (int) substr($line, 4);
    }
}
check($count > 0 && $count === $end && end($lines) === 'END ' . $count, 'replay count mismatch');
$expected = array_values(array_diff(range(0, 47), [15, 16]));
$got = array_keys($covered);
sort($got);
check($got === $expected, 'missing function replay: ' . implode(',', $got));
// These functions have no replay data: the data comes from the Rust fixtures of the other functions.
echo "PHP replay: no replay data for newPadic, zero, errorKind, errorKindName and version; they are tested in errors.php\n";
echo 'PHP exact replay: ' . $count . ' rows, ' . count($covered) . " functions: PASS\n";
