package com.ricemath.padic;

import java.lang.reflect.InvocationTargetException;
import java.lang.reflect.Method;
import java.math.BigInteger;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayDeque;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.HashSet;
import java.util.List;
import java.util.Set;

/** Replays native results derived from every repository fixture set, with exact bits. */
public final class ReplayTest {
    private ReplayTest() { }
    private record Function(String name, String input, String output, int[] order, int capacity) { }
    private static final Function[] FUNCTIONS = {
        new Function("add", "vv", "v", new int[] {}, 0),
        new Function("sub", "vv", "v", new int[] {}, 0),
        new Function("mul", "vv", "v", new int[] {}, 0),
        new Function("div", "vv", "v", new int[] {}, 0),
        new Function("neg", "v", "v", new int[] {}, 0),
        new Function("inverse", "v", "v", new int[] {}, 0),
        new Function("log", "v", "v", new int[] {}, 0),
        new Function("exp", "v", "v", new int[] {}, 0),
        new Function("moritaGamma", "v", "v", new int[] {}, 0),
        new Function("sqrt", "v", "v", new int[] {}, 0),
        new Function("pow", "vi", "v", new int[] {}, 0),
        new Function("isSquare", "v", "s", new int[] {}, 0),
        new Function("teichmuller", "uus", "v", new int[] {}, 0),
        new Function("fromInteger", "ujs", "v", new int[] {}, 0),
        new Function("fromRational", "ujjs", "v", new int[] {}, 0),
        new Function("valuation", "uj", "s", new int[] {}, 0),
        new Function("rationalValuation", "ujj", "s", new int[] {}, 0),
        new Function("factorialValuation", "uu", "u", new int[] {}, 0),
        new Function("binomialValuation", "uuu", "u", new int[] {}, 0),
        new Function("padicAbs", "ujj", "jj", new int[] {}, 0),
        new Function("digits", "v", "U", new int[] {}, 62),
        new Function("fromDigits", "usU", "v", new int[] {}, 0),
        new Function("toRational", "v", "jj", new int[] {}, 0),
        new Function("rootsModP", "uI", "U", new int[] {}, 32),
        new Function("henselLift", "uusI", "v", new int[] {0, 3, 1, 2}, 0),
        new Function("simpleRoots", "usI", "V", new int[] {0, 2, 1}, 32),
        new Function("mahlerCoefficients", "V", "V", new int[] {}, -1),
        new Function("mahlerValues", "V", "V", new int[] {}, -1),
        new Function("henselLiftGeneral", "uussI", "v", new int[] {0, 4, 1, 2, 3}, 0),
        new Function("newtonPolygon", "uI", "T", new int[] {}, 33),
        new Function("rootValuations", "uI", "R", new int[] {}, 33),
        new Function("rootsInZp", "usI", "V", new int[] {0, 2, 1}, 32),
        new Function("factorialUnit", "uus", "v", new int[] {}, 0),
        new Function("factorialPadic", "uus", "v", new int[] {}, 0),
        new Function("binomialPadic", "uuus", "v", new int[] {}, 0),
        new Function("principalUnit", "v", "v", new int[] {}, 0),
        new Function("unitPower", "vv", "v", new int[] {}, 0),
        new Function("principalRoot", "vu", "v", new int[] {}, 0),
        new Function("nthRootCount", "uu", "u", new int[] {}, 0),
        new Function("isNthPower", "vu", "s", new int[] {}, 0),
        new Function("nthRoot", "vu", "v", new int[] {}, 0),
        new Function("hilbertSymbol", "vv", "s", new int[] {}, 0),
        new Function("squareClass", "v", "j", new int[] {}, 0),
        new Function("formDiscriminant", "V", "j", new int[] {}, 0),
        new Function("hasseInvariant", "V", "s", new int[] {}, 0),
        new Function("isIsotropic", "V", "s", new int[] {}, 0)
    };

    private static long[] slots(String text) {
        if (text.equals("-")) { return new long[0]; }
        return Arrays.stream(text.split(",")).mapToLong(s -> Long.parseUnsignedLong(s, 16)).toArray();
    }

    private static Object take(ArrayDeque<Long> remaining, char type) {
        if (Character.isUpperCase(type)) {
            int count = remaining.size() / (type == 'V' ? 4 : 1);
            if (type == 'V') {
                Padic.Value[] values = new Padic.Value[count];
                for (int i = 0; i < count; i++) { values[i] = (Padic.Value) take(remaining, 'v'); }
                return values;
            }
            long[] values = new long[count];
            for (int i = 0; i < count; i++) { values[i] = remaining.remove(); }
            return values;
        }
        long raw = remaining.remove();
        return switch (type) {
            case 'v' -> new Padic.Value(raw, remaining.remove(),
                (int) Double.longBitsToDouble(remaining.remove()),
                (int) Double.longBitsToDouble(remaining.remove()));
            case 'j' -> new Padic.Int128(raw, remaining.remove()).signed();
            case 's' -> Integer.valueOf((int) Double.longBitsToDouble(raw));
            default -> Long.valueOf(raw);
        };
    }

