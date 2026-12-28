<?php

declare(strict_types=1);

// Common start of the test programs: strict errors, the autoloader and a check function.

error_reporting(E_ALL);
set_error_handler(static function (int $level, string $message, string $file, int $line): bool {
    throw new ErrorException($message, 0, $level, $file, $line);
});

spl_autoload_register(static function (string $class): void {
    $prefix = 'RiceMath\\Padic\\';
    if (str_starts_with($class, $prefix)) {
        $file = dirname(__DIR__) . '/src/' . substr($class, strlen($prefix)) . '.php';
        if (is_file($file)) {
            require $file;
        }
    }
});

/** Stop the program with exit code 1 when the condition is false. */
function check(bool $condition, string $message): void
{
    if (!$condition) {
        fwrite(STDERR, 'FAIL: ' . $message . "\n");
        exit(1);
    }
}

/** Return the path of the repository root. */
function repoRoot(): string
{
    return dirname(__DIR__, 2);
}
