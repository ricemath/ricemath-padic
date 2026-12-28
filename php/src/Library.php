<?php

declare(strict_types=1);

namespace RiceMath\Padic;

/** Load the C library once for each process and keep the FFI object. */
final class Library
{
    public const NAME = 'ricemath_padic_capi';

    private static ?\FFI $ffi = null;

    /**
     * Return the FFI object of the C library.
     *
     * Order of the search: the file in the environment variable RICEMATH_PADIC_LIB, the file in
     * the folder php/lib of this package, then the system search of the operating system.
     * When no place works, the exception names each place that was tried.
     */
    public static function ffi(): \FFI
    {
        if (self::$ffi === null) {
            self::$ffi = self::load();
        }
        return self::$ffi;
    }

    /** Return the file name of the C library on this operating system. */
    public static function fileName(): string
    {
        return match (PHP_OS_FAMILY) {
            'Windows' => self::NAME . '.dll',
            'Darwin' => 'lib' . self::NAME . '.dylib',
            default => 'lib' . self::NAME . '.so',
        };
    }

    private static function load(): \FFI
    {
        $header = file_get_contents(__DIR__ . '/declarations.h');
        if ($header === false) {
            throw PadicException::invalid('declarations', 'the file declarations.h cannot be read');
        }
        $tried = [];
        $configured = getenv('RICEMATH_PADIC_LIB');
        $places = [
            'RICEMATH_PADIC_LIB' => $configured === false || $configured === '' ? null : $configured,
            'php/lib' => dirname(__DIR__) . '/lib/' . self::fileName(),
            'system search' => self::fileName(),
        ];
        foreach ($places as $label => $place) {
            if ($place === null) {
                $tried[] = $label . ': not set';
                continue;
            }
            if ($label !== 'system search' && !is_file($place)) {
                $tried[] = $label . ': no file ' . $place;
                continue;
            }
            try {
                return \FFI::cdef($header, $place);
            } catch (\Throwable $error) {
                $tried[] = $label . ' (' . $place . '): ' . $error->getMessage();
            }
        }
        throw PadicException::invalid('library', 'the C library was not loaded; tried: ' . implode('; ', $tried));
    }
}
