<?php

declare(strict_types=1);

// A failed call throws SkyException with the fields of the C error detail.
require_once __DIR__ . '/support.php';

use RiceMath\Sky\Sky;
use RiceMath\Sky\SkyErrorKind;
use RiceMath\Sky\SkyException;

try {
    Sky::julianDay(2024, 13, 1.0);
    check(false, 'julianDay with month 13 did not throw');
} catch (SkyException $error) {
    check($error->kind === SkyErrorKind::InvalidInput, 'kind is not InvalidInput');
    check($error->field === 'month', 'field is ' . $error->field);
    check($error->reason !== '', 'reason is empty');
    check($error->errorCode === 1 + 256 * 2, 'code is ' . $error->errorCode);
    check(str_starts_with($error->getMessage(), 'invalid_input: month: '), $error->getMessage());
    echo $error->getMessage() . "\n";
}
try {
    Sky::deltaTPropagate([2000.0], [-1.0]);
    check(false, 'a negative standard deviation did not throw');
} catch (SkyException $error) {
    check($error->kind === SkyErrorKind::InvalidInput, 'std_dev: kind ' . $error->kind->name);
    check($error->field === 'std_dev', 'std_dev: field ' . $error->field);
}
try {
    Sky::deltaTPropagate([2000.0, 1.0], [0.1, 0.1]);
    check(false, 'a wrong input count did not throw');
} catch (InvalidArgumentException) {
    check(true, 'ok');
}
$result = Sky::deltaTPropagate([2000.0], [0.1], null, true);
check($result->values[0] === Sky::deltaT(2000.0), 'propagate value differs from the plain call');
check($result->stdDevs[0] > 0.0, 'standard deviation is not positive');
check($result->gradient !== null && count($result->gradient[0]) === 1, 'gradient shape');
check(Sky::noteText(1) !== '', 'note text of kind 1 is empty');
$single = Sky::deltaTPropagateF32([2000.0], [0.1]);
check(abs($single->values[0] - $result->values[0]) < 1e-3 * abs($result->values[0]), 'float form differs');
finish('errors');
