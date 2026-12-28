<?php

declare(strict_types=1);

require __DIR__ . '/bootstrap.php';

use RiceMath\CubicEos\CubicEosException;
use RiceMath\CubicEos\ErrorKind;
use RiceMath\CubicEos\Library;

// The order of the places that the loader tries.
$places = Library::candidates('/some/folder/lib.so');
check($places[0] === '/some/folder/lib.so', 'the environment variable comes first');
check(str_contains($places[1], '/php/lib/') || str_contains($places[1], '/lib/'), 'php/lib comes second');
check(end($places) === 'ricemath_cubic_eos_capi.dll', 'the system search comes last');
$none = Library::candidates('');
check($none[0] !== '' && !str_starts_with($none[0], '/some'), 'an empty variable is ignored');

// The library opens with the path that the gate sets, and a second call gives the same object.
check(Library::ffi() === Library::ffi(), 'the library loads one time');

// A wrong path in a new process: the exception names what was tried.
$script = 'require ' . var_export(__DIR__ . '/bootstrap.php', true) . ';'
    . 'try { RiceMath\CubicEos\Library::ffi(); echo "loaded"; }'
    . 'catch (RiceMath\CubicEos\CubicEosException $e) { echo $e->kind->name, "|", $e->getMessage(); }';
$command = escapeshellarg(PHP_BINARY) . ' -d ffi.enable=1 -r ' . escapeshellarg($script);
$output = (string) shell_exec('RICEMATH_CUBIC_EOS_LIB=/no/such/folder/lib.so ' . $command . ' 2>&1');
$libFolder = dirname(__DIR__) . '/lib/';
if (!is_file($libFolder . 'libricemath_cubic_eos_capi.so')) {
    check(str_starts_with($output, 'LibraryNotFound|'), 'wrong path gives LibraryNotFound: ' . $output);
    check(str_contains($output, '/no/such/folder/lib.so'), 'the message names the wrong path');
    check(str_contains($output, 'libricemath_cubic_eos_capi.so'), 'the message names the other places');
} else {
    check($output === 'loaded' || str_contains($output, '/no/such/folder/lib.so'), 'wrong path falls back: ' . $output);
}
check(ErrorKind::LibraryNotFound->value === 100, 'kind number');
echo "loader: passed\n";
