import java.security.SecureRandom;
import java.util.Locale;
import org.worldcubeassociation.tnoodle.scrambles.Puzzle;
import org.worldcubeassociation.tnoodle.scrambles.PuzzleRegistry;

public class Tnoodle {
    public static void main(String[] args) {
        String event = args[0];
        String name = switch (event) {
            case "222" -> "TWO";
            case "333" -> "THREE";
            case "444" -> "FOUR";
            case "555" -> "FIVE";
            case "666" -> "SIX";
            case "777" -> "SEVEN";
            case "clock" -> "CLOCK";
            case "minx" -> "MEGA";
            case "pyram" -> "PYRA";
            case "skewb" -> "SKEWB";
            case "sq1" -> "SQ1";
            case "fto" -> "FTO";
            default -> throw new IllegalArgumentException(event);
        };
        int count = Integer.parseInt(args[1]);
        double limit = Double.parseDouble(args[2]);
        long opened = System.nanoTime();
        Puzzle puzzle = PuzzleRegistry.valueOf(name).getScrambler();
        SecureRandom random = new SecureRandom();
        String sample = puzzle.generateWcaScramble(random);
        double first = since(opened);
        int made = 0;
        double turns = 0;
        double slowest = 0;
        long started = System.nanoTime();
        while (made < count && since(started) < limit) {
            long before = System.nanoTime();
            String text = puzzle.generateWcaScramble(random).trim();
            slowest = Math.max(slowest, since(before));
            turns += event.equals("sq1") ? text.split("/", -1).length - 1 : text.split("\\s+").length;
            made++;
        }
        double each = since(started) / made;
        System.out.printf(
            Locale.ROOT,
            "{\"library\":\"tnoodle\",\"event\":\"%s\",\"first\":%f,\"each\":%f,\"slowest\":%f,\"made\":%d,\"turns\":%f,\"sample\":\"%s\"}%n",
            event, first, each, slowest, made, turns / made, sample.replace("\n", "\\n"));
    }

    private static double since(long start) {
        return (System.nanoTime() - start) / 1e6;
    }
}
