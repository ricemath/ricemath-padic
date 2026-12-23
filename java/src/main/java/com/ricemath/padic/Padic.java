package com.ricemath.padic;

import java.lang.foreign.Arena;
import java.lang.foreign.FunctionDescriptor;
import java.lang.foreign.Linker;
import java.lang.foreign.MemoryLayout;
import java.lang.foreign.MemorySegment;
import java.lang.foreign.SymbolLookup;
import java.lang.foreign.ValueLayout;
import java.lang.invoke.MethodHandle;
import java.math.BigInteger;
import java.nio.file.Files;
import java.nio.file.Path;
import java.io.IOException;
import java.io.InputStream;
import java.util.concurrent.ConcurrentHashMap;

/** Exact p-adic operations. Unsigned 64-bit values use the raw bits of a long.
 * All native memory belongs to the confined Arena of one call.
 */
public final class Padic {
    private Padic() { }

    /** A copied C p-adic value. Construction alone does not validate it.
     * @param p prime, unsigned bits
     * @param unit unit, unsigned bits
     * @param val valuation, or absolute precision for zero
     * @param prec relative precision, unsigned bits
     */
    public record Value(long p, long unit, int val, int prec) { }
    /** A copied C two's-complement 128-bit integer.
     * @param lo low 64 bits
     * @param hi high 64 bits
     */
    public record Int128(long lo, long hi) {
        /** Signed mathematical value.
     * @return signed integer */
        public BigInteger signed() {
            return BigInteger.valueOf(hi).shiftLeft(64).add(Padic.unsigned(lo));
        }
        /** Unsigned mathematical value.
     * @return unsigned integer */
        public BigInteger unsigned() {
            return Padic.unsigned(hi).shiftLeft(64).add(Padic.unsigned(lo));
        }
    }
    /** A fraction copied from two C int128 results.
     * @param numerator exact numerator
     * @param denominator exact denominator
     */
    public record Rational(BigInteger numerator, BigInteger denominator) { }
    /** A Newton polygon vertex.
     * @param degree coefficient degree
     * @param valuation coefficient valuation
     */
    public record Vertex(int degree, int valuation) { }
    /** A root valuation and its multiplicity.
     * @param numerator signed numerator
     * @param denominator unsigned denominator bits
     * @param multiplicity unsigned multiplicity bits
     */
    public record RootValuation(long numerator, long denominator, int multiplicity) { }

    private static final ConcurrentHashMap<String, MethodHandle> HANDLES = new ConcurrentHashMap<>();
    private static final SymbolLookup LIBRARY = load();
    private static final Linker LINKER = Linker.nativeLinker();

    // Required FFM boundary; descriptors and static string lifetimes follow the C header.
    @SuppressWarnings("restricted")
    private static SymbolLookup load() {
        String filename = System.mapLibraryName("ricemath_padic_capi");
        String platform = platform();
        String configured = System.getProperty("ricemath.padic.lib");
        if (configured == null || configured.isBlank()) { configured = System.getenv("RICEMATH_PADIC_LIB"); }
        if (configured != null && !configured.isBlank()) {
            try { return SymbolLookup.libraryLookup(Path.of(configured).toAbsolutePath(), Arena.global()); }
            catch (IllegalArgumentException error) { throw loadFailure(filename, error); }
        }
        try (InputStream in = Padic.class.getResourceAsStream("/native/" + platform + "/" + filename)) {
            if (in != null) {
                Path directory = Files.createTempDirectory("ricemath-padic-");
                Path extracted = directory.resolve(filename);
                Arena lifetime = Arena.ofShared();
                try {
                    Files.copy(in, extracted);
                    SymbolLookup lookup = SymbolLookup.libraryLookup(extracted, lifetime);
                    Runtime.getRuntime().addShutdownHook(new Thread(() -> {
                        lifetime.close();
                        removeLibrary(extracted, directory);
                    }, "ricemath-padic-cleanup"));
                    return lookup;
                } catch (IOException | RuntimeException error) {
                    lifetime.close();
                    removeLibrary(extracted, directory);
                    throw error;
                }
            }
        } catch (IOException | IllegalArgumentException error) {
            throw loadFailure(filename, error);
        }
        String paths = System.getProperty("java.library.path", "");
        for (String directory : paths.split(java.io.File.pathSeparator)) {
            Path path = Path.of(directory.isEmpty() ? "." : directory, filename);
            if (Files.isRegularFile(path)) {
                try { return SymbolLookup.libraryLookup(path.toAbsolutePath(), Arena.global()); }
                catch (IllegalArgumentException ignored) { /* Try the next system path. */ }
            }
        }
        try { return SymbolLookup.libraryLookup(filename, Arena.global()); }
        catch (IllegalArgumentException error) { throw loadFailure(filename, error); }
    }

    private static String platform() {
        String os = System.getProperty("os.name", "unknown").toLowerCase(java.util.Locale.ROOT);
        os = os.startsWith("windows") ? "windows" : os.startsWith("mac") ? "macos"
            : os.equals("linux") ? "linux" : os;
        String arch = System.getProperty("os.arch", "unknown").toLowerCase(java.util.Locale.ROOT);
        arch = switch (arch) {
            case "amd64", "x86_64" -> "x86_64";
            case "arm64", "aarch64" -> "aarch64";
            default -> arch;
        };
        return os + "-" + arch;
    }

