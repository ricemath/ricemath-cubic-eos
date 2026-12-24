import com.ricemath.cubiceos.Cubiceos;
import com.ricemath.cubiceos.Family;
import com.ricemath.cubiceos.Measured;
import com.ricemath.cubiceos.UncertainResult;

public final class UncertaintyExample {
    private UncertaintyExample() {}

    public static void main(String[] args) {
        Cubiceos.Component methane = new Cubiceos.Component(190.56, 4.599e6, 0.011);
        double plain = Cubiceos.pureA(Family.PR, methane, 250.0);
        UncertainResult measured = Cubiceos.pureA(Family.PR, new Measured(190.56, 0.05), new Measured(4.599e6, 5.0e3),
                new Measured(0.011, 0.002), new Measured(250.0, 0.1));
        System.out.printf("plain a: %.5f%n", plain);
        System.out.printf("measured a: %.5f +- %.5f%n", measured.value(), measured.stdDev());
        System.out.printf("same value: %b, inputs in gradient: %d%n", plain == measured.value(), measured.gradient().length);
    }
}
