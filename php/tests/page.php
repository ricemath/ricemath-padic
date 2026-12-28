<?php

declare(strict_types=1);

require __DIR__ . '/bootstrap.php';

// Read php/README.md: write the example programs and their expected output to the folder in argv[1],
// and check that the page has no "in preparation" line, has release notes and a table line for each function.

$directory = $argv[1] ?? '';
check($directory !== '', 'the first argument is the folder for the example files');
if (!is_dir($directory)) {
    check(mkdir($directory, 0777, true), 'the folder cannot be made: ' . $directory);
}
$page = file_get_contents(dirname(__DIR__) . '/README.md');
check($page !== false, 'the page cannot be read');
check(!str_contains($page, '<!-- package: in preparation -->'), 'the page still says in preparation');
check(str_contains($page, '## Release notes'), 'no release notes');
foreach (['Maven Central', 'Packagist', 'NuGet'] as $index) {
    check(!str_contains($page, $index), 'the page names a package index: ' . $index);
}

preg_match_all('/```php\n(.*?)```/s', $page, $code);
preg_match_all('/```text\n(.*?)```/s', $page, $text);
check(count($code[1]) === 2 && count($text[1]) >= 2, 'the page needs two php blocks and two text blocks');
foreach (['Example', 'ErrorExample'] as $i => $name) {
    check(file_put_contents($directory . '/' . $name . '.php', $code[1][$i]) !== false, 'write ' . $name);
    check(file_put_contents($directory . '/' . $name . '.expected', $text[1][$i]) !== false, 'write expected ' . $name);
}

// A table line for each public static method and for the two Int128 constructors.
preg_match_all('/^\| `([^`]+)`/m', $page, $rows);
$listed = array_flip($rows[1]);
$wanted = ['Int128::fromInt', 'Int128::fromU64'];
foreach ((new ReflectionClass(RiceMath\Padic\Padic::class))->getMethods(ReflectionMethod::IS_PUBLIC) as $method) {
    $wanted[] = $method->getName();
}
$missing = array_filter($wanted, static fn (string $name): bool => !isset($listed[$name]));
check($missing === [], 'no table line for: ' . implode(', ', $missing));

// The table must also name each C function that the header has, by its PHP name.
$header = file_get_contents(repoRoot() . '/capi/include/ricemath_padic.h');
preg_match_all('/^int32_t (rm_padic_\w+)\(|^const char \*(rm_padic_\w+)\(/m', (string) $header, $found);
foreach (array_filter(array_merge($found[1], $found[2])) as $c) {
    $camel = lcfirst(str_replace('_', '', ucwords(substr($c, strlen('rm_padic_')), '_')));
    $camel = $camel === 'new' ? 'newPadic' : $camel;
    check(isset($listed[$camel]), 'no table line for the C function ' . $c . ' (' . $camel . ')');
}
echo "PHP page: example files written, every function has a table line: PASS\n";
