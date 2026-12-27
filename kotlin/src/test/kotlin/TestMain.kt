import com.ricemath.padic.kotlin.Int128
import com.ricemath.padic.kotlin.Padic
import com.ricemath.padic.kotlin.PadicError
import com.ricemath.padic.kotlin.Rational
import com.ricemath.padic.kotlin.RootValuation
import com.ricemath.padic.kotlin.Value
import com.ricemath.padic.kotlin.Vertex
import java.io.File
import java.lang.reflect.InvocationTargetException
import java.math.BigInteger

private class Fn(val name: String, val input: String, val output: String, val order: IntArray = intArrayOf(), val capacity: Int = 0)

private val FUNCTIONS = listOf(
    Fn("add", "vv", "v"), Fn("sub", "vv", "v"), Fn("mul", "vv", "v"), Fn("div", "vv", "v"),
    Fn("neg", "v", "v"), Fn("inverse", "v", "v"), Fn("log", "v", "v"), Fn("exp", "v", "v"),
    Fn("moritaGamma", "v", "v"), Fn("sqrt", "v", "v"), Fn("pow", "vi", "v"), Fn("isSquare", "v", "s"),
    Fn("teichmuller", "uus", "v"), Fn("fromInteger", "ujs", "v"), Fn("fromRational", "ujjs", "v"),
    Fn("valuation", "uj", "s"), Fn("rationalValuation", "ujj", "s"), Fn("factorialValuation", "uu", "u"),
    Fn("binomialValuation", "uuu", "u"), Fn("padicAbs", "ujj", "jj"), Fn("digits", "v", "U", capacity = 62),
    Fn("fromDigits", "usU", "v"), Fn("toRational", "v", "jj"), Fn("rootsModP", "uI", "U", capacity = 32),
    Fn("henselLift", "uusI", "v", intArrayOf(0, 3, 1, 2)), Fn("simpleRoots", "usI", "V", intArrayOf(0, 2, 1), 32),
    Fn("mahlerCoefficients", "V", "V", capacity = -1), Fn("mahlerValues", "V", "V", capacity = -1),
    Fn("henselLiftGeneral", "uussI", "v", intArrayOf(0, 4, 1, 2, 3)), Fn("newtonPolygon", "uI", "T", capacity = 33),
    Fn("rootValuations", "uI", "R", capacity = 33), Fn("rootsInZp", "usI", "V", intArrayOf(0, 2, 1), 32),
    Fn("factorialUnit", "uus", "v"), Fn("factorialPadic", "uus", "v"), Fn("binomialPadic", "uuus", "v"),
    Fn("principalUnit", "v", "v"), Fn("unitPower", "vv", "v"), Fn("principalRoot", "vu", "v"),
    Fn("nthRootCount", "uu", "u"), Fn("isNthPower", "vu", "s"), Fn("nthRoot", "vu", "v"),
    Fn("hilbertSymbol", "vv", "s"), Fn("squareClass", "v", "j"), Fn("formDiscriminant", "V", "j"),
    Fn("hasseInvariant", "V", "s"), Fn("isIsotropic", "V", "s"),
)

private fun slots(text: String): LongArray =
    if (text == "-") LongArray(0) else text.split(",").map { java.lang.Long.parseUnsignedLong(it, 16) }.toLongArray()

private fun take(rest: ArrayDeque<Long>, type: Char): Any {
    if (type.isUpperCase()) {
        if (type == 'V') {
            val count = rest.size / 4
            return Array(count) { take(rest, 'v') as Value }
        }
        return LongArray(rest.size) { rest.removeFirst() }
    }
    val raw = rest.removeFirst()
    return when (type) {
        'v' -> {
            val unit = rest.removeFirst()
            val val1 = java.lang.Double.longBitsToDouble(rest.removeFirst()).toInt()
            val prec = java.lang.Double.longBitsToDouble(rest.removeFirst()).toInt()
            Value(raw, unit, val1, prec)
        }
        'j' -> Int128(raw, rest.removeFirst()).signed()
        's' -> java.lang.Double.longBitsToDouble(raw).toInt()
        else -> raw
    }
}

