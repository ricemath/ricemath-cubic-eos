import com.ricemath.cubiceos.kotlin.CubicEosException
import com.ricemath.cubiceos.kotlin.Component
import com.ricemath.cubiceos.kotlin.ComponentF32
import com.ricemath.cubiceos.kotlin.Family
import com.ricemath.cubiceos.kotlin.FlashPhase
import com.ricemath.cubiceos.kotlin.Measured
import com.ricemath.cubiceos.kotlin.MixtureF32
import com.ricemath.cubiceos.kotlin.Phase
import com.ricemath.cubiceos.kotlin.UncertainResult
import com.ricemath.cubiceos.kotlin.component
import com.ricemath.cubiceos.kotlin.measured
import com.ricemath.cubiceos.kotlin.mixture
import com.ricemath.cubiceos.kotlin.alphaDerivs
import com.ricemath.cubiceos.kotlin.lnPhiAlpha
import com.ricemath.cubiceos.kotlin.lnPhiShift
import com.ricemath.cubiceos.kotlin.pressureAlpha
import com.ricemath.cubiceos.kotlin.pureADerivs
import com.ricemath.cubiceos.kotlin.pureB
import com.ricemath.cubiceos.kotlin.saturationPressure
import com.ricemath.cubiceos.kotlin.saturationTemperature
import com.ricemath.cubiceos.kotlin.saturationZ
import com.ricemath.cubiceos.kotlin.wilsonK
import com.ricemath.cubiceos.kotlin.wilsonLnK
import com.ricemath.cubiceos.kotlin.wilsonPressure
import com.ricemath.cubiceos.kotlin.zAlpha
import com.ricemath.cubiceos.kotlin.zPhase
import com.ricemath.cubiceos.kotlin.zRoots
import com.ricemath.cubiceos.kotlin.ptFlashStable
import java.lang.reflect.InvocationTargetException
import java.lang.reflect.Method
import java.lang.reflect.Modifier
import java.nio.file.Files
import java.nio.file.Path
import kotlin.math.abs
import kotlin.math.max
import kotlin.math.sqrt

private const val WRAPPER_DIR = "kotlin/src/main/kotlin/com/ricemath/cubiceos/kotlin"
private val WRAPPER: Class<*> = Class.forName("com.ricemath.cubiceos.kotlin.CubiceosKt")
private val hit = HashSet<String>()

private fun check(ok: Boolean, text: () -> String) {
    if (!ok) throw AssertionError(text())
}

private fun camel(snake: String): String {
    val parts = snake.split("_")
    return parts[0] + parts.drop(1).joinToString("") { it.replaceFirstChar(Char::uppercase) }
}

private fun readLines(path: String): List<String> = Files.readAllLines(Path.of(path))

/** Names of the C functions in the headers, read when the test runs. */
private fun headerFunctions(): List<String> {
    val names = ArrayList<String>()
    val declaration = Regex("(?m)^[A-Za-z_][\\w ]*?[ *](rm_cubiceos_\\w+)\\(")
    Files.list(Path.of("capi/include")).sorted().forEach { file ->
        if (file.toString().endsWith(".h")) {
            declaration.findAll(Files.readString(file)).forEach { names.add(it.groupValues[1]) }
        }
    }
    return names.distinct()
}

private class Wrapper(val name: String, val signature: String) {
    val f32: Boolean get() = name.endsWith("F32") || signature.contains("Float") || signature.contains("F32")
}

private fun wrapperFunctions(): List<Wrapper> {
    val text = Files.readString(Path.of("$WRAPPER_DIR/Cubiceos.kt"))
    val head = Regex("(?s)public fun (\\w+)\\((.*?)\\): ")
    return head.findAll(text).map { Wrapper(it.groupValues[1], it.groupValues[2]) }.toList()
}

