<?php

declare(strict_types=1);

namespace RiceMath\CubicEos;

/** The kind of an error. The numbers 1 to 9 are the kinds of the C library. */
enum ErrorKind: int
{
    case InvalidInput = 1;
    case NoValue = 2;
    case NoConvergence = 3;
    case NullPointer = 4;
    case Panic = 5;
    case UnknownError = 6;
    case BadStdDev = 7;
    case BadCorrelation = 8;
    case Unavailable = 9;
    /** The C library file was not found or could not be opened. */
    case LibraryNotFound = 100;
    /** The PHP call has an argument that cannot be sent to the library. */
    case BadArgument = 101;
}
