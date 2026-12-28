package com.ricemath.sky.kotlin

import com.ricemath.sky.Sky as JSky
import com.ricemath.sky.SkyException as JSkyException
import java.io.File
import java.lang.reflect.InvocationTargetException
import java.lang.reflect.Method

// Tests of the Kotlin package. Run: TestMainKt <coverage|replay|errors|page>.
// Each test fails with an exception. The gate runs them from the root of the repository.

private val SUFFIXES = listOf("_propagate_f32", "_propagate", "_f32_u", "_u")
private val WRAPPER = File("kotlin/src/main/kotlin/com/ricemath/sky/kotlin/Sky.kt")

private fun fail(message: String): Nothing = throw AssertionError(message)

private fun check(condition: Boolean, message: String) {
    if (!condition) fail(message)
}

private fun camel(name: String): String {
    val words = name.split("_")
    return words[0] + words.drop(1).joinToString("") { it.replaceFirstChar(Char::uppercaseChar) }
}

private fun number(text: String): Double = when (text) {
    "nan", "-nan" -> Double.NaN
    "inf" -> Double.POSITIVE_INFINITY
    "-inf" -> Double.NEGATIVE_INFINITY
    else -> text.toDouble()
}

private fun headerNames(): List<String> {
    val names = sortedSetOf<String>()
    for (header in listOf("ricemath_sky.h", "ricemath_sky_uncertain.h")) {
        val text = File("capi/include/$header").readText()
        Regex("""\brm_sky_(\w+)\(""").findAll(text).forEach { names.add(it.groupValues[1]) }
    }
    return names.toList()
}

private fun split(name: String): Pair<String, String> {
    val suffix = SUFFIXES.firstOrNull { name.endsWith(it) && name.length > it.length }
    return if (suffix == null) Pair(name, "") else Pair(name.removeSuffix(suffix), suffix)
}

private fun coverage() {
    val names = headerNames()
    check(names.isNotEmpty(), "the headers hold no C function: the parser found nothing")
    val lines = WRAPPER.readLines()
    val listed = File("kotlin/not-in-this-package.tsv").readLines().filter { it.isNotBlank() }
        .associate { it.substringBefore('\t') to it.substringAfter('\t') }
    var calls = 0
    for (name in names) {
        val (base, suffix) = split(name)
        val call = "= JSky.${camel(base)}("
        val wanted = suffix == "" || suffix == "_propagate"
        val found = wanted && lines.any {
            "fun ${camel(base)}(" in it && call in it && ("Measured" in it) == (suffix != "")
        }
        if (found) {
            calls++
        } else {
            check("rm_sky_$name" in listed, "no Kotlin call and no line in not-in-this-package.tsv: rm_sky_$name")
        }
    }
    for (name in listed.keys) {
        check(name.removePrefix("rm_sky_") in names, "not-in-this-package.tsv names a function that is not in the headers: $name")
    }
    for (line in File("kotlin/not-in-this-package.tsv").readLines().filter { it.isNotBlank() }) {
        check(line.split('\t').size == 2 && line.substringAfter('\t').isNotBlank(), "a line has no reason: $line")
    }
    println("coverage: ${names.size} C functions, $calls Kotlin calls, ${names.size - calls} listed with a reason")
}

private val called = sortedSetOf<String>()

private fun method(name: String): Method = Sky::class.java.methods.first {
    it.name == camel(name) && it.returnType != MeasuredResult::class.java && !it.isSynthetic
}

private fun invoke(m: Method, args: Array<Any?>): Any? {
    try {
        return m.invoke(null, *args)
    } catch (e: InvocationTargetException) {
        throw e.cause ?: e
    }
}

private fun call(name: String, variant: String, c: List<String>): Any? {
    val m = method(name)
    called.add(m.name)
    val types = m.parameterTypes
    val args = arrayOfNulls<Any>(types.size)
    for (i in types.indices) {
        args[i] = when {
            types[i] == JSky.Body::class.java -> {
                val body = JSky.BodyState(number(c[6]), number(c[7]), number(c[8]))
                JSky.Body { body }
            }
            name == "twilight" && i == 4 -> when (variant.split("/")[0]) {
                "civil" -> 0
                "nautical" -> 1
                else -> 2
            }
            types[i] == Int::class.javaPrimitiveType -> number(c[i + 2]).toInt()
            else -> number(c[i + 2])
        }
    }
    return invoke(m, args)
}