private fun coverage() {
    val functions = headerFunctions()
    check(functions.isNotEmpty()) { "the headers list no function" }
    val reasons = HashMap<String, String>()
    for (line in readLines("kotlin/not-in-this-package.tsv")) {
        if (line.isBlank() || line.startsWith("#")) continue
        val cols = line.split("\t")
        check(cols.size == 2 && cols[1].isNotBlank()) { "bad line in not-in-this-package.tsv: $line" }
        reasons[cols[0]] = cols[1]
    }
    val wrappers = wrapperFunctions()
    var failures = 0
    for (fn in functions) {
        val uncertain = fn.endsWith("_u") && !fn.endsWith("_f32_u")
        val f32 = fn.endsWith("_f32") || fn.endsWith("_f32_u")
        val stem = if (uncertain) fn.dropLast(2) else fn
        val base = camel((if (f32) stem.replace("_f32", "") else stem).removePrefix("rm_cubiceos_"))
        val found = wrappers.any {
            (it.name == base || it.name == base + "F32") &&
                (if (uncertain) it.signature.contains("Measured") else (it.f32 == f32 || base == "version"))
        }
        if (!found && fn !in reasons) {
            System.err.println("no Kotlin call and no line in kotlin/not-in-this-package.tsv: $fn")
            failures++
        }
        if (found && fn in reasons) {
            System.err.println("has a Kotlin call but is listed as not available: $fn")
            failures++
        }
    }
    for (fn in reasons.keys) {
        if (fn !in functions) {
            System.err.println("not-in-this-package.tsv names a function that the headers do not have: $fn")
            failures++
        }
    }
    check(failures == 0) { "coverage: $failures faults" }
    println("coverage: ${functions.size} functions read from the headers, ${reasons.size} with a reason")
}

private fun errors() {
    val bad = component(-1.0, 4.599e6, 0.011)
    try {
        pureB(Family.PR, bad)
        throw AssertionError("a negative critical temperature was accepted")
    } catch (e: CubicEosException) {
        check(e.kind().name == "INVALID_INPUT") { "kind ${e.kind()}" }
        check(e.field() == "tc") { "field ${e.field()}" }
        check(e.reason().isNotEmpty()) { "no reason" }
    }
    try {
        measured(1.0, -1.0)
        throw AssertionError("a negative standard deviation was accepted")
    } catch (e: CubicEosException) {
        check(e.field() == "std_dev") { "field ${e.field()}" }
    }
    val unavailable = UncertainResult.unavailable("x", "no value here")
    try {
        unavailable.value()
        throw AssertionError("an unavailable result gave a value")
    } catch (e: CubicEosException) {
        check(e.kind().name == "NO_VALUE") { "kind ${e.kind()}" }
    }
    println("errors: rejected input gives a CubicEosException with kind, field and reason")
}

private fun page(readme: String) {
    val text = Files.readString(Path.of(readme))
    check(!text.contains("package: in preparation")) { "the page still says in preparation" }
    val table = text.substringAfter("<!-- kotlin-function-table:begin -->").substringBefore("<!-- kotlin-function-table:end -->")
    check(table.isNotBlank()) { "no function table" }
    val names = wrapperFunctions().map { it.name.removeSuffix("F32").removeSuffix("Propagate") }.toSet()
    for (name in names) {
        check(table.contains("| `$name` |")) { "the function table has no line for $name" }
    }
    for (word in listOf("## Install", "## Example", "## Errors", "## Uncertainty", "## Release notes")) {
        check(text.contains(word)) { "the page has no section $word" }
    }
    println("page: the table has a line for each of ${names.size} functions")
}

// ---- replay ----

private var vals = DoubleArray(0)
private var pos = 0

private fun next(): Double = vals[pos++]

private fun scalar(t: Class<*>): Any = if (t == Float::class.javaPrimitiveType) next().toFloat() else next()

private fun array(t: Class<*>, n: Int): Any =
    if (t == FloatArray::class.java) FloatArray(n) { next().toFloat() } else DoubleArray(n) { next() }

private fun comp(f32: Boolean): Any {
    val tc = next()
    val pc = next()
    val om = next()
    return if (f32) ComponentF32(tc.toFloat(), pc.toFloat(), om.toFloat()) else Component(tc, pc, om)
}

private fun decode(m: Method): Array<Any?> {
    val types = m.parameterTypes
    val out = arrayOfNulls<Any>(types.size)
    var n = 0
    if (types[0].isArray && types[0].componentType.isPrimitive) n = next().toInt()
    for ((i, t) in types.withIndex()) {
        val name = t.simpleName
        out[i] = when {
            t == Family::class.java -> Family.values()[next().toInt()]
            t == Phase::class.java -> Phase.values()[next().toInt()]
            name.startsWith("Component") && t.isArray -> {
                n = next().toInt()
                val arr = java.lang.reflect.Array.newInstance(t.componentType, n)
                for (k in 0 until n) java.lang.reflect.Array.set(arr, k, comp(name.contains("F32")))
                arr
            }
            name.startsWith("Component") -> comp(name.contains("F32"))
            name.startsWith("Mixture") -> {
                val f32 = name.contains("F32")
                val fam = Family.values()[next().toInt()]
                n = next().toInt()
                val cs = java.lang.reflect.Array.newInstance(if (f32) ComponentF32::class.java else Component::class.java, n)
                for (k in 0 until n) java.lang.reflect.Array.set(cs, k, comp(f32))
                val nk = next().toInt()
                val kij = array(if (f32) FloatArray::class.java else DoubleArray::class.java, nk)
                @Suppress("UNCHECKED_CAST")
                if (f32) MixtureF32(fam, cs as Array<ComponentF32>, kij as FloatArray)
                else com.ricemath.cubiceos.kotlin.Mixture(fam, cs as Array<Component>, kij as DoubleArray)
            }
            t.isArray -> array(t, n)
            else -> scalar(t)
        }
    }
    return out
}