    private static void removeLibrary(Path library, Path directory) {
        try {
            Files.deleteIfExists(library);
            Files.deleteIfExists(directory);
        } catch (IOException error) {
            // Some systems defer unloading; register the directory before the file (reverse order).
            directory.toFile().deleteOnExit();
            library.toFile().deleteOnExit();
        }
    }

    private static UnsatisfiedLinkError loadFailure(String filename, Exception cause) {
        var error = new UnsatisfiedLinkError("Cannot load " + filename + " for platform " + platform()
            + " (jar resource native/" + platform() + "/" + filename + ")"
            + "; set -Dricemath.padic.lib=/path/to/" + filename + " or RICEMATH_PADIC_LIB");
        error.initCause(cause);
        return error;
    }

    // Required FFM boundary; descriptors and static string lifetimes follow the C header.
    @SuppressWarnings("restricted")
    private static MethodHandle handle(String name, MemoryLayout result, Object[] args) {
        return HANDLES.computeIfAbsent(name, key -> {
            MemoryLayout[] layouts = new MemoryLayout[args.length];
            for (int i = 0; i < args.length; i++) {
                layouts[i] = args[i] instanceof MemorySegment ? ValueLayout.ADDRESS
                    : args[i] instanceof Integer ? ValueLayout.JAVA_INT : ValueLayout.JAVA_LONG;
            }
            return LINKER.downcallHandle(LIBRARY.find("rm_padic_" + key).orElseThrow(),
                FunctionDescriptor.of(result, layouts));
        });
    }

    private static Object invoke(String name, MemoryLayout result, Object... args) {
        try { return handle(name, result, args).invokeWithArguments(args); }
        catch (RuntimeException | Error error) { throw error; }
        catch (Throwable error) { throw new IllegalStateException("Native invocation failed: " + name, error); }
    }

    private static BigInteger unsigned(long bits) {
        return BigInteger.valueOf(bits >>> 1).shiftLeft(1).add(BigInteger.valueOf(bits & 1));
    }

    private static Value value(MemorySegment s, long o) {
        return new Value(s.get(ValueLayout.JAVA_LONG, o), s.get(ValueLayout.JAVA_LONG, o + 8),
            s.get(ValueLayout.JAVA_INT, o + 16), s.get(ValueLayout.JAVA_INT, o + 20));
    }
    private static Int128 integer(MemorySegment s) {
        return new Int128(s.get(ValueLayout.JAVA_LONG, 0), s.get(ValueLayout.JAVA_LONG, 8));
    }
    private static long count(MemorySegment s) {
        return s.get(ValueLayout.JAVA_LONG, 0);
    }

    private static final class Call implements AutoCloseable {
        private final Arena arena = Arena.ofConfined();
        MemorySegment alloc(long bytes) { return arena.allocate(Math.max(1, bytes), 8); }
        MemorySegment input(Value v) {
            MemorySegment s = alloc(24);
            putValue(s, 0, v);
            return s;
        }
        private void putValue(MemorySegment s, long o, Value v) {
            s.set(ValueLayout.JAVA_LONG, o, v.p()); s.set(ValueLayout.JAVA_LONG, o + 8, v.unit());
            s.set(ValueLayout.JAVA_INT, o + 16, v.val()); s.set(ValueLayout.JAVA_INT, o + 20, v.prec());
        }
        MemorySegment input(BigInteger n) {
            if (n.bitLength() > 127) { throw new IllegalArgumentException("integer outside signed 128-bit range"); }
            MemorySegment s = alloc(16);
            s.set(ValueLayout.JAVA_LONG, 0, n.longValue());
            s.set(ValueLayout.JAVA_LONG, 8, n.shiftRight(64).longValue());
            return s;
        }
        MemorySegment input(long[] values) {
            MemorySegment s = alloc(Math.multiplyExact((long) values.length, 8));
            for (int i = 0; i < values.length; i++) { s.setAtIndex(ValueLayout.JAVA_LONG, i, values[i]); }
            return s;
        }
        MemorySegment input(Value[] values) {
            MemorySegment s = alloc(Math.multiplyExact((long) values.length, 24));
            for (int i = 0; i < values.length; i++) { putValue(s, (long) i * 24, values[i]); }
            return s;
        }
        void run(String name, Object... args) {
            MemorySegment detail = alloc(208);
            Object[] all = java.util.Arrays.copyOf(args, args.length + 1);
            all[args.length] = detail;
            int code = (int) invoke(name, ValueLayout.JAVA_INT, all);
            if (code != 0) {
                throw new PadicException(new PadicException.Detail(code,
                    detail.get(ValueLayout.JAVA_INT, 4), detail.get(ValueLayout.JAVA_LONG, 8),
                    detail.get(ValueLayout.JAVA_LONG, 16), detail.get(ValueLayout.JAVA_LONG, 24),
                    detail.get(ValueLayout.JAVA_DOUBLE, 32), detail.get(ValueLayout.JAVA_DOUBLE, 40),
                    detail.asSlice(48, 32).getString(0), detail.asSlice(80, 128).getString(0)));
            }
        }
        @Override public void close() { arena.close(); }
    }
    /** Calls {@code rm_padic_add}.
     * @param a input; see the Java user page for units and limits
     * @param b input; see the Java user page for units and limits
     * @return copied exact result
     * @throws PadicException if the C library rejects the input or has no result
     */
    public static Value add(Value a, Value b) {
        try (Call c = new Call()) {
            MemorySegment nativea = c.input(a);
            MemorySegment nativeb = c.input(b);
            MemorySegment out = c.alloc(24);
            c.run("add", nativea, nativeb, out);
            return value(out, 0);
        }
    }

