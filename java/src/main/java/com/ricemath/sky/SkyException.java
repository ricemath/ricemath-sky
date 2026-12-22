package com.ricemath.sky;

import java.lang.foreign.MemorySegment;

/** A C library failure, with a copy of its caller-owned error detail. */
public final class SkyException extends RuntimeException {
    private static final long serialVersionUID = 1L;

    /** The error categories of the C library. */
    public enum Kind {
        /** No error. */ OK,
        /** An input is outside its domain. */ INVALID_INPUT,
        /** No answer exists. */ NO_VALUE,
        /** A search did not converge. */ NO_CONVERGENCE,
        /** A required C pointer was null. */ NULL_POINTER,
        /** The native library caught a panic. */ PANIC,
        /** An unrecognized error. */ UNKNOWN_ERROR;

        static Kind of(int code) {
            int kind = code & 255;
            return kind < values().length ? values()[kind] : UNKNOWN_ERROR;
        }
    }

    /** Diagnostic C code. */
    private final int code;
    /** Presence flags. */
    private final int set;
    /** Expected count. */
    private final long expected;
    /** Actual count. */
    private final long found;
    /** Index. */
    private final long index;
    /** Expected numerical value. */
    private final double expectedValue;
    /** Actual numerical value. */
    private final double foundValue;
    /** Core field name. */
    private final String field;
    /** Core failure reason. */
    private final String reason;

    SkyException(int code, MemorySegment detail) {
        super(Kind.of(code) + ": " + Native.text(detail, 48, 32) + ": " + Native.text(detail, 80, 128));
        this.code = code;
        set = detail.get(Native.I, 4);
        expected = detail.get(Native.L, 8);
        found = detail.get(Native.L, 16);
        index = detail.get(Native.L, 24);
        expectedValue = detail.get(Native.D, 32);
        foundValue = detail.get(Native.D, 40);
        field = Native.text(detail, 48, 32);
        reason = Native.text(detail, 80, 128);
    }

    /** Return the decoded category.
     * @return error kind */
    public Kind kind() { return Kind.of(code); }
    /** Return the diagnostic C code.
     * @return encoded kind and argument position */
    public int code() { return code; }
    /** Return the presence bitmask (1, 2, 4, 8, 16).
     * @return detail flags */
    public int set() { return set; }
    /** Return the expected count as unsigned long bits, valid with flag 1.
     * @return expected count */
    public long expected() { return expected; }
    /** Return the found count as unsigned long bits, valid with flag 2.
     * @return found count */
    public long found() { return found; }
    /** Return the index as unsigned long bits, valid with flag 4.
     * @return index */
    public long index() { return index; }
    /** Return the expected value, valid with flag 8.
     * @return expected value */
    public double expectedValue() { return expectedValue; }
    /** Return the found value, valid with flag 16.
     * @return found value */
    public double foundValue() { return foundValue; }
    /** Return the core input name.
     * @return field name */
    public String field() { return field; }
    /** Return the core explanation.
     * @return error reason */
    public String reason() { return reason; }
}