    private static void encode(List<Long> out, Object value, String layout) {
        if (layout.length() > 1) {
            Padic.Rational r = (Padic.Rational) value;
            encode(out, r.numerator(), "j"); encode(out, r.denominator(), "j");
            return;
        }
        char type = layout.charAt(0);
        if (Character.isUpperCase(type)) {
            if (value instanceof long[] values) {
                for (long v : values) { encode(out, v, layout.toLowerCase(java.util.Locale.ROOT)); }
            } else {
                for (Object v : (Object[]) value) { encode(out, v, layout.toLowerCase(java.util.Locale.ROOT)); }
            }
        } else if (value instanceof Padic.Value v) {
            out.add(v.p()); out.add(v.unit()); small(out, v.val()); small(out, Integer.toUnsignedLong(v.prec()));
        } else if (value instanceof Padic.Vertex v) {
            small(out, Integer.toUnsignedLong(v.degree())); small(out, Integer.toUnsignedLong(v.valuation()));
        } else if (value instanceof Padic.RootValuation v) {
            out.add(v.numerator()); out.add(v.denominator()); small(out, Integer.toUnsignedLong(v.multiplicity()));
        } else if (type == 'j') {
            BigInteger n = value instanceof Padic.Int128 v ? v.signed() : (BigInteger) value;
            out.add(n.longValue()); out.add(n.shiftRight(64).longValue());
        } else if (type == 's') {
            small(out, value instanceof Boolean b ? (b ? 1 : 0) : ((Number) value).longValue());
        } else { out.add(((Number) value).longValue()); }
    }

    private static void small(List<Long> out, long n) { out.add(Double.doubleToRawLongBits(n)); }

    private static void replay(String[] row, Set<Integer> covered) throws Exception {
        int number = Integer.parseInt(row[2]);
        covered.add(number);
        Function f = FUNCTIONS[number < 15 ? number : number - 2];
        ArrayDeque<Long> input = new ArrayDeque<>();
        for (long slot : slots(row[4])) { input.add(slot); }
        List<Object> decoded = new ArrayList<>();
        for (char type : f.input().toCharArray()) { decoded.add(take(input, type)); }
        if (!input.isEmpty()) { throw new AssertionError("Unconsumed native slots"); }
        List<Object> args = new ArrayList<>();
        if (f.order().length == 0) { args.addAll(decoded); }
        else { for (int i : f.order()) { args.add(decoded.get(i)); } }
        if (f.capacity() != 0) {
            args.add(f.capacity() == -1 ? ((Object[]) args.get(0)).length : f.capacity());
        }
        Method method = Arrays.stream(Padic.class.getMethods())
            .filter(m -> m.getName().equals(f.name()) && m.getParameterCount() == args.size())
            .findFirst().orElseThrow();
        int status = Integer.parseInt(row[6]);
        try {
            Object value = method.invoke(null, args.toArray());
            if (status != 0) { throw new AssertionError("Expected native failure " + status); }
            List<Long> bits = new ArrayList<>();
            encode(bits, value, f.output());
            long[] actual = bits.stream().mapToLong(Long::longValue).toArray();
            if (!Arrays.equals(actual, slots(row[5]))) {
                throw new AssertionError("Different result bits: " + Arrays.toString(actual) + " != " + row[5]);
            }
        } catch (InvocationTargetException invocation) {
            if (!(invocation.getCause() instanceof PadicException error)) { throw invocation; }
            String field = error.detail().field().isEmpty() ? "-" : error.detail().field();
            if (status == 0 || error.detail().code() != status || !field.equals(row[7])) {
                throw new AssertionError("Different error: " + error, error);
            }
        }
    }

    /** Runs all fixture results.
     * @param args path to the native result stream */
    public static void main(String[] args) throws Exception {
        int count = 0;
        int end = -1;
        Set<Integer> covered = new HashSet<>();
        List<String> lines = Files.readAllLines(Path.of(args[0]));
        for (String line : lines) {
            if (line.startsWith("R\t")) {
                try { replay(line.split("\t", -1), covered); }
                catch (Exception | AssertionError error) { throw new AssertionError(line, error); }
                count++;
            } else if (line.startsWith("END ")) { end = Integer.parseInt(line.substring(4)); }
        }
        if (count == 0 || count != end || !lines.getLast().equals("END " + count)) {
            throw new AssertionError("Native replay count mismatch");
        }
        Set<Integer> expected = new HashSet<>();
        for (int i = 0; i < 48; i++) { if (i != 15 && i != 16) { expected.add(i); } }
        if (!covered.equals(expected)) { throw new AssertionError("Missing function replay: " + covered); }
        System.out.println("Java exact replay: " + count + " rows, " + covered.size() + " functions");
    }
}
