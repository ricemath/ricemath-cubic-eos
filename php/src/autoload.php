<?php

declare(strict_types=1);

// Loads the classes of the package when Composer is not used.
spl_autoload_register(static function (string $class): void {
    $prefix = 'RiceMath\\CubicEos\\';
    if (!str_starts_with($class, $prefix)) {
        return;
    }
    $file = __DIR__ . '/' . substr($class, strlen($prefix)) . '.php';
    if (is_file($file)) {
        require_once $file;
    }
});
