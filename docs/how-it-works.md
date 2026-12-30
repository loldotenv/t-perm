# How it works

[WCA Regulation 4b3](https://www.worldcubeassociation.org/regulations/#4b3) asks for a random state, every state equally likely, that needs at least 2 moves to solve: 4 for 2x2x2, 6 for Pyraminx, 7 for Skewb and 11 for Square-1. 5x5x5, 6x6x6, 7x7x7 and Megaminx use random moves instead. Face Turning Octahedron (FTO) is not in the Regulations, so it follows TNoodle, the official scramble program.

## State first

The pieces are shuffled with random numbers from the operating system or the browser. A state that is too close to solved is drawn again. The state is then solved, and the scramble is the solution backwards. Drawing the state first makes every state equally likely, however the solver works.

## The solvers

- **3x3x3** uses the well-known two-phase method: first into the group of half turns and free U and D turns, then to solved. It stops at the first solution of 21 turns or fewer, because speed matters more here than length.
- **4x4x4** is reduced to a 3x3x3. One pair of opposite centres goes to its axis, the other centres are sorted while each pair of wings is split over two kinds of places, and a depth-first search joins the wings. The 3x3x3 solver finishes it.
- **2x2x2, Pyraminx and Skewb** are small enough for exact tables of two halves of the puzzle, built in a few milliseconds. Every scramble has exactly 11 turns (plus the tips of Pyraminx), so its length says nothing about the state. TNoodle does the same.
- **Square-1** goes to the square shape first, with the parity put right on the way, and then sorts the pieces. The search for the square shape stops after a number of steps and tries the next length: without that limit, about 1 state in 7,000 took over a second.
- **FTO** is solved in three phases, each inside a smaller group of turns.
- **5x5x5 to 7x7x7, Megaminx and Clock** are drawn turn by turn: 60, 80 and 100 turns, 7 lines, 14 dials.
- **Blindfolded** scrambles end with a random orientation, written as TNoodle writes it.

## Near tables

A search is fast when it knows early that a branch leads nowhere. The usual answer is a table with the distance of every position. For joining the wings of a 4x4x4 that is 31 million entries: a large download, or a second or more to build.

Most of the search happens a few turns before the end, so this scrambler stores only the positions near the end and treats every other one as "further away". `Slots` in `src/tables.rs` keeps them in 16-bit slots, with 12 bits to tell positions apart. Two positions can share a slot. That can only make the search a little longer or skip a solution. It can never give a wrong scramble.

The first 3x3x3 or 4x4x4 scramble uses a smaller table, so that it appears sooner. The larger one is built during the second scramble, which is therefore slower than the rest.

### Why the tables are not downloaded

Building the first tables takes 0.05 to 0.15 s. A file with the same tables would be 2 to 4 MB per event after compression, which takes longer than that on most connections, and 7 to 12 MB with the tables of the second scramble. Larger tables were tried up to 170 MB: once they are built, 3x3x3 becomes about twice as fast, Square-1 two to three times, and 4x4x4 only 15%, because most of its time goes to choosing how to start. FTO needed only one more turn in the memory it already had to go from 15 to 10 ms.

## Checks

- `cargo test` covers the turns, the drawn states and their spread, the tables and the WCA distances. While it runs, the scrambler also replays each 3x3x3 and 4x4x4 scramble on its model and stops if it does not reach the drawn state.
- `verify/verify.sh` hands 200 scrambles of every event to the TNoodle library. It accepts each one, finds none too close to solved and, for the events that are not blindfolded, Clock or Megaminx, no turns that it would merge.
- During development, 300 to 500 states drawn by TNoodle for each random-state puzzle except Clock were scrambled here and compared in TNoodle's own model. All were equal. The spread of the drawn states was compared as well, with no difference found. Those scripts are not in this repository.
