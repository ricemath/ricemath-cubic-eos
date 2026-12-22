import com.ricemath.cubiceos.Cubiceos;
import com.ricemath.cubiceos.CubicEosException;
import com.ricemath.cubiceos.Family;

public final class Example {
    private Example() {}

    public static void main(String[] args) {
        Cubiceos.Component methane = new Cubiceos.Component(190.56, 4.599e6, 0.011);
        Cubiceos.Component ethane = new Cubiceos.Component(305.32, 4.872e6, 0.099);
        Cubiceos.Mixture mixture = new Cubiceos.Mixture(Family.PR, new Cubiceos.Component[] {methane, ethane}, null);
        double[] feed = {0.5, 0.5};
        Cubiceos.Flash flash = Cubiceos.ptFlash(mixture, feed, 250.0, 2.0e6);
        System.out.printf("phase %s, vapor fraction %.4f%n", flash.phase(), flash.v());
        System.out.printf("liquid x = %.4f %.4f%n", flash.x()[0], flash.x()[1]);
        System.out.printf("vapor  y = %.4f %.4f%n", flash.y()[0], flash.y()[1]);
        System.out.printf("pure a of methane at 250 K: %.5f Pa m^6/mol^2%n", Cubiceos.pureA(Family.PR, methane, 250.0));
        try {
            Cubiceos.pureB(Family.PR, new Cubiceos.Component(-1.0, 4.599e6, 0.011));
        } catch (CubicEosException e) {
            System.out.println("kind " + e.kind() + ", argument " + e.argumentPosition() + ", field " + e.field());
            System.out.println("reason: " + e.reason());
        }
    }
}
