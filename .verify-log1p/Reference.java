import java.io.*;
import java.util.Random;
class Reference {
    static final DataOutputStream out = new DataOutputStream(new BufferedOutputStream(System.out));
    static void check(double x) throws IOException {
        out.writeLong(Double.doubleToRawLongBits(x));
        out.writeBoolean(x > -1.0 || Double.isNaN(x));
        out.writeLong(Double.doubleToRawLongBits(StrictMath.log1p(x)));
    }
    public static void main(String[] args) throws IOException {
        for (double x : new double[] {Double.NEGATIVE_INFINITY,-2,-1.0000000000000002,-1,
            -0.9999999999999999,-0.5,-1e-20,-Double.MIN_VALUE,-0.0,0.0,Double.MIN_VALUE,
            1e-20,0.2,0.6,0.670311110015402,1,1.6,1.7,2,9,13,Double.MAX_VALUE,
            Double.POSITIVE_INFINITY,Double.NaN,-Double.longBitsToDouble(0x7ff8000000000000L)}) check(x);
        for (int i=-16383; i<=49152; i++) check(i/16384.0);
        Random r = new Random(7966);
        for (int i=0; i<500000; i++) {
            check(Double.longBitsToDouble(r.nextLong()));
            check(2*r.nextDouble()-1);
            check(100*r.nextDouble());
            check(-1 + Math.scalb(1+r.nextDouble(), -1-r.nextInt(53)));
        }
        for (long cutoff: new long[]{0x3c900000L,0x3e200000L,0x3fda827aL,0xbfd2bec4L,
                0x43400000L,0x3ff00000L,0xbff00000L,0x00100000L,0x7ff00000L}) {
            for(int i=-64;i<=64;i++) check(Double.longBitsToDouble((cutoff<<32)+i));
        }
        for (int i=-53; i<1024; i++) {
            for (long hi: new long[]{0x00000,0x00001,0x6a09e,0xffffc,0xffffd,0xfffff}) {
                long bits=((long)(i+1023) << 52) + (hi << 32);
                for (int j=-5; j<=5; j++) check(Double.longBitsToDouble(bits+j)-1.0);
            }
        }
        out.flush();
    }
}
