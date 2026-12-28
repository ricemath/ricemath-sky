<?php

declare(strict_types=1);

namespace RiceMath\Sky;

/** The kind of a failed call. The value is the kind number of the C library. */
enum SkyErrorKind: int
{
    case Load = 0;
    case InvalidInput = 1;
    case NoValue = 2;
    case NoConvergence = 3;
    case NullPointer = 4;
    case Panic = 5;
    case UnknownError = 6;
    case BadCorrelation = 7;
    case Unavailable = 8;
}
