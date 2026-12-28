<?php

declare(strict_types=1);

// The page php/README.md: no "in preparation" line, a table line for each function, and the example runs.
require __DIR__ . '/bootstrap.php';

use RiceMath\CubicEos\Cubiceos;

$page = (string) file_get_contents(dirname(__DIR__) . '/README.md');
check(!str_contains($page, '<!-- package: in preparation -->'), 'the page still says in preparation');
foreach (['## Release notes', '## Example', '## Errors', '## Functions', '### ffi.enable and a web server'] as $heading) {
    check(str_contains($page, $heading . "\n"), "the page has no section {$heading}");
}
foreach (['Maven Central', 'Packagist', 'NuGet', 'composer require ricemath/'] as $word) {
    check(!str_contains($page, $word), "the page names {$word}");
}
// One table line for each function of the headers.
preg_match('/php-function-table:begin -->(.*?)<!-- php-function-table:end/s', $page, $table);
check(isset($table[1]), 'the page has no function table');
$bases = [];
foreach (headerFunctions() as $name) {
    $bases[] = preg_replace('/_(u|f32|propagate)$/', '', preg_replace('/_(u|f32|propagate)$/', '', preg_replace('/_(u|f32)$/', '', substr($name, 12))));
}
foreach (array_unique($bases) as $base) {
    $camel = lcfirst(str_replace(' ', '', ucwords(str_replace('_', ' ', $base))));
    check(str_contains($table[1], '| `' . $camel . '` |'), "the table has no line for {$camel}");
}
// Run the example of the page and compare its output.
check(preg_match('/```php\n(.*?)\n```/s', $page, $code) === 1, 'the page has no php example');
check(preg_match('/<!-- expected output of the PHP example -->\n```text\n(.*?)\n```/s', $page, $expected) === 1, 'the page has no expected output');
$folder = repoRoot() . '/target/php';
if (!is_dir($folder)) {
    mkdir($folder, 0o777, true);
}
file_put_contents($folder . '/example.php', $code[1] . "\n");
$library = getenv('RICEMATH_CUBIC_EOS_LIB');
$command = 'cd ' . escapeshellarg(repoRoot()) . ' && ' . escapeshellarg(PHP_BINARY)
    . ' -d ffi.enable=1 -d error_reporting=-1 target/php/example.php 2>&1';
$output = (string) shell_exec($command);
check(trim($output) === trim($expected[1]), "the example output differs:\n{$output}\n--- expected:\n{$expected[1]}");
echo "page: passed, the example ran and its output agrees\n";