private fun small(out: MutableList<Long>, n: Long) { out.add(java.lang.Double.doubleToRawLongBits(n.toDouble())) }

private fun encode(out: MutableList<Long>, value: Any, layout: String) {
    if (layout.length > 1) {
        val r = value as Rational
        encode(out, r.numerator(), "j"); encode(out, r.denominator(), "j")
        return
    }
    val type = layout[0]
    if (type.isUpperCase()) {
        val one = layout.lowercase()
        when (value) {
            is LongArray -> value.forEach { encode(out, it, one) }
            else -> (value as Array<*>).forEach { encode(out, it!!, one) }
        }
    } else if (value is Value) {
        out.add(value.p()); out.add(value.unit()); small(out, value.`val`().toLong())
        small(out, Integer.toUnsignedLong(value.prec()))
    } else if (value is Vertex) {
        small(out, Integer.toUnsignedLong(value.degree())); small(out, Integer.toUnsignedLong(value.valuation()))
    } else if (value is RootValuation) {
        out.add(value.numerator()); out.add(value.denominator()); small(out, Integer.toUnsignedLong(value.multiplicity()))
    } else if (type == 'j') {
        val n = if (value is Int128) value.signed() else value as BigInteger
        out.add(n.toLong()); out.add(n.shiftRight(64).toLong())
    } else if (type == 's') {
        small(out, if (value is Boolean) (if (value) 1 else 0) else (value as Number).toLong())
    } else out.add((value as Number).toLong())
}

private fun replayRow(row: List<String>, covered: MutableSet<Int>) {
    val number = row[2].toInt()
    covered.add(number)
    val f = FUNCTIONS[if (number < 15) number else number - 2]
    val input = ArrayDeque<Long>()
    slots(row[4]).forEach { input.add(it) }
    val decoded = f.input.map { take(input, it) }
    check(input.isEmpty()) { "Unconsumed native slots" }
    val args = ArrayList<Any>()
    if (f.order.isEmpty()) args.addAll(decoded) else f.order.forEach { args.add(decoded[it]) }
    if (f.capacity != 0) args.add(if (f.capacity == -1) (args[0] as Array<*>).size else f.capacity)
    val method = Padic::class.java.methods.first { it.name == f.name && it.parameterCount == args.size }
    val status = row[6].toInt()
    try {
        val value = method.invoke(null, *args.toTypedArray())
        check(status == 0) { "Expected native failure $status" }
        val bits = ArrayList<Long>()
        encode(bits, value, f.output)
        check(bits.toLongArray().contentEquals(slots(row[5]))) { "Different result bits: $bits != ${row[5]}" }
    } catch (invocation: InvocationTargetException) {
        val error = invocation.cause as? PadicError ?: throw invocation
        val field = error.detail().field().ifEmpty { "-" }
        check(status != 0 && error.detail().code() == status && field == row[7]) { "Different error: $error" }
    }
}

private fun replay(path: String) {
    var count = 0
    var end = -1
    val covered = HashSet<Int>()
    val lines = File(path).readLines()
    for (line in lines) {
        if (line.startsWith("R\t")) {
            try { replayRow(line.split("\t"), covered) } catch (e: Throwable) { throw AssertionError(line, e) }
            count++
        } else if (line.startsWith("END ")) end = line.substring(4).toInt()
    }
    check(count != 0 && count == end && lines.last() == "END $count") { "Native replay count mismatch" }
    val expected = (0 until FUNCTIONS.size + 2).filter { it != 15 && it != 16 }.toSet()
    check(covered == expected) { "Missing function replay: $covered" }
    // Same tolerance as the Java test: every result bit is equal. The library has no float or uncertain forms.
    println("Kotlin exact replay: $count rows, ${covered.size} functions; double only, no float form exists")
    println("No replay data (reason: no fixture rows for these): zero, newValue, int128FromI64, int128FromU64, errorKind, errorKindName, version")
}

private fun camel(c: String): String {
    val sb = StringBuilder()
    var up = false
    for (ch in c) { if (ch == '_') up = true else { sb.append(if (up) ch.uppercaseChar() else ch); up = false } }
    return sb.toString()
}