    /** Calls {@code rm_padic_sub}.
     * @param a input; see the Java user page for units and limits
     * @param b input; see the Java user page for units and limits
     * @return copied exact result
     * @throws PadicException if the C library rejects the input or has no result
     */
    public static Value sub(Value a, Value b) {
        try (Call c = new Call()) {
            MemorySegment nativea = c.input(a);
            MemorySegment nativeb = c.input(b);
            MemorySegment out = c.alloc(24);
            c.run("sub", nativea, nativeb, out);
            return value(out, 0);
        }
    }

    /** Calls {@code rm_padic_mul}.
     * @param a input; see the Java user page for units and limits
     * @param b input; see the Java user page for units and limits
     * @return copied exact result
     * @throws PadicException if the C library rejects the input or has no result
     */
    public static Value mul(Value a, Value b) {
        try (Call c = new Call()) {
            MemorySegment nativea = c.input(a);
            MemorySegment nativeb = c.input(b);
            MemorySegment out = c.alloc(24);
            c.run("mul", nativea, nativeb, out);
            return value(out, 0);
        }
    }

    /** Calls {@code rm_padic_div}.
     * @param a input; see the Java user page for units and limits
     * @param b input; see the Java user page for units and limits
     * @return copied exact result
     * @throws PadicException if the C library rejects the input or has no result
     */
    public static Value div(Value a, Value b) {
        try (Call c = new Call()) {
            MemorySegment nativea = c.input(a);
            MemorySegment nativeb = c.input(b);
            MemorySegment out = c.alloc(24);
            c.run("div", nativea, nativeb, out);
            return value(out, 0);
        }
    }

    /** Calls {@code rm_padic_neg}.
     * @param x input; see the Java user page for units and limits
     * @return copied exact result
     * @throws PadicException if the C library rejects the input or has no result
     */
    public static Value neg(Value x) {
        try (Call c = new Call()) {
            MemorySegment nativex = c.input(x);
            MemorySegment out = c.alloc(24);
            c.run("neg", nativex, out);
            return value(out, 0);
        }
    }

    /** Calls {@code rm_padic_inverse}.
     * @param x input; see the Java user page for units and limits
     * @return copied exact result
     * @throws PadicException if the C library rejects the input or has no result
     */
    public static Value inverse(Value x) {
        try (Call c = new Call()) {
            MemorySegment nativex = c.input(x);
            MemorySegment out = c.alloc(24);
            c.run("inverse", nativex, out);
            return value(out, 0);
        }
    }

    /** Calls {@code rm_padic_log}.
     * @param x input; see the Java user page for units and limits
     * @return copied exact result
     * @throws PadicException if the C library rejects the input or has no result
     */
    public static Value log(Value x) {
        try (Call c = new Call()) {
            MemorySegment nativex = c.input(x);
            MemorySegment out = c.alloc(24);
            c.run("log", nativex, out);
            return value(out, 0);
        }
    }

    /** Calls {@code rm_padic_exp}.
     * @param x input; see the Java user page for units and limits
     * @return copied exact result
     * @throws PadicException if the C library rejects the input or has no result
     */
    public static Value exp(Value x) {
        try (Call c = new Call()) {
            MemorySegment nativex = c.input(x);
            MemorySegment out = c.alloc(24);
            c.run("exp", nativex, out);
            return value(out, 0);
        }
    }

    /** Calls {@code rm_padic_morita_gamma}.
     * @param x input; see the Java user page for units and limits
     * @return copied exact result
     * @throws PadicException if the C library rejects the input or has no result
     */
    public static Value moritaGamma(Value x) {
        try (Call c = new Call()) {
            MemorySegment nativex = c.input(x);
            MemorySegment out = c.alloc(24);
            c.run("morita_gamma", nativex, out);
            return value(out, 0);
        }
    }

    /** Calls {@code rm_padic_sqrt}.
     * @param x input; see the Java user page for units and limits
     * @return copied exact result
     * @throws PadicException if the C library rejects the input or has no result
     */
    public static Value sqrt(Value x) {
        try (Call c = new Call()) {
            MemorySegment nativex = c.input(x);
            MemorySegment out = c.alloc(24);
            c.run("sqrt", nativex, out);
            return value(out, 0);
        }
    }

    /** Calls {@code rm_padic_pow}.
     * @param x input; see the Java user page for units and limits
     * @param e input; see the Java user page for units and limits
     * @return copied exact result
     * @throws PadicException if the C library rejects the input or has no result
     */
    public static Value pow(Value x, long e) {
        try (Call c = new Call()) {
            MemorySegment nativex = c.input(x);
            MemorySegment out = c.alloc(24);
            c.run("pow", nativex, e, out);
            return value(out, 0);
        }
    }