private fun field(value: Any, name: String): Double {
    if (value is Number) return value.toDouble()
    return (value.javaClass.getMethod(camel(name)).invoke(value) as Number).toDouble()
}

private fun replayValues(): Int {
    var rows = 0
    for (line in File("tests/fixtures/values.tsv").readLines()) {
        if (line.startsWith("#") || line.startsWith("function")) continue
        val c = line.split("\t")
        val error = c[9]
        val result: Any
        try {
            result = call(c[0], c[1], c)!!
        } catch (e: SkyException) {
            val expected = when {
                error == "NoValue" -> e.kind() == JSkyException.Kind.NO_VALUE
                error.startsWith("InvalidInput:") ->
                    e.kind() == JSkyException.Kind.INVALID_INPUT && e.field() == error.substring(13)
                else -> false
            }
            check(expected, "$line -> $e")
            rows++
            continue
        }
        val part = c[1].substringAfterLast('/')
        if (error == "Absent") {
            check(field(result, "has_$part") == 0.0, line)
            check(field(result, part).isNaN(), line)
        } else {
            check(error == "-", "expected error: $line")
            val actual = field(result, part)
            var delta = actual - number(c[10])
            if (c[13] == "tau") delta = Math.IEEEremainder(delta, 2 * Math.PI)
            check(Math.abs(delta) <= number(c[12]), "$line -> $actual")
        }
        rows++
    }
    return rows
}

private fun replayConstellations(): Int {
    var rows = 0
    for (line in File("tests/fixtures/constellations.tsv").readLines()) {
        if (line.startsWith("#") || line.startsWith("function") || line.split("\t")[5].startsWith("NULL:")) continue
        val c = line.split("\t")
        val parts = if (c[5] == "-") emptyList() else c[5].split(";")
        val table = parts.map {
            val f = it.split(",")
            ConstellationBoundary(number(f[0]), number(f[1]), number(f[2]), f[3])
        }.toTypedArray()
        val b1875 = c[0] == "constellation_at_b1875"
        try {
            val actual = if (b1875) Sky.constellationAtB1875(number(c[2]), number(c[3]), table)
            else Sky.constellationAt(number(c[2]), number(c[3]), number(c[4]), table)
            check(c[6] == "-", "expected error $line")
            check(actual.hasMatch() == (if (c[7] == "-") 0 else 1), line)
            if (actual.hasMatch() != 0) check(actual.abbreviation() == c[7], line)
        } catch (e: SkyException) {
            check(c[6].startsWith("InvalidInput:") && e.field() == c[6].substring(13), "$line -> $e")
        }
        called.add(if (b1875) "constellationAtB1875" else "constellationAt")
        rows++
    }
    return rows
}

private fun replayNative(): Int {
    val process = ProcessBuilder("target/kotlin/reference").start()
    val output = String(process.inputStream.readAllBytes())
    check(process.waitFor() == 0, "the C reference program failed")
    var count = 0
    for (row in output.lines().filter { it.isNotBlank() }) {
        val columns = row.split("\t")
        val inputs = columns[1].split(",")
        val m = method(columns[0])
        called.add(m.name)
        val args = arrayOfNulls<Any>(m.parameterTypes.size)
        for (i in args.indices) {
            args[i] = if (m.parameterTypes[i] == Int::class.javaPrimitiveType) inputs[i].toInt() else number(inputs[i])
        }
        val status = columns[2].toInt()
        try {
            val actual = invoke(m, args)
            check(status == 0, "expected C failure $row")
            val expected = columns[3].split(",")
            if (actual is Number) {
                same(actual.toDouble(), expected[0], row)
            } else {
                val fields = actual!!.javaClass.recordComponents
                check(fields.size == expected.size, row)
                for (i in fields.indices) same((fields[i].accessor.invoke(actual) as Number).toDouble(), expected[i], row)
            }
        } catch (e: SkyException) {
            check(status != 0 && e.code() == status, "$row -> $e")
        }
        count++
    }
    return count
}

private fun same(actual: Double, expected: String, row: String) {
    val want = number(expected)
    check(java.lang.Double.doubleToLongBits(actual) == java.lang.Double.doubleToLongBits(want), "$row -> $actual")
}

