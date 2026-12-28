<?php

declare(strict_types=1);

require __DIR__ . '/bootstrap.php';

// The loader order: RICEMATH_PADIC_LIB, then php/lib, then the system search.
// Each case runs in a new PHP process, because the library is loaded one time for each process.

$library = getenv('RICEMATH_PADIC_LIB');
check(is_string($library) && is_file($library), 'RICEMATH_PADIC_LIB must name the built library');

/** @param array<string, string> $env  @return array{int, string} */
function child(array $env): array
{
    $code = 'require ' . var_export(__DIR__ . '/bootstrap.php', true) . ';'
        . 'try { echo RiceMath\Padic\Padic::version(); } catch (Throwable $e) { echo $e->getMessage(); exit(3); }';
    $command = [PHP_BINARY, '-d', 'ffi.enable=1', '-r', $code];
    $process = proc_open($command, [1 => ['pipe', 'w'], 2 => ['pipe', 'w']], $pipes, null, $env);
    check(is_resource($process), 'the child process did not start');
    $output = stream_get_contents($pipes[1]) . stream_get_contents($pipes[2]);
    return [proc_close($process), $output];
}

[$status, $output] = child(['RICEMATH_PADIC_LIB' => $library]);
check($status === 0 && $output !== '', 'the library in RICEMATH_PADIC_LIB did not load: ' . $output);

[$status, $output] = child(['RICEMATH_PADIC_LIB' => '/nonexistent/' . basename($library)]);
check($status === 3, 'a wrong RICEMATH_PADIC_LIB and no other library must fail: ' . $output);
foreach (['RICEMATH_PADIC_LIB', 'php/lib', 'system search', '/nonexistent/'] as $place) {
    check(str_contains($output, $place), 'the message does not name ' . $place . ': ' . $output);
}

[$status, $output] = child(['LD_LIBRARY_PATH' => dirname($library)]);
check($status === 0 && $output !== '', 'the system search did not load the library: ' . $output);

[$status, $output] = child([]);
check($status === 3 && str_contains($output, 'not set'), 'no place at all must fail and say so: ' . $output);
echo "PHP loader: PASS\n";