    /** Calls {@code rm_padic_is_square}.
     * @param x input; see the Java user page for units and limits
     * @return copied exact result
     * @throws PadicException if the C library rejects the input or has no result
     */
    public static boolean isSquare(Value x) {
        try (Call c = new Call()) {
            MemorySegment nativex = c.input(x);
            MemorySegment out = c.alloc(4);
            c.run("is_square", nativex, out);
            return out.get(ValueLayout.JAVA_INT, 0) != 0;
        }
    }

    /** Calls {@code rm_padic_teichmuller}.
     * @param p input; see the Java user page for units and limits
     * @param a input; see the Java user page for units and limits
     * @param prec input; see the Java user page for units and limits
     * @return copied exact result
     * @throws PadicException if the C library rejects the input or has no result
     */
    public static Value teichmuller(long p, long a, int prec) {
        try (Call c = new Call()) {
            MemorySegment out = c.alloc(24);
            c.run("teichmuller", p, a, prec, out);
            return value(out, 0);
        }
    }

    /** Calls {@code rm_padic_from_integer}.
     * @param p input; see the Java user page for units and limits
     * @param n input; see the Java user page for units and limits
     * @param prec input; see the Java user page for units and limits
     * @return copied exact result
     * @throws PadicException if the C library rejects the input or has no result
     */
    public static Value fromInteger(long p, BigInteger n, int prec) {
        try (Call c = new Call()) {
            MemorySegment nativen = c.input(n);
            MemorySegment out = c.alloc(24);
            c.run("from_integer", p, nativen, prec, out);
            return value(out, 0);
        }
    }

    /** Calls {@code rm_padic_from_rational}.
     * @param p input; see the Java user page for units and limits
     * @param num input; see the Java user page for units and limits
     * @param den input; see the Java user page for units and limits
     * @param prec input; see the Java user page for units and limits
     * @return copied exact result
     * @throws PadicException if the C library rejects the input or has no result
     */
    public static Value fromRational(long p, BigInteger num, BigInteger den, int prec) {
        try (Call c = new Call()) {
            MemorySegment nativenum = c.input(num);
            MemorySegment nativeden = c.input(den);
            MemorySegment out = c.alloc(24);
            c.run("from_rational", p, nativenum, nativeden, prec, out);
            return value(out, 0);
        }
    }

    /** Calls {@code rm_padic_new}.
     * @param p input; see the Java user page for units and limits
     * @param val input; see the Java user page for units and limits
     * @param unit input; see the Java user page for units and limits
     * @param prec input; see the Java user page for units and limits
     * @return copied exact result
     * @throws PadicException if the C library rejects the input or has no result
     */
    private static Value new_(long p, int val, long unit, int prec) {
        try (Call c = new Call()) {
            MemorySegment out = c.alloc(24);
            c.run("new", p, val, unit, prec, out);
            return value(out, 0);
        }
    }

    /** Calls {@code rm_padic_zero}.
     * @param p input; see the Java user page for units and limits
     * @param absolutePrecision input; see the Java user page for units and limits
     * @return copied exact result
     * @throws PadicException if the C library rejects the input or has no result
     */
    public static Value zero(long p, int absolutePrecision) {
        try (Call c = new Call()) {
            MemorySegment out = c.alloc(24);
            c.run("zero", p, absolutePrecision, out);
            return value(out, 0);
        }
    }

    /** Calls {@code rm_padic_valuation}.
     * @param p input; see the Java user page for units and limits
     * @param n input; see the Java user page for units and limits
     * @return copied exact result
     * @throws PadicException if the C library rejects the input or has no result
     */
    public static int valuation(long p, BigInteger n) {
        try (Call c = new Call()) {
            MemorySegment nativen = c.input(n);
            MemorySegment out = c.alloc(4);
            c.run("valuation", p, nativen, out);
            return out.get(ValueLayout.JAVA_INT, 0);
        }
    }

    /** Calls {@code rm_padic_rational_valuation}.
     * @param p input; see the Java user page for units and limits
     * @param num input; see the Java user page for units and limits
     * @param den input; see the Java user page for units and limits
     * @return copied exact result
     * @throws PadicException if the C library rejects the input or has no result
     */
    public static int rationalValuation(long p, BigInteger num, BigInteger den) {
        try (Call c = new Call()) {
            MemorySegment nativenum = c.input(num);
            MemorySegment nativeden = c.input(den);
            MemorySegment out = c.alloc(4);
            c.run("rational_valuation", p, nativenum, nativeden, out);
            return out.get(ValueLayout.JAVA_INT, 0);
        }
    }

    /** Calls {@code rm_padic_factorial_valuation}.
     * @param p input; see the Java user page for units and limits
     * @param n input; see the Java user page for units and limits
     * @return copied exact result
     * @throws PadicException if the C library rejects the input or has no result
     */
    public static long factorialValuation(long p, long n) {
        try (Call c = new Call()) {
            MemorySegment out = c.alloc(8);
            c.run("factorial_valuation", p, n, out);
            return out.get(ValueLayout.JAVA_LONG, 0);
        }
    }

    /** Calls {@code rm_padic_binomial_valuation}.
     * @param p input; see the Java user page for units and limits
     * @param n input; see the Java user page for units and limits
     * @param k input; see the Java user page for units and limits
     * @return copied exact result
     * @throws PadicException if the C library rejects the input or has no result
     */
    public static long binomialValuation(long p, long n, long k) {
        try (Call c = new Call()) {
            MemorySegment out = c.alloc(8);
            c.run("binomial_valuation", p, n, k, out);
            return out.get(ValueLayout.JAVA_LONG, 0);
        }
    }

