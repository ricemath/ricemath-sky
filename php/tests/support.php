<?php

declare(strict_types=1);

// Shared helpers of the plain test programs. Each test exits with code 1 on a failure.
error_reporting(E_ALL);
set_error_handler(static function (int $level, string $message, string $file, int $line): bool {
    fwrite(STDERR, "PHP message ($level): $message in $file:$line\n");
    exit(1);
});

require_once dirname(__DIR__) . '/src/autoload.php';

$GLOBALS['failures'] = 0;

/** Record a failure when the condition is false. */
function check(bool $condition, string $message): void
{
    if (!$condition) {
        $GLOBALS['failures']++;
        fwrite(STDERR, "FAIL: $message\n");
    }
}

/** End the test: print the result and exit with 1 on a failure. */
function finish(string $name): void
{
    if ($GLOBALS['failures'] > 0) {
        fwrite(STDERR, $name . ': ' . $GLOBALS['failures'] . " failure(s)\n");
        exit(1);
    }
    echo $name . ": ok\n";
}

/** Return the names of the functions in the C headers, read now. */
function header_functions(): array
{
    $names = [];
    foreach (['ricemath_sky.h', 'ricemath_sky_uncertain.h'] as $file) {
        $text = (string) file_get_contents(dirname(__DIR__, 2) . '/capi/include/' . $file);
        $text = (string) preg_replace('~/\*.*?\*/~s', '', $text);
        preg_match_all('/^[A-Za-z_][\w ]*?[ *](rm_sky_\w+)\(/m', $text, $found);
        array_push($names, ...$found[1]);
    }
    return array_values(array_unique($names));
}