private fun flat(r: Any, out: MutableList<Double>) {
    when {
        r is Double -> out.add(r)
        r is Float -> out.add(r.toDouble())
        r is Int -> out.add(r.toDouble())
        r is DoubleArray -> r.forEach { out.add(it) }
        r is FloatArray -> r.forEach { out.add(it.toDouble()) }
        r.javaClass.simpleName.startsWith("Roots") -> {
            out.add((r.javaClass.getMethod("count").invoke(r) as Int).toDouble())
            val z = ArrayList<Double>()
            flat(r.javaClass.getMethod("z").invoke(r), z)
            for (i in 0 until 3) out.add(if (i < z.size) z[i] else 0.0)
        }
        r.javaClass.simpleName.startsWith("Flash") -> {
            val c = r.javaClass
            out.add((c.getMethod("phase").invoke(r) as FlashPhase).ordinal.toDouble())
            for (f in listOf("v", "zLiquid", "zVapor", "iterations", "x", "y")) flat(c.getMethod(f).invoke(r), out)
        }
        r.javaClass.isRecord -> for (comp in r.javaClass.recordComponents) {
            if (comp.name != "k") flat(comp.accessor.invoke(r), out)
        }
        else -> throw AssertionError("unknown result ${r.javaClass}")
    }
}

private fun isF32(m: Method): Boolean =
    m.name.endsWith("F32") || m.parameterTypes.any { it.simpleName.contains("float") || it.simpleName.contains("F32") }

private fun find(name: String, f32: Boolean): Method =
    WRAPPER.declaredMethods.firstOrNull {
        Modifier.isPublic(it.modifiers) && !it.isSynthetic && (it.name == name || it.name == name + "F32") &&
            it.parameterTypes.none { p -> p == Measured::class.java } && isF32(it) == f32
    } ?: throw AssertionError("no method $name${if (f32) " (f32)" else ""}")

private fun parse(s: String): DoubleArray =
    if (s == "-") DoubleArray(0) else s.split(",").map { java.lang.Double.longBitsToDouble(java.lang.Long.parseUnsignedLong(it, 16)) }.toDoubleArray()

private fun decimals(s: String): DoubleArray = s.split(",").map { it.toDouble() }.toDoubleArray()

private fun stableValues(caseId: String, field: String): DoubleArray {
    for (line in readLines("tests/fixtures/cases.tsv")) {
        val f = line.split("\t")
        if (f.size == 3 && f[0] == caseId && f[1] == field) return if (f[2] == "-") DoubleArray(0) else decimals(f[2])
    }
    throw AssertionError("missing case $caseId $field")
}

private fun stableReplay() {
    val c = component(190.6, 4.6e6, 0.011)
    val example = ptFlashStable(mixture(Family.PR, arrayOf(c)), doubleArrayOf(1.0), 300.0, 1e5)
    check(example.phase().toString() == "SINGLE") { "page example" }
    var rows = 0
    for (line in readLines("tests/data/flash_stable.tsv")) {
        if (!line.startsWith("pt_flash_stable\t")) continue
        val f = line.split("\t")
        val tc = stableValues(f[2], "tc")
        val pc = stableValues(f[2], "pc")
        val omega = stableValues(f[2], "omega")
        val z = stableValues(f[2], "x")
        val kij = stableValues(f[2], "kij")
        val comps = Array(tc.size) { Component(tc[it], pc[it], omega[it]) }
        val comps32 = Array(tc.size) { ComponentF32(tc[it].toFloat(), pc[it].toFloat(), omega[it].toFloat()) }
        val family = Family.values()[f[1].toInt()]
        val t = f[3].toDouble()
        val p = f[4].toDouble()
        val single = f[5] == "32"
        val z32 = FloatArray(z.size) { z[it].toFloat() }
        val kij32 = FloatArray(kij.size) { kij[it].toFloat() }
        val got = ArrayList<Double>()
        if (single) {
            val r = ptFlashStable(MixtureF32(family, comps32, kij32), z32, t.toFloat(), p.toFloat())
            flat(floatArrayOf(r.v(), r.zLiquid(), r.zVapor()), got)
            flat(r.x(), got)
            flat(r.y(), got)
        } else {
            val r = ptFlashStable(mixture(family, comps, kij), z, t, p)
            flat(doubleArrayOf(r.v(), r.zLiquid(), r.zVapor()), got)
            flat(r.x(), got)
            flat(r.y(), got)
        }
        for (col in intArrayOf(7, 8)) {
            val expected = decimals(f[col])
            check(got.size == expected.size) { line }
            val ulp = if (single) Math.ulp(1.0f).toDouble() else Math.ulp(1.0)
            for (i in expected.indices) {
                val tolerance = f[6].toDouble() * ulp * abs(expected[i])
                check(abs(got[i] - expected[i]) <= tolerance) { "$line column $i" }
            }
        }
        try {
            if (single) ptFlashStable(MixtureF32(family, comps32, kij32), z32, 0f, p.toFloat())
            else ptFlashStable(mixture(family, comps, kij), z, 0.0, p)
            throw AssertionError("invalid temperature accepted")
        } catch (e: CubicEosException) {
            check(e.field() == "t") { e.toString() }
        }
        rows++
    }
    check(rows > 0) { "no stable-flash references" }
    hit.add("ptFlashStable")
    println("stable flash: $rows reference rows agree in both routes")
}

