<?php

declare(strict_types=1);

// Shared helpers of the plain test programs. A failed check ends the program with exit code 1.
error_reporting(E_ALL);
set_error_handler(static function (int $no, string $text, string $file, int $line): bool {
    fwrite(STDERR, "PHP message ({$no}) in {$file}:{$line}: {$text}\n");
    exit(1);
});
require_once dirname(__DIR__) . '/src/autoload.php';

/** Return the root folder of the repository. */
function repoRoot(): string
{
    return dirname(__DIR__, 2);
}

/** End the program with exit code 1 when the condition is false. */
function check(bool $condition, string $message): void
{
    if (!$condition) {
        fwrite(STDERR, "FAILED: {$message}\n");
        exit(1);
    }
}

/** Return true when two numbers agree within a relative tolerance. */
function close(float $a, float $b, float $tolerance): bool
{
    if (is_nan($a) || is_nan($b)) {
        return is_nan($a) && is_nan($b);
    }

    return abs($a - $b) <= $tolerance * max(1.0, abs($b));
}

/** Read the file of the functions that this package does not wrap: C name to reason. */
function notInPackage(): array
{
    $list = [];
    foreach (file(dirname(__DIR__) . '/not-in-this-package.tsv', FILE_IGNORE_NEW_LINES | FILE_SKIP_EMPTY_LINES) as $line) {
        if (str_starts_with($line, '#')) {
            continue;
        }
        [$name, $reason] = explode("\t", $line, 2);
        $list[$name] = $reason;
    }

    return $list;
}

/** Read the function names of the C headers. */
function headerFunctions(): array
{
    $names = [];
    foreach (['ricemath_cubiceos.h', 'ricemath_cubic_eos_uncertain.h'] as $file) {
        $text = (string) file_get_contents(repoRoot() . '/capi/include/' . $file);
        preg_match_all('/^(?:int32_t|const char \*)\s*(rm_cubiceos_\w+)\(/m', $text, $found);
        array_push($names, ...$found[1]);
    }

    return array_values(array_unique($names));
}
