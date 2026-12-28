<?php

declare(strict_types=1);

namespace RiceMath\CubicEos;

/** Loads the C library one time. Order: RICEMATH_CUBIC_EOS_LIB, then php/lib/, then the system search. */
final class Library
{
    private static ?\FFI $ffi = null;

    /** The names of the library file on the three desktop systems. */
    private const NAMES = ['libricemath_cubic_eos_capi.so', 'libricemath_cubic_eos_capi.dylib', 'ricemath_cubic_eos_capi.dll'];

    /** Return the FFI object. It throws a CubicEosException that names what was tried. */
    public static function ffi(): \FFI
    {
        return self::$ffi ??= self::load();
    }

    /** List the places that the loader tries, in order. */
    public static function candidates(?string $env = null): array
    {
        $env ??= getenv('RICEMATH_CUBIC_EOS_LIB');
        $list = [];
        if (is_string($env) && $env !== '') {
            $list[] = $env;
        }
        foreach (self::NAMES as $name) {
            $list[] = dirname(__DIR__) . '/lib/' . $name;
        }
        foreach (self::NAMES as $name) {
            $list[] = $name;
        }

        return $list;
    }

    private static function load(): \FFI
    {
        if (!extension_loaded('ffi')) {
            throw CubicEosException::of(ErrorKind::LibraryNotFound, 'the PHP extension ffi is not loaded');
        }
        $code = (string) file_get_contents(__DIR__ . '/declarations.h');
        $tried = [];
        foreach (self::candidates() as $path) {
            $isFile = str_contains($path, '/') || str_contains($path, '\\');
            if ($isFile && !is_file($path)) {
                $tried[] = "{$path} (no such file)";
                continue;
            }
            try {
                return \FFI::cdef($code, $path);
            } catch (\FFI\Exception $error) {
                $tried[] = "{$path} ({$error->getMessage()})";
            }
        }
        throw CubicEosException::of(
            ErrorKind::LibraryNotFound,
            'the C library was not found; tried: ' . implode('; ', $tried),
        );
    }
}
