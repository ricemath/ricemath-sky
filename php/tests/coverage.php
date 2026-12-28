<?php

declare(strict_types=1);

// Each function of the C headers needs a call in the wrapper or a line in not-in-this-package.tsv.
require_once __DIR__ . '/support.php';

/** Return the names that have neither a call in the wrapper nor a line in the list. */
function missing_names(array $names, string $wrapper, array $listed): array
{
    $missing = [];
    foreach ($names as $name) {
        $called = str_contains($wrapper, "->$name(") || str_contains($wrapper, "'$name'");
        if (!$called && !isset($listed[$name])) {
            $missing[] = $name;
        }
    }
    return $missing;
}

$names = header_functions();
check(count($names) > 0, 'no function name found in the C headers');
$wrapper = (string) file_get_contents(dirname(__DIR__) . '/src/Sky.php');
$listed = [];
foreach (explode("\n", (string) file_get_contents(dirname(__DIR__) . '/not-in-this-package.tsv')) as $line) {
    if (trim($line) === '' || str_starts_with($line, '#')) {
        continue;
    }
    $parts = explode("\t", $line);
    check(count($parts) === 2 && trim($parts[1]) !== '', "bad line in not-in-this-package.tsv: $line");
    $listed[$parts[0]] = $parts[1] ?? '';
}
foreach ($listed as $name => $reason) {
    check(in_array($name, $names, true), "not-in-this-package.tsv names $name, which is not in the headers");
    check(!str_contains($wrapper, "->$name("), "$name has a wrapper and a line in not-in-this-package.tsv");
}
foreach (missing_names($names, $wrapper, $listed) as $name) {
    check(false, "$name has no wrapper call and no line in not-in-this-package.tsv");
}
// The check must fail and name a function that has no call and no line.
$probe = missing_names(['rm_sky_probe_without_wrapper'], $wrapper, $listed);
check($probe === ['rm_sky_probe_without_wrapper'], 'the coverage check does not name a missing function');
echo 'functions in the headers: ' . count($names) . ', in the list of absent calls: ' . count($listed) . "\n";
finish('coverage');
