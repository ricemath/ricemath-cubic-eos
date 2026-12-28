<?php

declare(strict_types=1);

// Replays the data that the Java tests replay, with the tolerances of the Java tests.
// Arguments: fixture_results.tsv, wasm/src/lib.rs (the function names), uncertain_reference.tsv.
require __DIR__ . '/bootstrap.php';

use RiceMath\CubicEos\Component;
use RiceMath\CubicEos\Cubiceos;
use RiceMath\CubicEos\CubicEosException;
use RiceMath\CubicEos\Measured;
use RiceMath\CubicEos\MeasuredComponent;
use RiceMath\CubicEos\Mixture;
use RiceMath\CubicEos\Propagated;
use RiceMath\CubicEos\Result;
use RiceMath\CubicEos\UncertainResult;

/** Read a comma list of hexadecimal bit patterns, or "-" for none. */
function parseBits(string $text): array
{
    if ($text === '-') {
        return [];
    }

    return array_map(static fn (string $h): float => unpack('E', (string) hex2bin(str_pad($h, 16, '0', STR_PAD_LEFT)))[1], explode(',', $text));
}

/** Decode the inputs of one call, in the order of the parameters, as the Java replay does. */
function decode(array $spec, array $values): array
{
    $pos = 0;
    $next = static function () use (&$pos, $values): float {
        return $values[$pos++];
    };
    $n = 0;
    $args = [];
    $first = true;
    $component = static fn (): Component => new Component($next(), $next(), $next());
    foreach ($spec['args'] as $token) {
        $kind = $token[0];
        if (!in_array($kind, ['int', 'real', 'reals', 'comps', 'comp', 'mixture', 'sin'], true)) {
            continue;
        }
        if ($first && $kind === 'reals') {
            $n = (int) $next();
        }
        $first = false;
        if ($kind === 'int') {
            $args[] = (int) $next();
        } elseif ($kind === 'real') {
            $args[] = $next();
        } elseif ($kind === 'reals') {
            $args[] = array_map(static fn (int $i): float => $next(), range(1, $n));
        } elseif ($kind === 'comps') {
            $n = (int) $next();
            $args[] = array_map(static fn (int $i): Component => $component(), range(1, $n));
        } elseif ($kind === 'comp') {
            $args[] = $component();
        } elseif ($kind === 'sin') {
            $args[] = new Result(['a' => $next(), 'b' => $next(), 'daDt' => $next()]);
        } else {
            $family = (int) $next();
            $n = (int) $next();
            $comps = array_map(static fn (int $i): Component => $component(), range(1, $n));
            $count = (int) $next();
            $kij = array_map(static fn (int $i): float => $next(), $count > 0 ? range(1, $count) : []);
            $args[] = new Mixture($family, $comps, $count > 0 ? $kij : null);
        }
    }

    return $args;
}

/** Flatten a result as the Java replay does. */
function flatten(mixed $result): array
{
    if (is_float($result) || is_int($result)) {
        return [(float) $result];
    }
    if (is_array($result)) {
        return array_map('floatval', $result);
    }
    $v = $result->values;
    if (isset($v['phase'], $v['iterations'])) {
        $out = [(float) $v['phase'], $v['v'], $v['zLiquid'], $v['zVapor'], (float) $v['iterations']];

        return array_merge($out, $v['x'], $v['y']);
    }
    $out = [];
    // The Java records list the single numbers first, then the arrays.
    $v = array_filter($v, 'is_scalar') + array_filter($v, 'is_array');
    foreach ($v as $name => $part) {
        if ($name === 'k') {
            continue;
        }
        $out = array_merge($out, is_array($part) ? array_map('floatval', $part) : [(float) $part]);
    }

    return $out;
}

/** Read the function names that the fixture rows number. */
function functionNames(string $file): array
{
    $text = (string) file_get_contents($file);
    check(preg_match('/FUNCTION_NAMES: \[&CStr; \d+\] = \[(.*?)\];/s', $text, $block) === 1, 'function names not found');
    preg_match_all('/c"(\w+)"/', $block[1], $names);

    return $names[1];
}

