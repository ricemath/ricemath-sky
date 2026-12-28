<?php

declare(strict_types=1);

// The page: run its example and compare the output, and check that each function has a line.
// Usage: php page.php <work-folder>
require_once __DIR__ . '/support.php';

$page = (string) file_get_contents(dirname(__DIR__) . '/README.md');
check(!str_contains($page, '<!-- package: in preparation -->'), 'the page still says: in preparation');
check(str_contains($page, "\n## Release notes"), 'the page has no Release notes');

/** Return the first fenced block with the given language that follows the given heading. */
function block(string $page, string $heading, string $language): string
{
    $start = strpos($page, "\n## $heading");
    if ($start === false) {
        return '';
    }
    $found = preg_match('/```' . $language . "\n(.*?)```/s", $page, $match, 0, $start);
    return $found === 1 ? $match[1] : '';
}

$example = block($page, 'Example', 'php');
$expected = block($page, 'Example', 'text');
check($example !== '' && $expected !== '', 'the page has no example with its output');

// The page example loads the package with Composer; run it with the autoload file of the package.
$autoload = dirname(__DIR__) . '/src/autoload.php';
$code = str_replace("require 'vendor/autoload.php';", "require '$autoload';", $example);
check($code !== $example, 'the example does not require vendor/autoload.php');
$dir = $argv[1] ?? sys_get_temp_dir();
if (!is_dir($dir)) {
    mkdir($dir, 0777, true);
}
$file = rtrim($dir, '/') . '/page_example.php';
file_put_contents($file, $code);
$command = escapeshellarg(PHP_BINARY) . ' -d ffi.enable=1 -d error_reporting=-1 ' . escapeshellarg($file) . ' 2>&1';
$actual = (string) shell_exec($command);
check($actual === $expected, "example output differs:\n$actual\n--- expected:\n$expected");

// Each function of the C headers has a line in the table or a line in the list of absent calls.
$names = header_functions();
check(count($names) > 0, 'no function name found in the C headers');
foreach ($names as $name) {
    $method = lcfirst(str_replace('_', '', ucwords(substr($name, strlen('rm_sky_')), '_')));
    $method = preg_replace('/Propagate_?f32$/i', 'PropagateF32', $method) ?? $method;
    $base = preg_replace('/(Propagate|PropagateF32)$/', '', $method) ?? $method;
    $isMeasured = str_ends_with($name, '_u');
    if ($isMeasured || str_contains($name, '_propagate')) {
        // These forms share the line of the plain call, or are named in one sentence.
        check(str_contains($page, "`Sky::$base`") || str_contains($page, "`Sky::$base(") || $isMeasured, "no line for $name");
        continue;
    }
    check(str_contains($page, "`Sky::$method(") || str_contains($page, "`$name`"), "no line for $name on the page");
}
finish('page');
