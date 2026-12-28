<?php
// DO NOT EDIT: made by tools/gen_php.py from the C headers.
declare(strict_types=1);

namespace RiceMath\Sky;

/** Integer constants of the C headers, without the prefix RM_SKY_. */
final class Constants
{
    public const OK = 0;
    public const INVALID_INPUT = 1;
    public const NO_VALUE = 2;
    public const NO_CONVERGENCE = 3;
    public const NULL_POINTER = 4;
    public const PANIC = 5;
    public const UNKNOWN_ERROR = 6;
    public const DETAIL_EXPECTED = 1;
    public const DETAIL_FOUND = 2;
    public const DETAIL_INDEX = 4;
    public const DETAIL_EXPECTED_VALUE = 8;
    public const DETAIL_FOUND_VALUE = 16;
    public const QUARTER_NEW = 0;
    public const QUARTER_FIRST_QUARTER = 1;
    public const QUARTER_FULL = 2;
    public const QUARTER_LAST_QUARTER = 3;
    public const TWILIGHT_CIVIL = 0;
    public const TWILIGHT_NAUTICAL = 1;
    public const TWILIGHT_ASTRONOMICAL = 2;
    public const DAY_KIND_NORMAL = 0;
    public const DAY_KIND_POLAR_DAY = 1;
    public const DAY_KIND_POLAR_NIGHT = 2;
    public const LUNAR_ECLIPSE_PENUMBRAL = 0;
    public const LUNAR_ECLIPSE_PARTIAL = 1;
    public const LUNAR_ECLIPSE_TOTAL = 2;
    public const SOLAR_ECLIPSE_PARTIAL = 0;
    public const SOLAR_ECLIPSE_ANNULAR = 1;
    public const SOLAR_ECLIPSE_TOTAL = 2;
    public const BAD_CORRELATION = 7;
    public const UNAVAILABLE = 8;
    public const NOTE_NEAR_LIMIT = 1;
    public const NOTE_UNAVAILABLE = 2;
}