function replayRows(string $file, string $librs): void
{
    $names = functionNames($librs);
    $reasons = notInPackage();
    $rows = 0;
    $errors = 0;
    $bad = 0;
    $declared = -1;
    $skipped = [];
    foreach (file($file, FILE_IGNORE_NEW_LINES) as $line) {
        if (str_starts_with($line, 'END ')) {
            $declared = (int) trim(substr($line, 4));
        }
        if (!str_starts_with($line, "R\t")) {
            continue;
        }
        $f = explode("\t", $line);
        $f32 = $f[1] === 'f32';
        $rows++;
        $c = 'rm_cubiceos_' . $names[(int) $f[2]] . ($f32 ? '_f32' : '');
        $method = Cubiceos::FUNCTIONS[$c] ?? null;
        if ($method === null) {
            $skipped[$c] = $reasons[$c] ?? 'no PHP call';
            continue;
        }
        $GLOBALS['replayed'][$c] = true;
        $want = parseBits($f[5]);
        $status = (int) $f[6];
        try {
            $args = decode(Cubiceos::SPECS[$c], parseBits($f[4]));
            $got = flatten(Cubiceos::$method(...$args));
            $tol = $f32 ? 1e-6 : 1e-12;
            $ok = $status === 0 && count($got) === count($want);
            for ($i = 0; $ok && $i < count($want); $i++) {
                $ok = close($got[$i], $want[$i], $tol);
            }
            if (!$ok) {
                fwrite(STDERR, "{$f[3]} {$method}: got " . json_encode($got) . ' want ' . json_encode($want) . " status {$status}\n");
                $bad++;
            }
        } catch (CubicEosException $e) {
            if ($status !== 0 && $e->kind->value === ($status & 255)) {
                $errors++;
            } else {
                fwrite(STDERR, "{$f[3]} {$method}: {$e->getMessage()} status {$status}\n");
                $bad++;
            }
        }
    }
    foreach ($skipped as $name => $reason) {
        echo "no replay data for {$name}: {$reason}\n";
    }
    check($rows > 0 && $declared === $rows && $bad === 0, "rows {$rows} declared {$declared} bad {$bad}");
    echo "replay: {$rows} rows agree ({$errors} rejected as in the data, " . count($skipped) . " functions not in this package)\n";
}

/** Replay the stable-flash references in double and in float. */
function replayStable(): void
{
    $cases = [];
    foreach (file(repoRoot() . '/tests/fixtures/cases.tsv', FILE_IGNORE_NEW_LINES) as $line) {
        $f = explode("\t", $line);
        if (count($f) === 3) {
            $cases[$f[0]][$f[1]] = $f[2] === '-' ? [] : array_map('floatval', explode(',', $f[2]));
        }
    }
    $rows = 0;
    foreach (file(repoRoot() . '/tests/data/flash_stable.tsv', FILE_IGNORE_NEW_LINES) as $line) {
        if (!str_starts_with($line, "pt_flash_stable\t")) {
            continue;
        }
        $f = explode("\t", $line);
        $c = $cases[$f[2]];
        $comps = [];
        foreach (array_keys($c['tc']) as $i) {
            $comps[] = new Component($c['tc'][$i], $c['pc'][$i], $c['omega'][$i]);
        }
        $single = $f[5] === '32';
        $mix = new Mixture((int) $f[1], $comps, $c['kij'] === [] ? null : $c['kij']);
        $result = $single
            ? Cubiceos::ptFlashStableF32($mix, $c['x'], (float) $f[3], (float) $f[4])
            : Cubiceos::ptFlashStable($mix, $c['x'], (float) $f[3], (float) $f[4]);
        $got = array_merge([$result->get('v'), $result->get('zLiquid'), $result->get('zVapor')], $result->get('x'), $result->get('y'));
        foreach ([7, 8] as $col) {
            $expected = array_map('floatval', explode(',', $f[$col]));
            check(count($got) === count($expected), "stable flash length: {$line}");
            foreach ($expected as $i => $e) {
                $ulp = $single ? 1.1920928955078125e-7 : 2.220446049250313e-16;
                check(abs($got[$i] - $e) <= (float) $f[6] * $ulp * abs($e), "stable flash value {$i}: {$line}");
            }
        }
        try {
            Cubiceos::ptFlashStable($mix, $c['x'], 0.0, (float) $f[4]);
            check(false, 'an invalid temperature was accepted');
        } catch (CubicEosException $e) {
            check($e->field === 't', 'field of the stable flash error');
        }
        $rows++;
    }
    check($rows > 0, 'no stable-flash references');
    echo "replay: stable flash, {$rows} reference rows agree in both routes\n";
}

function relClose(float $a, float $b, float $rel): bool
{
    return abs($a - $b) <= $rel * max(abs($a), abs($b)) + 1e-300;
}

