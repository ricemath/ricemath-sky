package com.ricemath.sky;

import java.lang.reflect.InvocationTargetException;
import java.lang.reflect.RecordComponent;
import java.nio.charset.StandardCharsets;
import java.util.Arrays;

/** Compare the scalar surface with direct calls compiled against the C header. */
public final class NativeComparisonTest {
    private NativeComparisonTest() {}

    private static String camel(String name) {
        String[] words = name.split("_");
        var result = new StringBuilder(words[0]);
        for (int i = 1; i < words.length; i++)
            result.append(Character.toUpperCase(words[i].charAt(0))).append(words[i].substring(1));
        return result.toString();
    }

    /** Compare all scalar calls and their complete result records.
     * @param args unused
     * @throws Exception if the reference program or a reflected method fails
     */
    public static void main(String[] args) throws Exception {
        var process = new ProcessBuilder("target/java/reference").start();
        String output = new String(process.getInputStream().readAllBytes(), StandardCharsets.UTF_8);
        if (process.waitFor() != 0) throw new AssertionError("C reference program failed");
        int count = 0;
        for (String row : output.lines().toList()) {
            String[] columns = row.split("\t"), inputs = columns[1].split(",");
            var method = Arrays.stream(Sky.class.getMethods())
                .filter(m -> m.getName().equals(camel(columns[0])) && m.getReturnType() != MeasuredResult.class).findFirst().orElseThrow();
            var types = method.getParameterTypes();
            var values = new Object[types.length];
            for (int i = 0; i < values.length; i++) {
                if (types[i] == int.class) values[i] = Integer.valueOf(inputs[i]);
                else values[i] = Double.valueOf(inputs[i]);
            }
            int status = Integer.parseInt(columns[2]);
            try {
                Object actual = method.invoke(null, values);
                if (status != 0) throw new AssertionError("expected C failure " + row);
                String[] expected = columns[3].split(",");
                if (actual instanceof Number number) {
                    equal(number.doubleValue(), expected[0], row);
                } else {
                    RecordComponent[] fields = actual.getClass().getRecordComponents();
                    if (fields.length != expected.length) throw new AssertionError(row);
                    for (int i = 0; i < fields.length; i++)
                        equal(((Number) fields[i].getAccessor().invoke(actual)).doubleValue(), expected[i], row);
                }
            } catch (InvocationTargetException e) {
                if (!(e.getCause() instanceof SkyException error) || status == 0 || error.code() != status)
                    throw new AssertionError(row, e.getCause());
            }
            count++;
        }
        if (count != 52) throw new AssertionError("expected 52 scalar C functions, got " + count);
        System.out.println("native comparison: " + count + " functions passed");
    }

    private static void equal(double actual, String expected, String row) {
        double want = expected.equals("nan") || expected.equals("-nan") ? Double.NaN : Double.parseDouble(expected);
        if (Double.doubleToLongBits(actual) != Double.doubleToLongBits(want))
            throw new AssertionError(row + " -> " + actual);
    }
}
