package com.ricemath.padic;

import java.nio.file.Files;
import java.nio.file.Path;
import java.util.Arrays;
import java.util.Set;
import java.util.stream.Collectors;
import java.util.regex.Pattern;

/** Checks the public binding against every function in the C header. */
public final class CoverageTest {
    private CoverageTest() { }

    /** Runs header coverage.
     * @param args unused */
    public static void main(String[] args) throws Exception {
        Set<String> methods = Arrays.stream(Padic.class.getMethods())
            .map(m -> m.getName()).collect(Collectors.toSet());
        String header = Files.readString(Path.of("capi/include/ricemath_padic.h"));
        var matcher = Pattern.compile("\\b(rm_padic_[a-z0-9_]+)\\(").matcher(header);
        int count = 0;
        while (matcher.find()) {
            String c = matcher.group(1).substring("rm_padic_".length());
            StringBuilder java = new StringBuilder();
            boolean upper = false;
            for (char ch : c.toCharArray()) {
                if (ch == '_') { upper = true; }
                else { java.append(upper ? Character.toUpperCase(ch) : ch); upper = false; }
            }
            if (!methods.contains(java.toString()) && !(c.equals("new")
                && methods.contains("newValue")
                && Files.readString(Path.of("java/README.md")).contains("rm_padic_new: Java reserves `new`"))) {
                throw new AssertionError("Missing Java method for " + matcher.group(1));
            }
            count++;
        }
        if (count < 50) { throw new AssertionError("Header coverage was empty or incomplete"); }
        System.out.println("Java header coverage: " + count + " functions");
    }
}