    /** Calls {@code rm_padic_padic_abs}.
     * @param p input; see the Java user page for units and limits
     * @param num input; see the Java user page for units and limits
     * @param den input; see the Java user page for units and limits
     * @return copied exact result
     * @throws PadicException if the C library rejects the input or has no result
     */
    public static Rational padicAbs(long p, BigInteger num, BigInteger den) {
        try (Call c = new Call()) {
            MemorySegment nativenum = c.input(num);
            MemorySegment nativeden = c.input(den);
            MemorySegment out_num = c.alloc(16);
            MemorySegment out_den = c.alloc(16);
            c.run("padic_abs", p, nativenum, nativeden, out_num, out_den);
            return new Rational(integer(out_num).unsigned(), integer(out_den).unsigned());
        }
    }

    /** Calls {@code rm_padic_digits}.
     * @param x input; see the Java user page for units and limits
     * @param capacity maximum result count; must be nonnegative
     * @return copied exact result
     * @throws PadicException if the C library rejects the input or has no result
     */
    public static long[] digits(Value x, int capacity) {
        try (Call c = new Call()) {
            if (capacity < 0) { throw new IllegalArgumentException("negative capacity"); }
            MemorySegment nativex = c.input(x);
            MemorySegment out = c.alloc(Math.multiplyExact((long) capacity, 8));
            MemorySegment count = c.alloc(8);
            c.run("digits", nativex, out, (long) capacity, count);
            int length = Math.toIntExact(count(count));
            long[] result = new long[length];
            for (int i = 0; i < length; i++) {
                result[i] = out.getAtIndex(ValueLayout.JAVA_LONG, i);
            }
            return result;
        }
    }

    /** Calls {@code rm_padic_from_digits}.
     * @param p input; see the Java user page for units and limits
     * @param val input; see the Java user page for units and limits
     * @param digits input; see the Java user page for units and limits
     * @return copied exact result
     * @throws PadicException if the C library rejects the input or has no result
     */
    public static Value fromDigits(long p, int val, long[] digits) {
        try (Call c = new Call()) {
            MemorySegment nativedigits = c.input(digits);
            MemorySegment out = c.alloc(24);
            c.run("from_digits", p, val, nativedigits, (long) digits.length, out);
            return value(out, 0);
        }
    }

    /** Calls {@code rm_padic_to_rational}.
     * @param x input; see the Java user page for units and limits
     * @return copied exact result
     * @throws PadicException if the C library rejects the input or has no result
     */
    public static Rational toRational(Value x) {
        try (Call c = new Call()) {
            MemorySegment nativex = c.input(x);
            MemorySegment out_num = c.alloc(16);
            MemorySegment out_den = c.alloc(16);
            c.run("to_rational", nativex, out_num, out_den);
            return new Rational(integer(out_num).signed(), integer(out_den).signed());
        }
    }

    /** Calls {@code rm_padic_roots_mod_p}.
     * @param p input; see the Java user page for units and limits
     * @param coeffs input; see the Java user page for units and limits
     * @param capacity maximum result count; must be nonnegative
     * @return copied exact result
     * @throws PadicException if the C library rejects the input or has no result
     */
    public static long[] rootsModP(long p, long[] coeffs, int capacity) {
        try (Call c = new Call()) {
            if (capacity < 0) { throw new IllegalArgumentException("negative capacity"); }
            MemorySegment nativecoeffs = c.input(coeffs);
            MemorySegment out = c.alloc(Math.multiplyExact((long) capacity, 8));
            MemorySegment count = c.alloc(8);
            c.run("roots_mod_p", p, nativecoeffs, (long) coeffs.length, out, (long) capacity, count);
            int length = Math.toIntExact(count(count));
            long[] result = new long[length];
            for (int i = 0; i < length; i++) {
                result[i] = out.getAtIndex(ValueLayout.JAVA_LONG, i);
            }
            return result;
        }
    }

    /** Calls {@code rm_padic_hensel_lift}.
     * @param p input; see the Java user page for units and limits
     * @param coeffs input; see the Java user page for units and limits
     * @param a0 input; see the Java user page for units and limits
     * @param prec input; see the Java user page for units and limits
     * @return copied exact result
     * @throws PadicException if the C library rejects the input or has no result
     */
    public static Value henselLift(long p, long[] coeffs, long a0, int prec) {
        try (Call c = new Call()) {
            MemorySegment nativecoeffs = c.input(coeffs);
            MemorySegment out = c.alloc(24);
            c.run("hensel_lift", p, nativecoeffs, (long) coeffs.length, a0, prec, out);
            return value(out, 0);
        }
    }

