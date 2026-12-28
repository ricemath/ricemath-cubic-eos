<?php

declare(strict_types=1);

require __DIR__ . '/bootstrap.php';

use RiceMath\CubicEos\Component;
use RiceMath\CubicEos\Cubiceos;
use RiceMath\CubicEos\CubicEosException;
use RiceMath\CubicEos\ErrorKind;
use RiceMath\CubicEos\Measured;
use RiceMath\CubicEos\Mixture;

$good = new Component(190.56, 4.599e6, 0.011);
try {
    Cubiceos::pureB(Cubiceos::FAMILY_PR, new Component(-1.0, 4.599e6, 0.011));
    check(false, 'a negative tc was accepted');
} catch (CubicEosException $error) {
    check($error->kind === ErrorKind::InvalidInput, 'kind of a negative tc');
    check($error->field === 'tc', 'field of a negative tc is ' . $error->field);
    check($error->argumentPosition === 1, 'argument position is ' . $error->argumentPosition);
    check($error->reason !== '', 'the reason is empty');
}
try {
    Cubiceos::ptFlash(new Mixture(Cubiceos::FAMILY_PR, [$good]), [1.0], 0.0, 1.0e5);
    check(false, 'a zero temperature was accepted');
} catch (CubicEosException $error) {
    check($error->field === 't', 'field of a zero temperature is ' . $error->field);
}
try {
    Cubiceos::pureAPropagate(Cubiceos::FAMILY_PR, [190.56, 4.599e6, 0.011, 250.0], [-1.0, 1.0, 1.0, 1.0], null);
    check(false, 'a negative standard deviation was accepted');
} catch (CubicEosException $error) {
    check($error->kind === ErrorKind::BadStdDev, 'kind of a negative standard deviation: ' . $error->kind->name);
}
try {
    Cubiceos::pureAPropagate(Cubiceos::FAMILY_PR, [190.56, 4.599e6, 0.011, 250.0], [0.1, 1.0, 1.0, 1.0], [[1.0]]);
    check(false, 'a wrong correlation matrix was accepted');
} catch (CubicEosException $error) {
    check($error->kind === ErrorKind::BadArgument, 'kind of a wrong correlation matrix');
}
try {
    Cubiceos::omegaA('PR');
    check(false, 'a string family was accepted');
} catch (CubicEosException|TypeError $error) {
    check(true, 'type error');
}
try {
    Cubiceos::lnPhi(new Mixture(Cubiceos::FAMILY_PR, [$good]), ['a'], 300.0, 1.0e5, 1.0);
    check(false, 'a string in an array was accepted');
} catch (CubicEosException $error) {
    check($error->kind === ErrorKind::BadArgument, 'kind of a bad array item');
}
$nan = Cubiceos::pureAMeasured(Cubiceos::FAMILY_PR, new RiceMath\CubicEos\MeasuredComponent(new Measured(190.56, 0.05), new Measured(4.599e6, 5.0e3), new Measured(0.011, 0.002)), new Measured(250.0, 0.1));
check($nan->stdDev > 0.0 && $nan->note === 0, 'measured result');
check(Cubiceos::version() !== '', 'version');
echo "errors: passed\n";
