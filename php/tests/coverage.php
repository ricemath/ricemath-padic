<?php

declare(strict_types=1);

require __DIR__ . '/bootstrap.php';

// Every C function of the header needs a call in the wrapper or a line in not-in-this-package.tsv.

$header = file_get_contents(repoRoot() . '/capi/include/ricemath_padic.h');
check($header !== false, 'the C header cannot be read');
preg_match_all('/^(?:static inline )?(?:int32_t |const char \*|rm_padic_int128 )(rm_padic_\w+)\(/m', $header, $found);
$names = array_unique($found[1]);
check($names !== [], 'no function name was found in the C header');

$source = '';
foreach (glob(dirname(__DIR__) . '/src/*.php') ?: [] as $file) {
    $source .= file_get_contents($file);
}
$excluded = [];
foreach (file(dirname(__DIR__) . '/not-in-this-package.tsv', FILE_IGNORE_NEW_LINES | FILE_SKIP_EMPTY_LINES) ?: [] as $line) {
    if (str_starts_with($line, '#') || $line === '') {
        continue;
    }
    $parts = explode("\t", $line, 2);
    check(count($parts) === 2 && trim($parts[1]) !== '', 'a line of not-in-this-package.tsv has no reason: ' . $line);
    check(in_array($parts[0], $names, true), 'not-in-this-package.tsv names a function that is not in the header: ' . $parts[0]);
    $excluded[$parts[0]] = $parts[1];
}

$missing = [];
$called = 0;
foreach ($names as $name) {
    if (str_contains($source, "'" . $name . "'") || str_contains($source, '->' . $name . '(')) {
        ++$called;
        check(!isset($excluded[$name]), 'a function with a call is also in not-in-this-package.tsv: ' . $name);
    } elseif (!isset($excluded[$name])) {
        $missing[] = $name;
    }
}
check($missing === [], 'no PHP call and no line in not-in-this-package.tsv for: ' . implode(', ', $missing));

// The declarations must hold each function of the header.
$declarations = file_get_contents(dirname(__DIR__) . '/src/declarations.h');
foreach ($names as $name) {
    if (!isset($excluded[$name])) {
        check(is_string($declarations) && str_contains($declarations, $name . '('), 'declarations.h lacks ' . $name);
    }
}
echo 'PHP coverage: ' . $called . ' functions called, ' . count($excluded) . " not in this package: PASS\n";
