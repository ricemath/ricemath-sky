<?php

declare(strict_types=1);

// Replay the rows that the C reference program prints (the data of the Java tests), bit for bit.
// Usage: php replay.php <replay.tsv>
require_once __DIR__ . '/support.php';

use RiceMath\Sky\Sky;
use RiceMath\Sky\SkyException;

/** Parse a C hexadecimal float such as 0x1.8p+1, or nan, inf. */
function parse_hex_float(string $text): float
{
    $text = strtolower(trim($text));
    $sign = 1.0;
    if (str_starts_with($text, '-')) {
        $sign = -1.0;
        $text = substr($text, 1);
    }
    if (str_contains($text, 'nan')) {
        return NAN;
    }
    if (str_contains($text, 'inf')) {
        return $sign * INF;
    }
    if (!str_starts_with($text, '0x')) {
        return $sign * (float) $text;
    }
    [$mantissa, $exponent] = explode('p', substr($text, 2));
    [$whole, $fraction] = array_pad(explode('.', $mantissa), 2, '');
    $value = (float) hexdec($whole === '' ? '0' : $whole);
    if ($fraction !== '') {
        $value += hexdec($fraction) / (16 ** strlen($fraction));
    }
    return $sign * $value * (2.0 ** (int) $exponent);
}

/** Tell whether two doubles have the same bits (any NaN equals any NaN). */
function same_bits(float $a, float $b): bool
{
    return (is_nan($a) && is_nan($b)) || pack('d', $a) === pack('d', $b);
}

/** Return a number as text, also when it is NaN. */
function show(?float $value): string
{
    return $value === null ? 'none' : (is_nan($value) ? 'nan' : sprintf('%.17g', $value));
}

/** Return the numbers of a result: a number, a result object or a list. */
function numbers(mixed $result): array
{
    if (is_object($result)) {
        return array_map(static fn($x) => (float) $x, array_values(get_object_vars($result)));
    }
    if (is_array($result)) {
        return array_map(static fn($x) => (float) $x, array_values($result));
    }
    return [(float) $result];
}

$file = $argv[1] ?? '';
check(is_file($file), "replay data not found: $file");
$count = 0;
foreach (is_file($file) ? file($file, FILE_IGNORE_NEW_LINES | FILE_SKIP_EMPTY_LINES) : [] as $row) {
    [$name, $inputs, $status, $expected] = explode("\t", $row) + [3 => ''];
    $method = lcfirst(str_replace('_', '', ucwords($name, '_')));
    if (!method_exists(Sky::class, $method)) {
        check(false, "no wrapper method $method for the row $name");
        continue;
    }
    $types = (new ReflectionMethod(Sky::class, $method))->getParameters();
    $args = [];
    foreach (explode(',', $inputs) as $i => $text) {
        $isInt = (string) $types[$i]->getType() === 'int';
        $args[] = $isInt ? (int) $text : (float) $text;
    }
    try {
        $actual = Sky::$method(...$args);
        check((int) $status === 0, "expected a C failure in $row");
        $want = array_map('parse_hex_float', explode(',', $expected));
        $got = numbers($actual);
        check(count($got) === count($want), "field count in $row");
        foreach ($want as $i => $value) {
            check(isset($got[$i]) && same_bits($got[$i], $value), "$row -> field $i " . show($got[$i] ?? null));
        }
    } catch (SkyException $error) {
        check((int) $status !== 0 && $error->errorCode === (int) $status, "unexpected failure in $row: " . $error->getMessage());
    }
    $count++;
}
check($count > 0, 'the replay file has no row');
echo "replay (double): $count rows compared bit for bit\n";
echo "replay (float): no float rows in the data of the Java tests; the float forms are compared with the double forms in errors.php\n";
finish('replay');
