<?php

declare(strict_types=1);

namespace RiceMath\Sky;

/** The one exception of the package. It holds the fields of the C error detail. */
final class SkyException extends \RuntimeException
{
    public const SET_EXPECTED = 1;
    public const SET_FOUND = 2;
    public const SET_INDEX = 4;
    public const SET_EXPECTED_VALUE = 8;
    public const SET_FOUND_VALUE = 16;

    public function __construct(
        public readonly SkyErrorKind $kind,
        public readonly int $errorCode,
        public readonly string $field,
        public readonly string $reason,
        public readonly int $set = 0,
        public readonly int $expected = 0,
        public readonly int $found = 0,
        public readonly int $index = 0,
        public readonly float $expectedValue = NAN,
        public readonly float $foundValue = NAN,
    ) {
        $text = strtolower(preg_replace('/(?<!^)[A-Z]/', '_$0', $kind->name) ?? $kind->name);
        parent::__construct($text . ($field === '' ? '' : ': ' . $field) . ': ' . $reason);
    }

    /** Make the exception for a failure of the library loader. */
    public static function load(string $reason): self
    {
        return new self(SkyErrorKind::Load, 0, '', $reason);
    }

    /** Copy the C error detail into a new exception. */
    public static function fromDetail(int $code, \FFI\CData $detail): self
    {
        $kind = SkyErrorKind::tryFrom($code & 0xFF) ?? SkyErrorKind::UnknownError;
        return new self(
            $kind,
            $code,
            Library::text($detail->field),
            Library::text($detail->reason),
            (int) $detail->set,
            (int) $detail->expected,
            (int) $detail->found,
            (int) $detail->index,
            (float) $detail->expected_value,
            (float) $detail->found_value,
        );
    }
}
