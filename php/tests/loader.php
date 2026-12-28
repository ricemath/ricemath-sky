<?php

declare(strict_types=1);

// The loader tries RICEMATH_SKY_LIB, then php/lib/, then the system search, and names what it tried.
require_once __DIR__ . '/support.php';

use RiceMath\Sky\Library;
use RiceMath\Sky\Sky;
use RiceMath\Sky\SkyErrorKind;
use RiceMath\Sky\SkyException;

$good = (string) getenv('RICEMATH_SKY_LIB');
check($good !== '' && is_file($good), 'RICEMATH_SKY_LIB must name the built library');
$order = array_column(Library::candidates(), 0);
check($order[0] === 'RICEMATH_SKY_LIB' && end($order) === 'system search', 'order: ' . implode(',', $order));
check(Sky::version() !== '', 'version is empty');

putenv('RICEMATH_SKY_LIB=/nonexistent/libricemath_sky_capi.so');
Library::reset();
try {
    Sky::version();
    check(false, 'a bad library path did not fail at the first path');
} catch (SkyException $error) {
    check($error->kind === SkyErrorKind::Load, 'kind is not Load');
    check(str_contains($error->getMessage(), '/nonexistent/libricemath_sky_capi.so'), 'path is not named');
    check(str_contains($error->getMessage(), 'RICEMATH_SKY_LIB'), 'source is not named');
    check(str_contains($error->getMessage(), 'system search'), 'the system search is not named');
}
putenv('RICEMATH_SKY_LIB=' . $good);
Library::reset();
check(Sky::version() !== '', 'the library does not load again');
finish('loader');