    /** Calls {@code rm_padic_simple_roots}.
     * @param p input; see the Java user page for units and limits
     * @param coeffs input; see the Java user page for units and limits
     * @param prec input; see the Java user page for units and limits
     * @param capacity maximum result count; must be nonnegative
     * @return copied exact result
     * @throws PadicException if the C library rejects the input or has no result
     */
    public static Value[] simpleRoots(long p, long[] coeffs, int prec, int capacity) {
        try (Call c = new Call()) {
            if (capacity < 0) { throw new IllegalArgumentException("negative capacity"); }
            MemorySegment nativecoeffs = c.input(coeffs);
            MemorySegment out = c.alloc(Math.multiplyExact((long) capacity, 24));
            MemorySegment count = c.alloc(8);
            c.run("simple_roots", p, nativecoeffs, (long) coeffs.length, prec, out, (long) capacity, count);
            int length = Math.toIntExact(count(count));
            Value[] result = new Value[length];
            for (int i = 0; i < length; i++) {
                result[i] = value(out, (long) i * 24);
            }
            return result;
        }
    }

    /** Calls {@code rm_padic_mahler_coefficients}.
     * @param values input; see the Java user page for units and limits
     * @param capacity maximum result count; must be nonnegative
     * @return copied exact result
     * @throws PadicException if the C library rejects the input or has no result
     */
    public static Value[] mahlerCoefficients(Value[] values, int capacity) {
        try (Call c = new Call()) {
            if (capacity < 0) { throw new IllegalArgumentException("negative capacity"); }
            MemorySegment nativevalues = c.input(values);
            MemorySegment out = c.alloc(Math.multiplyExact((long) capacity, 24));
            MemorySegment count = c.alloc(8);
            c.run("mahler_coefficients", nativevalues, (long) values.length, out, (long) capacity, count);
            int length = Math.toIntExact(count(count));
            Value[] result = new Value[length];
            for (int i = 0; i < length; i++) {
                result[i] = value(out, (long) i * 24);
            }
            return result;
        }
    }

    /** Calls {@code rm_padic_mahler_values}.
     * @param values input; see the Java user page for units and limits
     * @param capacity maximum result count; must be nonnegative
     * @return copied exact result
     * @throws PadicException if the C library rejects the input or has no result
     */
    public static Value[] mahlerValues(Value[] values, int capacity) {
        try (Call c = new Call()) {
            if (capacity < 0) { throw new IllegalArgumentException("negative capacity"); }
            MemorySegment nativevalues = c.input(values);
            MemorySegment out = c.alloc(Math.multiplyExact((long) capacity, 24));
            MemorySegment count = c.alloc(8);
            c.run("mahler_values", nativevalues, (long) values.length, out, (long) capacity, count);
            int length = Math.toIntExact(count(count));
            Value[] result = new Value[length];
            for (int i = 0; i < length; i++) {
                result[i] = value(out, (long) i * 24);
            }
            return result;
        }
    }

    /** Calls {@code rm_padic_hensel_lift_general}.
     * @param p input; see the Java user page for units and limits
     * @param coeffs input; see the Java user page for units and limits
     * @param a0 input; see the Java user page for units and limits
     * @param k input; see the Java user page for units and limits
     * @param prec input; see the Java user page for units and limits
     * @return copied exact result
     * @throws PadicException if the C library rejects the input or has no result
     */
    public static Value henselLiftGeneral(long p, long[] coeffs, long a0, int k, int prec) {
        try (Call c = new Call()) {
            MemorySegment nativecoeffs = c.input(coeffs);
            MemorySegment out = c.alloc(24);
            c.run("hensel_lift_general", p, nativecoeffs, (long) coeffs.length, a0, k, prec, out);
            return value(out, 0);
        }
    }

    /** Calls {@code rm_padic_newton_polygon}.
     * @param p input; see the Java user page for units and limits
     * @param coeffs input; see the Java user page for units and limits
     * @param capacity maximum result count; must be nonnegative
     * @return copied exact result
     * @throws PadicException if the C library rejects the input or has no result
     */
    public static Vertex[] newtonPolygon(long p, long[] coeffs, int capacity) {
        try (Call c = new Call()) {
            if (capacity < 0) { throw new IllegalArgumentException("negative capacity"); }
            MemorySegment nativecoeffs = c.input(coeffs);
            MemorySegment out = c.alloc(Math.multiplyExact((long) capacity, 8));
            MemorySegment count = c.alloc(8);
            c.run("newton_polygon", p, nativecoeffs, (long) coeffs.length, out, (long) capacity, count);
            int length = Math.toIntExact(count(count));
            Vertex[] result = new Vertex[length];
            for (int i = 0; i < length; i++) {
                result[i] = new Vertex(out.get(ValueLayout.JAVA_INT, (long) i * 8), out.get(ValueLayout.JAVA_INT, (long) i * 8 + 4));
            }
            return result;
        }
    }

    /** Calls {@code rm_padic_root_valuations}.
     * @param p input; see the Java user page for units and limits
     * @param coeffs input; see the Java user page for units and limits
     * @param capacity maximum result count; must be nonnegative
     * @return copied exact result
     * @throws PadicException if the C library rejects the input or has no result
     */
    public static RootValuation[] rootValuations(long p, long[] coeffs, int capacity) {
        try (Call c = new Call()) {
            if (capacity < 0) { throw new IllegalArgumentException("negative capacity"); }
            MemorySegment nativecoeffs = c.input(coeffs);
            MemorySegment out = c.alloc(Math.multiplyExact((long) capacity, 24));
            MemorySegment count = c.alloc(8);
            c.run("root_valuations", p, nativecoeffs, (long) coeffs.length, out, (long) capacity, count);
            int length = Math.toIntExact(count(count));
            RootValuation[] result = new RootValuation[length];
            for (int i = 0; i < length; i++) {
                result[i] = new RootValuation(out.get(ValueLayout.JAVA_LONG, (long) i * 24), out.get(ValueLayout.JAVA_LONG, (long) i * 24 + 8), out.get(ValueLayout.JAVA_INT, (long) i * 24 + 16));
            }
            return result;
        }
    }

