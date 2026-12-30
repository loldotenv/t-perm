import java.nio.file.Files;
import java.nio.file.Path;
import java.util.HashSet;
import java.util.List;
import java.util.Map;
import java.util.Set;
import org.worldcubeassociation.tnoodle.scrambles.AlgorithmBuilder;
import org.worldcubeassociation.tnoodle.scrambles.Puzzle;
import org.worldcubeassociation.tnoodle.scrambles.PuzzleRegistry;

public class Judge {
    private static final Map<String, String> NAMES = Map.ofEntries(
        Map.entry("222", "TWO"), Map.entry("333", "THREE"), Map.entry("333oh", "THREE"), Map.entry("444", "FOUR"),
        Map.entry("555", "FIVE"), Map.entry("666", "SIX"), Map.entry("777", "SEVEN"), Map.entry("clock", "CLOCK"),
        Map.entry("minx", "MEGA"), Map.entry("pyram", "PYRA"), Map.entry("skewb", "SKEWB"), Map.entry("sq1", "SQ1"),
        Map.entry("fto", "FTO"), Map.entry("333bf", "THREE_NI"), Map.entry("444bf", "FOUR_NI"), Map.entry("555bf", "FIVE_NI"));

    public static void main(String[] args) throws Exception {
        String event = args[0];
        Puzzle puzzle = PuzzleRegistry.valueOf(NAMES.get(event)).getScrambler();
        int least = puzzle.getWcaMinScrambleDistance();
        boolean blind = event.endsWith("bf");
        boolean counted = !blind && !event.equals("clock") && !event.equals("minx");
        List<String> lines = Files.readAllLines(Path.of(args[1]));
        Set<Object> states = new HashSet<>();
        for (String line : lines) {
            String text = line.replace("\\n", "\n");
            if (event.equals("sq1")) {
                text = text.replaceAll("/ *", " / ").trim();
            }
            Puzzle.PuzzleState state = puzzle.getSolvedState().applyAlgorithm(text);
            states.add(state.getNormalized());
            if (!blind && state.solveIn(least - 1) != null) {
                throw new IllegalStateException(event + " is closer than " + least + " moves: " + text);
            }
            if (counted) {
                AlgorithmBuilder merged = new AlgorithmBuilder(puzzle, AlgorithmBuilder.MergingMode.CANONICALIZE_MOVES);
                merged.appendAlgorithm(text);
                if (merged.toString().split("\\s+").length != text.split("\\s+").length) {
                    throw new IllegalStateException(event + " has moves to merge: " + text);
                }
            }
        }
        System.out.println(event + ": " + lines.size() + " scrambles accepted, " + states.size() + " different states");
    }
}