private fun headerNames(): List<String> {
    val header = File("capi/include/ricemath_padic.h").readText()
    return Regex("\\b(rm_padic_[a-z0-9_]+)\\(").findAll(header).map { it.groupValues[1] }.distinct().toList()
}

private fun coverage() {
    val names = headerNames()
    check(names.isNotEmpty()) { "No function found in the C headers" }
    val src = File("kotlin/src/main/kotlin/com/ricemath/padic/kotlin").walk().filter { it.extension == "kt" }
        .joinToString("\n") { it.readText() }
    val calls = Regex("JavaPadic\\.(\\w+)\\(").findAll(src).map { it.groupValues[1] }.toSet()
    val absent = File("kotlin/not-in-this-package.tsv").readLines()
        .filter { it.isNotBlank() && !it.startsWith("#") }.map { it.substringBefore('\t') }.toSet()
    val missing = names.filter { n ->
        val c = n.removePrefix("rm_padic_")
        val j = if (c == "new") "newValue" else camel(c)
        j !in calls && n !in absent && c !in absent
    }
    check(missing.isEmpty()) { "No Kotlin call and no line in not-in-this-package.tsv for: $missing" }
    println("Kotlin header coverage: ${names.size - absent.size} wrapped, ${absent.size} listed as absent")
}

private fun errors() {
    try {
        Padic.valuation(5, BigInteger.ZERO)
        error("No exception")
    } catch (e: PadicError) {
        check(e.kind().name == "NO_VALUE") { "Wrong kind ${e.kind()}" }
        check(e.detail().reason() == "the valuation of 0 is infinite") { "Wrong reason ${e.detail().reason()}" }
    }
    try {
        Padic.fromInteger(4, BigInteger.TEN)
        error("No exception")
    } catch (e: PadicError) {
        check(e.kind().name == "INVALID_INPUT") { "Wrong kind ${e.kind()}" }
        check(e.detail().code() != 0) { "No code" }
    }
    check(Padic.errorKindName(Padic.errorKind(1).ordinal).isNotEmpty())
    check(Padic.version().isNotEmpty())
    val d = Padic.digits(Padic.fromRational(5, BigInteger.ONE, BigInteger.valueOf(3), 4))
    check(d.toList() == listOf(2L, 3L, 1L, 3L)) { "Wrong default digits $d" }
    println("Kotlin errors and default arguments: PASS")
}

private fun page(outDir: String) {
    val page = File("kotlin/README.md").readText()
    check("<!-- package: in preparation -->" !in page) { "Page still says in preparation" }
    val code = Regex("```kotlin\\n(.*?)```", RegexOption.DOT_MATCHES_ALL).findAll(page).map { it.groupValues[1] }.toList()
    val text = Regex("```text\\n(.*?)```", RegexOption.DOT_MATCHES_ALL).findAll(page).map { it.groupValues[1] }.toList()
    check(code.size >= 2 && text.size >= 2) { "Missing example or error example" }
    val dir = File(outDir); dir.mkdirs()
    File(dir, "Example.kt").writeText(code[0])
    File(dir, "Example.expected").writeText(text[0])
    File(dir, "ErrorExample.kt").writeText(
        "import com.ricemath.padic.kotlin.Padic\nimport com.ricemath.padic.kotlin.PadicError\n" +
            "import java.math.BigInteger\nfun main() {\n" + code[1] + "\n}\n")
    File(dir, "ErrorExample.expected").writeText(text[1])
    val rows = page.lines().filter { it.startsWith("| `") }.map { it.substringAfter("| `").substringBefore("`") }.toSet()
    for (m in Padic::class.java.declaredMethods) {
        if (java.lang.reflect.Modifier.isPublic(m.modifiers) && m.name !in rows) error("No table line for ${m.name}")
    }
    check("## Release notes" in page) { "No release notes" }
    println("Kotlin page: example files written, every function has a table line: PASS")
}

fun main(args: Array<String>) {
    when (args.firstOrNull()) {
        "coverage" -> coverage()
        "replay" -> replay(args[1])
        "errors" -> errors()
        "page" -> page(args[1])
        else -> throw IllegalArgumentException("Test name: coverage, replay, errors or page")
    }
}