    /** Calls {@code rm_padic_roots_in_zp}.
     * @param p input; see the Java user page for units and limits
     * @param coeffs input; see the Java user page for units and limits
     * @param prec input; see the Java user page for units and limits
     * @param capacity maximum result count; must be nonnegative
     * @return copied exact result
     * @throws PadicException if the C library rejects the input or has no result
     */
    public static Value[] rootsInZp(long p, long[] coeffs, int prec, int capacity) {
        try (Call c = new Call()) {
            if (capacity < 0) { throw new IllegalArgumentException("negative capacity"); }
            MemorySegment nativecoeffs = c.input(coeffs);
            MemorySegment out = c.alloc(Math.multiplyExact((long) capacity, 24));
            MemorySegment count = c.alloc(8);
            c.run("roots_in_zp", p, nativecoeffs, (long) coeffs.length, prec, out, (long) capacity, count);
            int length = Math.toIntExact(count(count));
            Value[] result = new Value[length];
            for (int i = 0; i < length; i++) {
                result[i] = value(out, (long) i * 24);
            }
            return result;
        }
    }

    /** Calls {@code rm_padic_factorial_unit}.
     * @param p input; see the Java user page for units and limits
     * @param n input; see the Java user page for units and limits
     * @param prec input; see the Java user page for units and limits
     * @return copied exact result
     * @throws PadicException if the C library rejects the input or has no result
     */
    public static Value factorialUnit(long p, long n, int prec) {
        try (Call c = new Call()) {
            MemorySegment out = c.alloc(24);
            c.run("factorial_unit", p, n, prec, out);
            return value(out, 0);
        }
    }

    /** Calls {@code rm_padic_factorial_padic}.
     * @param p input; see the Java user page for units and limits
     * @param n input; see the Java user page for units and limits
     * @param prec input; see the Java user page for units and limits
     * @return copied exact result
     * @throws PadicException if the C library rejects the input or has no result
     */
    public static Value factorialPadic(long p, long n, int prec) {
        try (Call c = new Call()) {
            MemorySegment out = c.alloc(24);
            c.run("factorial_padic", p, n, prec, out);
            return value(out, 0);
        }
    }

    /** Calls {@code rm_padic_binomial_padic}.
     * @param p input; see the Java user page for units and limits
     * @param n input; see the Java user page for units and limits
     * @param k input; see the Java user page for units and limits
     * @param prec input; see the Java user page for units and limits
     * @return copied exact result
     * @throws PadicException if the C library rejects the input or has no result
     */
    public static Value binomialPadic(long p, long n, long k, int prec) {
        try (Call c = new Call()) {
            MemorySegment out = c.alloc(24);
            c.run("binomial_padic", p, n, k, prec, out);
            return value(out, 0);
        }
    }

    /** Calls {@code rm_padic_principal_unit}.
     * @param x input; see the Java user page for units and limits
     * @return copied exact result
     * @throws PadicException if the C library rejects the input or has no result
     */
    public static Value principalUnit(Value x) {
        try (Call c = new Call()) {
            MemorySegment nativex = c.input(x);
            MemorySegment out = c.alloc(24);
            c.run("principal_unit", nativex, out);
            return value(out, 0);
        }
    }

    /** Calls {@code rm_padic_unit_power}.
     * @param x input; see the Java user page for units and limits
     * @param a input; see the Java user page for units and limits
     * @return copied exact result
     * @throws PadicException if the C library rejects the input or has no result
     */
    public static Value unitPower(Value x, Value a) {
        try (Call c = new Call()) {
            MemorySegment nativex = c.input(x);
            MemorySegment nativea = c.input(a);
            MemorySegment out = c.alloc(24);
            c.run("unit_power", nativex, nativea, out);
            return value(out, 0);
        }
    }

    /** Calls {@code rm_padic_principal_root}.
     * @param x input; see the Java user page for units and limits
     * @param n input; see the Java user page for units and limits
     * @return copied exact result
     * @throws PadicException if the C library rejects the input or has no result
     */
    public static Value principalRoot(Value x, long n) {
        try (Call c = new Call()) {
            MemorySegment nativex = c.input(x);
            MemorySegment out = c.alloc(24);
            c.run("principal_root", nativex, n, out);
            return value(out, 0);
        }
    }

    /** Calls {@code rm_padic_nth_root_count}.
     * @param p input; see the Java user page for units and limits
     * @param n input; see the Java user page for units and limits
     * @return copied exact result
     * @throws PadicException if the C library rejects the input or has no result
     */
    public static long nthRootCount(long p, long n) {
        try (Call c = new Call()) {
            MemorySegment out = c.alloc(8);
            c.run("nth_root_count", p, n, out);
            return out.get(ValueLayout.JAVA_LONG, 0);
        }
    }

