# cubesheet-scrambler

Scrambles for every WCA puzzle and Face Turning Octahedron, written in Rust from the [WCA Regulations](https://www.worldcubeassociation.org/regulations/#4b3). It runs as a Rust library, on the command line, and in the browser as a 117 KB (compressed) WebAssembly file. It makes the scrambles of the [CubeSheet timer](https://cubesheet.vercel.app/timer).

- **Random state:** every state is equally likely wherever the Regulations ask for it
- **No tables to download:** the first 3x3x3 scramble is ready in about 0.1 s and the first 4x4x4 in about 0.3 s, tables included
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
| 2x2x2 | 19 | 100 | 53 | 201 | 115 | 120 |
| 3x3x3 | 110 | 96 | 107 | 316 | 227 | 445 |
| 4x4x4 | 317 | 418 | 1590 | 776 | 2628 | 1592 |
| 5x5x5 | 9.1 | 71 | 31 | 41 | 143 | 172 |
| 6x6x6 | 9.1 | 73 | 32 | 45 | 204 | 276 |
| 7x7x7 | 9.0 | 70 | 32 | 42 | 268 | 349 |
| Clock | 9.6 | 69 | 31 | 41 | 140 | 54 |
| Megaminx | 9.0 | 71 | 32 | 45 | 107 | 63 |
| Pyraminx | 22 | 93 | 51 | 79 | 124 | 89 |
| Skewb | 20 | 105 | 55 | 67 | 104 | 74 |
| Square-1 | 145 | 102 | 142 | 347 | 2411 | 114 |
| FTO | 181 | 222 | 765 | 3697 | 912 | 2171 |

| Each one after it, ms | This | cubingcenter | csTimer | cube-kit | cubing.js | TNoodle |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 2x2x2 | 0.25 | 0.03 | 0.57 | 0.73 | 2.0 | 12 |
| 3x3x3 | 2.3 | 1.4 | 4.0 | 10 | 23 | 208 |
| 4x4x4 | 80 | 68 | 223 | 191 | 376 | 187 |
| 5x5x5 | 0.03 | 0.04 | 0.03 | 0.18 | 3.6 | 72 |
| 6x6x6 | 0.04 | 0.05 | 0.04 | 0.25 | 6.8 | 137 |
| 7x7x7 | 0.05 | 0.05 | 0.04 | 0.30 | 12 | 249 |
| Clock | 0.02 | 0.02 | 0.01 | 0.09 | 0.63 | 0.61 |
| Megaminx | 0.03 | 0.03 | 0.02 | 0.16 | 1.5 | 2.9 |
| Pyraminx | 0.07 | 0.02 | 0.75 | 0.39 | 13 | 0.33 |
| Skewb | 0.15 | 0.03 | 0.44 | 3.0 | 0.76 | 0.34 |
| Square-1 | 1.0 | 0.54 | 12 | 8.4 | 244 | 7.6 |
| FTO | 9.8 | 7.6 | 832 | 1011 | 685 | 126 |

| Moves | This | cubingcenter | csTimer | cube-kit | cubing.js | TNoodle |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 2x2x2 | 11.0 | 11.0 | 9.2 | 11.0 | 11.0 | 11.0 |
| 3x3x3 | 20.5 | 20.4 | 20.1 | 20.2 | 20.5 | 18.7 |
| 4x4x4 | 45.4 | 44.3 | 45.0 | 46.8 | 45.2 | 43.7 |
| 5x5x5 | 60.0 | 60.0 | 60.0 | 60.0 | 60.0 | 60.0 |
| 6x6x6 | 80.0 | 80.0 | 80.0 | 80.0 | 80.0 | 80.0 |
| 7x7x7 | 100.0 | 100.0 | 100.0 | 100.0 | 100.0 | 100.0 |
| Clock | 15.0 | 15.0 | 15.0 | 15.0 | 15.0 | 15.0 |
| Megaminx | 77.0 | 77.0 | 77.0 | 77.0 | 77.0 | 77.0 |
| Pyraminx | 13.7 | 10.4 | 10.9 | 13.7 | 11.3 | 13.6 |
| Skewb | 11.0 | 11.0 | 8.6 | 11.0 | 11.0 | 11.0 |
| Square-1 | 12.0 | 10.9 | 11.8 | 11.4 | 12.1 | 11.7 |
| FTO | 28.0 | 26.2 | 27.1 | 31.6 | 27.7 | 28.1 |

- **@cubingcenter/scrambler**, also Rust, is ahead on most of the later scrambles because it ships finished tables: its npm package is 33 MB. This one downloads 117 KB.
- **TNoodle** searches at least 200 ms for every 3x3x3 scramble on purpose, and finds shorter ones.
- **Moves** are counted in turns, for Square-1 in slices. This scrambler and TNoodle write exactly 11 turns for 2x2x2 and Skewb, others may write fewer.

### Large tables

Tables are built when they are first needed and never downloaded. `Scrambler::with_large_tables()`, `--large` on the command line or `{ large: true }` in JavaScript builds larger ones. This pays off for thousands of 3x3x3 or Square-1 scrambles in one go, not for a timer:

| Over up to 5,000 scrambles, ms | Normal | Large |
| --- | ---: | ---: |
| 3x3x3, first | 116 | 112 |
| 3x3x3, each one after it | 2.2 | 1.5 |
| 3x3x3, slowest | 110 | 2102 |
| Square-1, first | 144 | 806 |
| Square-1, each one after it | 1.1 | 0.50 |
| Square-1, slowest | 53 | 25 |

"Each one after it" includes building the larger tables, which 3x3x3 does during its second scramble. Memory goes from 17 to 79 MB for 3x3x3 and from 12 to 31 MB for Square-1.

The other events stay the same. For 4x4x4, tables with 170 MB of memory and 7 s to build saved only 15%, so they were left out.

### How it was measured

Measured on 2026-12-30 with Node 22.24 and Java 21 on a shared cloud computer (4 cores, Intel Xeon 2.1 GHz). Read differences under a fifth as equal. Each cell is the median of at least 3 fresh processes, 17 for the first 3x3x3, 4x4x4 and FTO scramble of the two fastest libraries. "First" includes loading the library and building its tables. "Each one after it" is the average over up to 300 scrambles or 2 seconds (up to 5,000 or 6 seconds for large tables). Versions: @cubingcenter/scrambler 2.5.0, cstimer_module 0.1.5, @xkalfdev/cube-kit 0.5.0, cubing 0.66.1, TNoodle lib-scrambles 0.20.2.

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