private fun plainReplay(fixtures: String, libRs: String) {
    val lib = Files.readString(Path.of(libRs))
    val block = Regex("(?s)FUNCTION_NAMES: \\[&CStr; \\d+\\] = \\[(.*?)\\];").find(lib) ?: throw AssertionError("function names not found")
    val names = Regex("c\"(\\w+)\"").findAll(block.groupValues[1]).map { camel(it.groupValues[1]) }.toList()
    var rows = 0
    var errs = 0
    var bad = 0
    var declared = -1L
    for (line in readLines(fixtures)) {
        if (line.startsWith("END ")) declared = line.substring(4).trim().toLong()
        if (!line.startsWith("R\t")) continue
        val f = line.split("\t")
        val f32 = f[1] == "f32"
        val m = find(names[f[2].toInt()], f32)
        val tol = if (f32) 1e-6 else 1e-12
        vals = parse(f[4])
        pos = 0
        val want = parse(f[5])
        val status = f[6].toInt()
        rows++
        hit.add(names[f[2].toInt()])
        try {
            val r = m.invoke(null, *decode(m))
            if (status != 0) {
                System.err.println("${f[3]}: expected an error, got a result")
                bad++
                continue
            }
            val got = ArrayList<Double>()
            if (r != null) flat(r, got)
            var ok = got.size == want.size
            var i = 0
            while (ok && i < want.size) {
                val g = got[i]
                ok = (g.isNaN() && want[i].isNaN()) || abs(g - want[i]) <= tol * max(1.0, abs(want[i]))
                i++
            }
            if (!ok) {
                System.err.println("${f[3]} ${m.name}: got $got want ${want.toList()}")
                bad++
            }
        } catch (e: InvocationTargetException) {
            val cause = e.cause
            if (cause is CubicEosException && status != 0) {
                errs++
                if (cause.kind().ordinal + 1 != (status and 255)) {
                    System.err.println("${f[3]}: kind ${cause.kind()} for status $status")
                    bad++
                }
            } else {
                System.err.println("${f[3]} ${m.name}: $cause")
                bad++
            }
        }
    }
    check(rows != 0 && declared == rows.toLong() && bad == 0) { "replay: rows $rows declared $declared bad $bad" }
    println("replay: $rows rows agree ($errs rejected as in the fixtures)")
}

private fun close(a: Double, b: Double, rel: Double): Boolean = abs(a - b) <= rel * max(abs(a), abs(b)) + 1e-300

private fun numbers(text: String): DoubleArray = decimals(text)

private fun pick(name: String, output: String, rs: Array<UncertainResult>, value: Double): UncertainResult? {
    if (name == "z_roots") {
        var best: UncertainResult? = null
        for (r in rs) {
            if (r.isAvailable && (best == null || abs(r.value() - value) < abs(best.value() - value))) best = r
        }
        return best
    }
    val index = when (output) {
        "z_v", "d1", "z" -> if (rs.size > 1) 1 else 0
        "d2" -> 2
        else -> 0
    }
    return rs[index]
}

