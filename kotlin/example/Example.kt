import com.ricemath.cubiceos.kotlin.CubicEosException
import com.ricemath.cubiceos.kotlin.Family
import com.ricemath.cubiceos.kotlin.component
import com.ricemath.cubiceos.kotlin.measured
import com.ricemath.cubiceos.kotlin.mixture
import com.ricemath.cubiceos.kotlin.pureA
import com.ricemath.cubiceos.kotlin.pureB
import com.ricemath.cubiceos.kotlin.ptFlash

fun main() {
    val methane = component(tc = 190.56, pc = 4.599e6, omega = 0.011)
    val ethane = component(tc = 305.32, pc = 4.872e6, omega = 0.099)
    val mix = mixture(Family.PR, arrayOf(methane, ethane))
    val flash = ptFlash(mix, doubleArrayOf(0.5, 0.5), t = 250.0, p = 2.0e6)
    println("phase ${flash.phase()}, vapor fraction ${"%.4f".format(flash.v())}")
    println("liquid x = ${flash.x().joinToString(" ") { "%.4f".format(it) }}")
    println("vapor  y = ${flash.y().joinToString(" ") { "%.4f".format(it) }}")
    println("pure a of methane at 250 K: ${"%.5f".format(pureA(Family.PR, methane, 250.0))} Pa m^6/mol^2")
    val a = pureA(
        Family.PR,
        tc = measured(190.56, 0.05),
        pc = measured(4.599e6, 5.0e3),
        omega = measured(0.011, 0.002),
        t = measured(250.0, 0.1),
    )
    println("measured a: ${"%.5f".format(a.value())} +- ${"%.5f".format(a.stdDev())}, warnings ${a.warnings()}")
    try {
        pureB(Family.PR, component(tc = -1.0, pc = 4.599e6, omega = 0.011))
    } catch (e: CubicEosException) {
        println("kind ${e.kind()}, argument ${e.argumentPosition()}, field ${e.field()}")
        println("reason: ${e.reason()}")
    }
}
