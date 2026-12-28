<?php

declare(strict_types=1);

// Load the classes of the namespace RiceMath\Padic without Composer.

spl_autoload_register(static function (string $class): void {
    $prefix = 'RiceMath\\Padic\\';
    if (str_starts_with($class, $prefix)) {
        $file = __DIR__ . '/src/' . substr($class, strlen($prefix)) . '.php';
        if (is_file($file)) {
            require $file;
        }
    }
});