private fun call(name: String, fam: Family, form: String, ph: Phase?, m: Array<Measured>): Array<UncertainResult> {
    var code = 0
    var f1 = 0.0
    var f2 = 0.0
    var f3 = 0.0
    if (form.startsWith("twu") || form.startsWith("mc")) {
        code = if (form.startsWith("twu")) 1 else 2
        val c = numbers(form.substring(form.indexOf(':') + 1))
        f1 = c[0]
        f2 = c[1]
        f3 = c[2]
    }
    hit.add(camel(name))
    return when (name) {
        "pure_b" -> arrayOf(pureB(fam, m[0], m[1], m[2]))
        "wilson_k" -> arrayOf(wilsonK(m[0], m[1], m[2], m[3], m[4]))
        "wilson_ln_k" -> arrayOf(wilsonLnK(m[0], m[1], m[2], m[3], m[4]))
        "wilson_pressure" -> arrayOf(wilsonPressure(m[0], m[1], m[2], m[3]))
        "ln_phi_shift" -> arrayOf(lnPhiShift(m[0], m[1], m[2]))
        "z_roots" -> zRoots(fam, m[0], m[1])
        "z_phase" -> arrayOf(zPhase(fam, m[0], m[1], ph!!))
        "alpha_derivs" -> alphaDerivs(code, f1, f2, f3, m[0], m[1])
        "pure_a_derivs" -> pureADerivs(fam, code, f1, f2, f3, m[0], m[1], m[2], m[3])
        "pressure_alpha" -> arrayOf(pressureAlpha(fam, code, f1, f2, f3, m[0], m[1], m[2], m[3], m[4]))
        "z_alpha" -> arrayOf(zAlpha(fam, code, f1, f2, f3, m[0], m[1], m[2], m[3], m[4], ph!!))
        "ln_phi_alpha" -> lnPhiAlpha(fam, code, f1, f2, f3, m[0], m[1], m[2], m[3], m[4], ph!!)
        "saturation_pressure" -> arrayOf(saturationPressure(fam, m[0], m[1], m[2], m[3]))
        "saturation_temperature" -> arrayOf(saturationTemperature(fam, m[0], m[1], m[2], m[3]))
        "saturation_z" -> saturationZ(fam, m[0], m[1], m[2], m[3])
        else -> throw AssertionError("unknown function $name")
    }
}

private fun uncertainReplay(path: String) {
    var count = 0
    for (line in readLines(path)) {
        if (line.startsWith("#") || line.startsWith("function")) continue
        val row = line.split("\t")
        val name = row[0]
        val fam = Family.values()[row[1].toInt()]
        val ph = if (row[3] == "-") null else Phase.values()[row[3].toInt()]
        val xs = numbers(row[4])
        val value = row[6].toDouble()
        val grad = numbers(row[7])
        val sd = DoubleArray(xs.size) { abs(xs[it]) * 1e-6 + 1e-12 }
        val m = Array(xs.size) { measured(xs[it], sd[it]) }
        val id = "$name ${row[1]} ${row[2]} ${row[3]} ${row[4]} ${row[5]}"
        val r = pick(name, row[5], call(name, fam, row[2], ph, m), value)
        check(r != null && r.isAvailable) { "unavailable: $id" }
        check(close(r!!.value(), value, 1e-9)) { "value ${r.value()} vs $value for $id" }
        val g = r.gradient()
        var variance = 0.0
        for (i in grad.indices) {
            val have = if (i < g.size) g[i] else 0.0
            val tol = 1e-6 * max(abs(grad[i]), abs(value) / max(abs(xs[i]), 1e-300)) + 1e-14
            check(abs(have - grad[i]) <= tol) { "gradient $i: $have vs ${grad[i]} for $id" }
            variance += grad[i] * grad[i] * sd[i] * sd[i]
        }
        val want = sqrt(variance)
        check(abs(r.stdDev() - want) <= 1e-5 * want + 1e-14) { "stdDev ${r.stdDev()} vs $want for $id" }
        count++
    }
    check(count >= 380) { "only $count rows replayed" }
    println("replay: $count uncertain rows agree")
}

private fun replay(args: Array<String>) {
    stableReplay()
    plainReplay(args[1], args[2])
    uncertainReplay(args[3])
    for (w in wrapperFunctions().map { it.name.removeSuffix("F32").removeSuffix("Propagate") }.toSortedSet()) {
        if (w !in hit) println("no replay data: $w (the fixtures and the uncertain table have no row for it)")
    }
}

fun main(args: Array<String>) {
    when (args.firstOrNull()) {
        "coverage" -> coverage()
        "replay" -> replay(args)
        "errors" -> errors()
        "page" -> page(args[1])
        else -> throw IllegalArgumentException("test name: coverage, replay, errors or page")
    }
}
