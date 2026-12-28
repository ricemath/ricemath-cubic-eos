<?php

declare(strict_types=1);

// Each function of the C headers needs a PHP method or a line in php/not-in-this-package.tsv.
require __DIR__ . '/bootstrap.php';

use RiceMath\CubicEos\Cubiceos;

$names = headerFunctions();
check($names !== [], 'the headers have no function');
$reasons = notInPackage();
$missing = [];
$wrapped = 0;
foreach ($names as $name) {
    $method = Cubiceos::FUNCTIONS[$name] ?? null;
    if ($method !== null && method_exists(Cubiceos::class, $method)) {
        $wrapped++;
        continue;
    }
    if (!isset($reasons[$name]) || trim($reasons[$name]) === '') {
        $missing[] = $name;
    }
}
check($missing === [], 'no PHP call and no line in not-in-this-package.tsv for: ' . implode(', ', $missing));
foreach (array_keys(Cubiceos::FUNCTIONS) as $name) {
    check(in_array($name, $names, true), "the wrapper has {$name}, which the headers do not have");
}
foreach (array_keys($reasons) as $name) {
    check(in_array($name, $names, true), "not-in-this-package.tsv names {$name}, which the headers do not have");
    check(!isset(Cubiceos::FUNCTIONS[$name]), "{$name} has a PHP call and a line in not-in-this-package.tsv");
}
echo 'coverage: ' . count($names) . " functions in the headers, {$wrapped} wrapped, " . count($reasons) . " listed with a reason\n";
