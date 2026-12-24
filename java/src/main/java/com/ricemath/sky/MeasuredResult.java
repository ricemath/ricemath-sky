package com.ricemath.sky;

import java.util.Arrays;
import java.util.List;
import java.util.Map;

/**
 * The result of a call with uncertain inputs.
 *
 * @param outputs output names, in C order
 * @param values nominal value of each output (NaN when unavailable)
 * @param stdDevs standard deviation of each output (NaN when unavailable)
 * @param gradient gradient[k][i] is the derivative of output k by input i
 * @param warnings near_limit warnings, each naming the input
 * @param unavailable reason for each unavailable output, by output name
 */
public record MeasuredResult(List<String> outputs, double[] values, double[] stdDevs,
        double[][] gradient, List<String> warnings, Map<String, String> unavailable) {
    /** Copy the arrays and lists. */
    public MeasuredResult {
        outputs = List.copyOf(outputs);
        values = values.clone();
        stdDevs = stdDevs.clone();
        gradient = Arrays.stream(gradient).map(double[]::clone).toArray(double[][]::new);
        warnings = List.copyOf(warnings);
        unavailable = Map.copyOf(unavailable);
    }

    /**
     * Test one output.
     * @param output output name
     * @return true when the output has a value
     */
    public boolean isAvailable(String output) {
        index(output);
        return !unavailable.containsKey(output);
    }

    /**
     * Read the value of an output.
     * @param output output name
     * @return the value
     * @throws SkyException with kind UNAVAILABLE and the reason, when the output is unavailable
     */
    public double value(String output) { return values[checked(output)]; }

    /**
     * Read the standard deviation of an output.
     * @param output output name
     * @return the standard deviation
     * @throws SkyException with kind UNAVAILABLE and the reason, when the output is unavailable
     */
    public double stdDev(String output) { return stdDevs[checked(output)]; }

    /**
     * Read the gradient of an output.
     * @param output output name
     * @return a copy of the derivatives by input
     * @throws SkyException with kind UNAVAILABLE and the reason, when the output is unavailable
     */
    public double[] gradient(String output) { return gradient[checked(output)].clone(); }

    private int index(String output) {
        int k = outputs.indexOf(output);
        if (k < 0) throw new SkyException(SkyException.Kind.INVALID_INPUT, "output", "no output named " + output);
        return k;
    }

    private int checked(String output) {
        int k = index(output);
        String reason = unavailable.get(output);
        if (reason != null) throw new SkyException(SkyException.Kind.UNAVAILABLE, output, reason);
        return k;
    }

    @Override public String toString() {
        var text = new StringBuilder("MeasuredResult[");
        for (int k = 0; k < outputs.size(); k++) {
            if (k > 0) text.append(", ");
            text.append(outputs.get(k)).append('=');
            String reason = unavailable.get(outputs.get(k));
            if (reason != null) text.append("unavailable (").append(reason).append(')');
            else text.append(values[k]).append(" +/- ").append(stdDevs[k]);
        }
        return text.append("], warnings=").append(warnings).toString();
    }
}