private fun replay() {
    val rows = replayValues()
    val constellations = replayConstellations()
    val native = replayNative()
    check(rows > 0 && constellations > 0 && native > 0, "a replay source gave no rows")
    val plain = Sky.deltaT(2000.0)
    val measured = Sky.deltaT(measured(2000.0))
    check(measured.value(measured.outputs[0]) == plain, "the Measured overload differs from the plain call")
    println("replay: $rows value rows (tolerance of each row), $constellations constellation rows, $native C reference rows (same bits)")
    println("replay float: no replay data: the Java package and the C reference have no float call")
    val names = Sky::class.java.methods.filter { !it.isSynthetic && it.declaringClass == Sky::class.java }
        .map { it.name }.toSortedSet()
    for (name in names.filter { it !in called }) {
        println("replay: no replay data for $name: no row in the value file or in the C reference program")
    }
}

private fun errors() {
    try {
        Sky.julianDay(2024, 13, 1.0)
        fail("expected an error")
    } catch (e: SkyException) {
        check(e.kind() == JSkyException.Kind.INVALID_INPUT && e.code() == 513 && e.field() == "month" && e.reason().isNotEmpty(), e.toString())
    }
    check(Sky.julianDay(year = 2000, month = 1, day = 1.5) == 2451545.0, "the process survives an error")
    check(Sky.errorKind(513) == JSkyException.Kind.INVALID_INPUT, "errorKind")
    check(Sky.errorKindName(513) == "invalid_input", "errorKindName")
    check(Sky.version().isNotBlank(), "version")
    try {
        measured(1.0, -1.0)
        fail("a negative standard deviation was accepted")
    } catch (e: SkyException) {
        check(e.kind() == JSkyException.Kind.INVALID_INPUT, e.toString())
    }
    check(Sky.refractionFromApparent(altitude = 0.1) == Sky.refractionFromApparent(0.1, 1010.0, 10.0), "default pressure and temperature")
    check(Sky.refractionFromTrue(altitude = 0.1) == Sky.refractionFromTrue(0.1, 1010.0, 10.0), "default pressure and temperature, true altitude")
    check(Sky.twilight(2451545.0, 64.0, 0.8, 0.1) == Sky.twilight(2451545.0, 64.0, 0.8, 0.1, kind = 0), "default twilight kind")
    println("errors: passed")
}

private fun run(command: List<String>): String {
    val process = ProcessBuilder(command).redirectErrorStream(true).start()
    val text = String(process.inputStream.readAllBytes())
    check(process.waitFor() == 0, "command failed: ${command.joinToString(" ")}\n$text")
    return text
}

private fun page() {
    val page = File("kotlin/README.md").readText()
    check("<!-- package: in preparation -->" !in page, "the page says that the package is in preparation")
    for (name in headerNames().map { split(it).first }.toSortedSet()) {
        check(page.lines().any { it.startsWith("| `${camel(name)}`") }, "the table of the page has no line for ${camel(name)}")
    }
    val pairs = Regex("```kotlin\\n(.*?)\\n```\\s*Output:\\s*```text\\n(.*?)\\n```", RegexOption.DOT_MATCHES_ALL).findAll(page).toList()
    check(pairs.size >= 2, "the page needs at least two examples with output")
    val dir = File("target/kotlin/page")
    dir.mkdirs()
    val files = pairs.mapIndexed { i, pair ->
        val file = File(dir, "Example$i.kt")
        file.writeText("package page$i\n\n" + pair.groupValues[1] + "\n")
        file
    }
    val classes = File(dir, "classes")
    val classpath = System.getProperty("java.class.path")
    val kotlinc = System.getenv("KOTLINC") ?: "kotlinc"
    run(listOf(kotlinc, "-Werror", "-jvm-target", "22", "-cp", classpath, "-d", classes.path) + files.map { it.path })
    val java = File(System.getProperty("java.home"), "bin/java").path
    for ((i, pair) in pairs.withIndex()) {
        val actual = run(listOf(java, "--enable-native-access=ALL-UNNAMED", "-Dricemath.sky.lib=" + System.getProperty("ricemath.sky.lib"),
            "-cp", classpath + File.pathSeparator + classes.path, "page$i.Example${i}Kt"))
        check(actual.replace("\r\n", "\n") == pair.groupValues[2] + "\n", "example $i differs: $actual")
    }
    println("page: ${pairs.size} examples ran and match; every function has a table line")
}

fun main(args: Array<String>) {
    check(args.size == 1, "usage: TestMainKt <coverage|replay|errors|page>")
    when (args[0]) {
        "coverage" -> coverage()
        "replay" -> replay()
        "errors" -> errors()
        "page" -> page()
        else -> fail("unknown test: ${args[0]}")
    }
}
