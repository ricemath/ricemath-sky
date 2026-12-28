<?php

declare(strict_types=1);

namespace RiceMath\Sky;

/** Load the C library with FFI. The order is RICEMATH_SKY_LIB, php/lib/, then the system search. */
final class Library
{
    private static ?\FFI $ffi = null;

    /** Return the FFI object. It loads the library at the first call. */
    public static function ffi(): \FFI
    {
        return self::$ffi ??= self::load();
    }

    /** Forget the loaded library, so that the next call loads it again. */
    public static function reset(): void
    {
        self::$ffi = null;
    }

    /** Return the file name of the C library for this system. */
    public static function fileName(): string
    {
        return match (PHP_OS_FAMILY) {
            'Darwin' => 'libricemath_sky_capi.dylib',
            'Windows' => 'ricemath_sky_capi.dll',
            default => 'libricemath_sky_capi.so',
        };
    }

    /** Return the places that the loader tries, in order. */
    public static function candidates(): array
    {
        $list = [];
        $env = getenv('RICEMATH_SKY_LIB');
        if ($env !== false && $env !== '') {
            $list[] = ['RICEMATH_SKY_LIB', $env];
        }
        $local = dirname(__DIR__) . '/lib/' . self::fileName();
        if (is_file($local)) {
            $list[] = ['php/lib/', $local];
        }
        $list[] = ['system search', self::fileName()];
        return $list;
    }

    /** Read a C text: a string, or a char array that ends with a zero byte. */
    public static function text(mixed $value): string
    {
        $text = is_string($value) ? $value : \FFI::string($value);
        return explode("\0", $text, 2)[0];
    }

    private static function load(): \FFI
    {
        if (!extension_loaded('ffi')) {
            throw SkyException::load('the PHP extension ffi is not loaded; set ffi.enable=1');
        }
        $code = (string) file_get_contents(__DIR__ . '/declarations.h');
        $tried = [];
        foreach (self::candidates() as [$source, $path]) {
            try {
                return \FFI::cdef($code, $path);
            } catch (\FFI\Exception $error) {
                $tried[] = $source . ' (' . $path . '): ' . $error->getMessage();
            }
        }
        $reason = 'cannot load ' . self::fileName() . '; tried: ' . implode('; ', $tried);
        throw SkyException::load($reason);
    }
}