/** Replay the uncertainty reference table through the Measured and Propagate forms. */
function replayUncertain(string $file): void
{
    $comp = ['pure_b', 'wilson_k', 'wilson_ln_k', 'wilson_pressure', 'pure_a_derivs', 'pressure_alpha',
        'z_alpha', 'ln_phi_alpha', 'saturation_pressure', 'saturation_temperature', 'saturation_z'];
    $noFamily = ['wilson_k', 'wilson_ln_k', 'wilson_pressure', 'ln_phi_shift', 'alpha_derivs'];
    $forms = ['alpha_derivs', 'pure_a_derivs', 'pressure_alpha', 'z_alpha', 'ln_phi_alpha'];
    $phased = ['z_phase', 'z_alpha', 'ln_phi_alpha'];
    $count = 0;
    foreach (file($file, FILE_IGNORE_NEW_LINES) as $line) {
        if (str_starts_with($line, '#') || str_starts_with($line, 'function')) {
            continue;
        }
        $row = explode("\t", $line);
        $name = $row[0];
        $xs = array_map('floatval', explode(',', $row[4]));
        $sd = array_map(static fn (float $x): float => abs($x) * 1e-6 + 1e-12, $xs);
        $measured = array_map(static fn (float $x, float $s): Measured => new Measured($x, $s), $xs, $sd);
        $exact = in_array($name, $noFamily, true) ? [] : [(int) $row[1]];
        if (in_array($name, $forms, true)) {
            $code = 0;
            $p = [0.0, 0.0, 0.0];
            if (str_starts_with($row[2], 'twu') || str_starts_with($row[2], 'mc')) {
                $code = str_starts_with($row[2], 'twu') ? 1 : 2;
                $p = array_map('floatval', explode(',', substr($row[2], (int) strpos($row[2], ':') + 1)));
            }
            $exact = array_merge($exact, [$code], $p);
        }
        $phase = in_array($name, $phased, true) ? [(int) $row[3]] : [];
        $inputs = in_array($name, $comp, true)
            ? array_merge([new MeasuredComponent($measured[0], $measured[1], $measured[2])], array_slice($measured, 3))
            : $measured;
        $camel = lcfirst(str_replace(' ', '', ucwords(str_replace('_', ' ', $name))));
        $kind = $name === 'z_phase' || $name === 'z_alpha' ? 'tail' : ($name === 'ln_phi_alpha' ? 'tail' : 'none');
        $results = Cubiceos::{$camel . 'Measured'}(...array_merge($exact, $inputs, $phase));
        $results = is_array($results) ? $results : [$results];
        $propagated = Cubiceos::{$camel . 'Propagate'}(...array_merge(
            array_slice($exact, 0, count($exact)),
            in_array($name, $phased, true) ? $phase : [],
            [$xs, $sd, null],
        ));
        $want = (float) $row[6];
        $grad = array_map('floatval', explode(',', $row[7]));
        $index = 0;
        if ($name === 'z_roots') {
            $best = null;
            foreach ($results as $i => $r) {
                if (!is_nan($r->value) && ($best === null || abs($r->value - $want) < abs($results[$best]->value - $want))) {
                    $best = $i;
                }
            }
            $index = $best ?? 0;
        } elseif (in_array($row[5], ['z_v', 'd1', 'z'], true)) {
            $index = count($results) > 1 ? 1 : 0;
        } elseif ($row[5] === 'd2') {
            $index = 2;
        }
        $r = $results[$index];
        $id = "{$name} {$row[1]} {$row[2]} {$row[3]} {$row[4]} {$row[5]}";
        check(!is_nan($r->value), "unavailable: {$id}");
        check(relClose($r->value, $want, 1e-9), "value {$r->value} vs {$want} for {$id}");
        $g = $propagated->gradient[$index];
        $var = 0.0;
        foreach ($grad as $i => $gi) {
            $tol = 1e-6 * max(abs($gi), abs($want) / max(abs($xs[$i]), 1e-300)) + 1e-14;
            check(abs(($g[$i] ?? 0.0) - $gi) <= $tol, "gradient {$i}: " . ($g[$i] ?? 0.0) . " vs {$gi} for {$id}");
            $var += $gi * $gi * $sd[$i] * $sd[$i];
        }
        $w = sqrt($var);
        check(abs($r->stdDev - $w) <= 1e-5 * $w + 1e-14, "stdDev {$r->stdDev} vs {$w} for {$id}");
        $GLOBALS['replayed']['rm_cubiceos_' . $name . '_u'] = true;
        $GLOBALS['replayed']['rm_cubiceos_' . $name . '_propagate'] = true;
        $count++;
    }
    check($count >= 380, "only {$count} uncertainty rows replayed");
    echo "replay: uncertainty, {$count} rows agree (value, standard deviation, gradient)\n";
}

$replayed = [];
$argv = $_SERVER['argv'];
check(count($argv) >= 4, 'usage: replay.php fixture_results.tsv wasm/src/lib.rs uncertain_reference.tsv');
replayStable();
replayRows($argv[1], $argv[2]);
replayUncertain($argv[3]);
foreach (array_keys(Cubiceos::FUNCTIONS) as $name) {
    if (!isset($replayed[$name])) {
        echo "no replay data for {$name}: the data has no row for this function or form\n";
    }
}