    /** Calls {@code rm_padic_is_nth_power}.
     * @param x input; see the Java user page for units and limits
     * @param n input; see the Java user page for units and limits
     * @return copied exact result
     * @throws PadicException if the C library rejects the input or has no result
     */
    public static boolean isNthPower(Value x, long n) {
        try (Call c = new Call()) {
            MemorySegment nativex = c.input(x);
            MemorySegment out = c.alloc(4);
            c.run("is_nth_power", nativex, n, out);
            return out.get(ValueLayout.JAVA_INT, 0) != 0;
        }
    }

    /** Calls {@code rm_padic_nth_root}.
     * @param x input; see the Java user page for units and limits
     * @param n input; see the Java user page for units and limits
     * @return copied exact result
     * @throws PadicException if the C library rejects the input or has no result
     */
    public static Value nthRoot(Value x, long n) {
        try (Call c = new Call()) {
            MemorySegment nativex = c.input(x);
            MemorySegment out = c.alloc(24);
            c.run("nth_root", nativex, n, out);
            return value(out, 0);
        }
    }

    /** Calls {@code rm_padic_hilbert_symbol}.
     * @param a input; see the Java user page for units and limits
     * @param b input; see the Java user page for units and limits
     * @return copied exact result
     * @throws PadicException if the C library rejects the input or has no result
     */
    public static int hilbertSymbol(Value a, Value b) {
        try (Call c = new Call()) {
            MemorySegment nativea = c.input(a);
            MemorySegment nativeb = c.input(b);
            MemorySegment out = c.alloc(4);
            c.run("hilbert_symbol", nativea, nativeb, out);
            return out.get(ValueLayout.JAVA_INT, 0);
        }
    }

    /** Calls {@code rm_padic_square_class}.
     * @param x input; see the Java user page for units and limits
     * @return copied exact result
     * @throws PadicException if the C library rejects the input or has no result
     */
    public static Int128 squareClass(Value x) {
        try (Call c = new Call()) {
            MemorySegment nativex = c.input(x);
            MemorySegment out = c.alloc(16);
            c.run("square_class", nativex, out);
            return integer(out);
        }
    }

    /** Calls {@code rm_padic_form_discriminant}.
     * @param diag input; see the Java user page for units and limits
     * @return copied exact result
     * @throws PadicException if the C library rejects the input or has no result
     */
    public static Int128 formDiscriminant(Value[] diag) {
        try (Call c = new Call()) {
            MemorySegment nativediag = c.input(diag);
            MemorySegment out = c.alloc(16);
            c.run("form_discriminant", nativediag, (long) diag.length, out);
            return integer(out);
        }
    }

    /** Calls {@code rm_padic_hasse_invariant}.
     * @param diag input; see the Java user page for units and limits
     * @return copied exact result
     * @throws PadicException if the C library rejects the input or has no result
     */
    public static int hasseInvariant(Value[] diag) {
        try (Call c = new Call()) {
            MemorySegment nativediag = c.input(diag);
            MemorySegment out = c.alloc(4);
            c.run("hasse_invariant", nativediag, (long) diag.length, out);
            return out.get(ValueLayout.JAVA_INT, 0);
        }
    }

    /** Calls {@code rm_padic_is_isotropic}.
     * @param diag input; see the Java user page for units and limits
     * @return copied exact result
     * @throws PadicException if the C library rejects the input or has no result
     */
    public static boolean isIsotropic(Value[] diag) {
        try (Call c = new Call()) {
            MemorySegment nativediag = c.input(diag);
            MemorySegment out = c.alloc(4);
            c.run("is_isotropic", nativediag, (long) diag.length, out);
            return out.get(ValueLayout.JAVA_INT, 0) != 0;
        }
    }

    /** Builds the C int128 representation of a signed long.
     * @param v signed value
     * @return two's-complement record
     */
    public static Int128 int128FromI64(long v) { return new Int128(v, v < 0 ? -1 : 0); }
    /** Builds the C int128 representation of an unsigned long.
     * @param v unsigned bits
     * @return zero-extended record
     */
    public static Int128 int128FromU64(long v) { return new Int128(v, 0); }
    /** Constructs and validates a p-adic value through the C constructor.
     * @param p prime bits
     * @param val valuation
     * @param unit unit bits
     * @param prec relative precision
     * @return validated value
     */
    public static Value newValue(long p, int val, long unit, int prec) {
        return new_(p, val, unit, prec);
    }
    /** Maps an encoded failure to its C error category.
     * @param code encoded error code
     * @return category
     */
    public static PadicException.Kind errorKind(int code) {
        int kind = (int) invoke("error_kind", ValueLayout.JAVA_INT, code);
        return PadicException.kindOf(kind);
    }
    /** Gets the C category name.
     * @param code encoded error code
     * @return copied static name
     */
    // Required FFM boundary; descriptors and static string lifetimes follow the C header.
    @SuppressWarnings("restricted")
    public static String errorKindName(int code) {
        MemorySegment s = (MemorySegment) invoke("error_kind_name", ValueLayout.ADDRESS, code);
        return s.reinterpret(128).getString(0);
    }
    /** Returns the native library version.
     * @return version */
    // Required FFM boundary; descriptors and static string lifetimes follow the C header.
    @SuppressWarnings("restricted")
    public static String version() {
        MemorySegment s = (MemorySegment) invoke("version", ValueLayout.ADDRESS);
        return s.reinterpret(128).getString(0);
    }
}
