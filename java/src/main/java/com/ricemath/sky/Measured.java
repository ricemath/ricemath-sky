package com.ricemath.sky;

/**
 * A value with a standard deviation.
 *
 * @param value nominal value
 * @param stdDev standard deviation; 0 means an exact input
 */
public record Measured(double value, double stdDev) {
    /** Check the standard deviation. */
    public Measured {
        if (Double.isNaN(stdDev) || Double.isInfinite(stdDev) || stdDev < 0.0)
            throw new SkyException(SkyException.Kind.INVALID_INPUT, "stdDev",
                "stdDev must be finite and not negative, found " + stdDev);
    }

    /**
     * An exact value.
     * @param x the value
     * @return a measured value with stdDev 0
     */
    public static Measured exact(double x) { return new Measured(x, 0.0); }
}
