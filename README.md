# cubesheet-scrambler

Scrambles for every WCA puzzle and Face Turning Octahedron, written in Rust from the [WCA Regulations](https://www.worldcubeassociation.org/regulations/#4b3). It runs as a Rust library, on the command line, and in the browser as a 117 KB (compressed) WebAssembly file. It makes the scrambles of the [CubeSheet timer](https://cubesheet.vercel.app/timer).

- **Random state:** every state is equally likely wherever the Regulations ask for it
- **No tables to download:** the first 3x3x3 scramble is ready in about 105 ms and the first 4x4x4 in about 280 ms, tables included
- **Checked against TNoodle:** the official library accepts the scrambles of every event

This is not the official WCA scramble program and is not connected with the WCA. Competitions must use [TNoodle](https://www.worldcubeassociation.org/regulations/scrambles/).

## Use it

### Command line

```sh
cargo run --release -- 444 5
```

### Rust

```rust
use cubesheet_scrambler::{Event, Scrambler, System};

let mut scrambler = Scrambler::new();
println!("{}", scrambler.scramble(Event::Four, &mut System));
```

`System` takes random numbers from the operating system. `Seeded(7)` always gives the same scrambles, for tests. Keep the `Scrambler`: it holds the tables, which are built the first time an event is asked for.

### JavaScript

The `js` directory works in Node and in the browser. It includes the compiled `.wasm` file, so Rust is not needed.

```js
import { createScrambler } from "./js/index.js";

const scramble = await createScrambler();
scramble("444");
```

In a page, run it in a Web Worker: a 4x4x4 scramble can take a few hundred milliseconds.

Pass `{ large: true }` for [larger tables](#large-tables).

### Events

`333` `222` `444` `555` `666` `777` `333bf` `333oh` `clock` `minx` `pyram` `skewb` `sq1` `444bf` `555bf` `fto`

For 3x3x3 with feet, fewest moves or multi-blind, use `333` or `333bf`. The extra rules for fewest moves are not applied.

## Speed

| First scramble, ms | This | cubingcenter | csTimer | cube-kit | cubing.js | TNoodle |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 2x2x2 | 17 | 100 | 54 | 231 | 127 | 126 |
| 3x3x3 | 105 | 90 | 153 | 327 | 248 | 440 |
| 4x4x4 | 279 | 383 | 1998 | 907 | 2730 | 1648 |
| 5x5x5 | 9.5 | 79 | 33 | 43 | 157 | 186 |
| 6x6x6 | 9.3 | 73 | 32 | 43 | 212 | 263 |
| 7x7x7 | 9.1 | 80 | 34 | 44 | 274 | 390 |
| Clock | 9.0 | 80 | 39 | 48 | 150 | 69 |
| Megaminx | 8.6 | 84 | 32 | 43 | 112 | 74 |
| Pyraminx | 21 | 96 | 59 | 88 | 125 | 90 |
| Skewb | 21 | 114 | 59 | 63 | 107 | 83 |
| Square-1 | 144 | 110 | 113 | 352 | 641 | 122 |
| FTO | 179 | 207 | 762 | 3434 | 1199 | 2906 |

| Each one after it, ms | This | cubingcenter | csTimer | cube-kit | cubing.js | TNoodle |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 2x2x2 | 0.24 | 0.03 | 0.60 | 0.79 | 2.1 | 14 |
| 3x3x3 | 2.2 | 1.5 | 4.7 | 11 | 25 | 209 |
| 4x4x4 | 80 | 78 | 266 | 212 | 366 | 409 |
| 5x5x5 | 0.04 | 0.05 | 0.03 | 0.19 | 4.0 | 74 |
| 6x6x6 | 0.04 | 0.06 | 0.04 | 0.26 | 7.1 | 143 |
| 7x7x7 | 0.04 | 0.05 | 0.04 | 0.33 | 12 | 269 |
| Clock | 0.01 | 0.02 | 0.01 | 0.10 | 0.76 | 0.74 |
| Megaminx | 0.03 | 0.02 | 0.02 | 0.18 | 1.8 | 3.0 |
| Pyraminx | 0.06 | 0.02 | 0.70 | 0.38 | 11 | 0.31 |
| Skewb | 0.14 | 0.05 | 0.42 | 3.0 | 0.76 | 0.35 |
| Square-1 | 1.7 | 0.66 | 12 | 12 | 308 | 7.5 |
| FTO | 9.8 | 7.6 | 278 | 2294 | 727 | 149 |

| Moves | This | cubingcenter | csTimer | cube-kit | cubing.js | TNoodle |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 2x2x2 | 11.0 | 11.0 | 9.2 | 11.0 | 11.0 | 11.0 |
| 3x3x3 | 20.5 | 20.3 | 20.1 | 20.2 | 20.5 | 18.7 |
| 4x4x4 | 45.7 | 44.1 | 44.8 | 46.4 | 45.4 | 44.0 |
| 5x5x5 | 60.0 | 60.0 | 60.0 | 60.0 | 60.0 | 60.0 |
| 6x6x6 | 80.0 | 80.0 | 80.0 | 80.0 | 80.0 | 80.0 |
| 7x7x7 | 100.0 | 100.0 | 100.0 | 100.0 | 100.0 | 100.0 |
| Clock | 15.0 | 15.0 | 15.0 | 15.0 | 15.0 | 15.0 |
| Megaminx | 77.0 | 77.0 | 77.0 | 77.0 | 77.0 | 77.0 |
| Pyraminx | 13.7 | 10.5 | 10.9 | 13.7 | 11.2 | 13.6 |
| Skewb | 11.0 | 11.0 | 8.6 | 11.0 | 11.0 | 11.0 |
| Square-1 | 12.0 | 10.9 | 11.7 | 11.5 | 11.8 | 11.7 |
| FTO | 28.1 | 26.2 | 27.3 | 31.8 | 27.3 | 28.1 |

- **@cubingcenter/scrambler**, also Rust, is ahead on most of the later scrambles because it ships finished tables: its npm package is 33 MB. This one downloads 117 KB.
- **TNoodle** searches at least 200 ms for every 3x3x3 scramble on purpose, and finds shorter ones.
- **Moves** are counted in turns, for Square-1 in slices. This scrambler and TNoodle write exactly 11 turns for 2x2x2 and Skewb, others may write fewer.

### Large tables

Tables are built when they are first needed and never downloaded. `Scrambler::with_large_tables()`, `--large` on the command line or `{ large: true }` in JavaScript builds larger ones. This pays off for thousands of scrambles in one go, not for a timer:

| | Normal | Large |
| --- | ---: | ---: |
| 3x3x3, each | 2.2 ms | 1.3 ms, building included |
| 3x3x3, extra time during the second scramble | 0.1 s | 1.8 s |
| 3x3x3, memory | 17 MB | 79 MB |
| Square-1, each | 1.7 ms | 0.6 ms |
| Square-1, first | 0.14 s | 0.71 s |
| Square-1, memory | 12 MB | 31 MB |

The other events stay the same. For 4x4x4, tables with 170 MB of memory and 7 s to build saved only 15%, so they were left out.

### How it was measured

Measured on 2026-12-30 with Node 22.24 and Java 21 on a shared cloud computer (4 cores, Intel Xeon 2.1 GHz). Read differences under a fifth as equal. Each cell is the median of at least 3 fresh processes, 17 for the first 3x3x3, 4x4x4 and FTO scramble of the two fastest libraries. "First" includes loading the library and building its tables. "Each one after it" is the average over up to 300 scrambles or 2 seconds (up to 5,000 for large tables). Versions: @cubingcenter/scrambler 2.5.0, cstimer_module 0.1.5, @xkalfdev/cube-kit 0.5.0, cubing 0.66.1, TNoodle lib-scrambles 0.20.2.

To repeat it: `./fetch-tnoodle.sh`, `npm install` in `bench`, `javac -cp "lib/*" Tnoodle.java`, then `./bench.sh > runs.jsonl` and `node table.js runs.jsonl`. The runs behind these tables are in `bench/results.jsonl`.

## Develop

```sh
cargo test --release
./build.sh
./verify/verify.sh
```

`build.sh` compiles `js/scrambler.wasm`, which is committed; CI fails if it does not match the source. `verify.sh` needs Java 17 or later. [How it works](docs/how-it-works.md) explains the solvers.

## Credits and licence

[MIT](LICENSE).

The methods are not new: the two-phase method for 3x3x3 is Herbert Kociemba's, and phase-by-phase reduction of 4x4x4 and FTO is known from the solvers of Shuang Chen (cs0x7f) and others. TNoodle and csTimer are under the GPL. They were studied for their rules and methods and used for comparison. No code was copied from them, and neither is part of this repository: `fetch-tnoodle.sh` and `npm install` download them for the checks and the benchmark only.
