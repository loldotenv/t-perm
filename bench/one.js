import { createRequire } from "node:module";
import { performance } from "node:perf_hooks";

const [library, event, count, limit] = process.argv.slice(2);

const RUNS = { 1: "cold", 5000: "long" };

const CSTIMER = {
    333: ["333"], 222: ["222so"], 444: ["444wca"], 555: ["555wca", 60], 666: ["666wca", 80], 777: ["777wca", 100],
    clock: ["clkwca"], minx: ["mgmp", 70], pyram: ["pyrso", 10], skewb: ["skbso"], sq1: ["sqrs"], fto: ["ftoso"],
};
const CUBINGCENTER = { clock: "clck", minx: "mgmx", pyram: "pymx", skewb: "skwb" };

const LIBRARIES = {
    async ours() {
        const { createScrambler } = await import("../js/index.js");
        return createScrambler();
    },
    async large() {
        const { createScrambler } = await import("../js/index.js");
        return createScrambler({ large: true });
    },
    async cubing() {
        const { randomScrambleForEvent } = await import("cubing/scramble");
        return async (event) => (await randomScrambleForEvent(event)).toString();
    },
    async cstimer() {
        const cstimer = createRequire(import.meta.url)("cstimer_module");
        return (event) => cstimer.getScramble(CSTIMER[event][0], CSTIMER[event][1] ?? 0);
    },
    async cubingcenter() {
        const { generateScramble } = await import("@cubingcenter/scrambler");
        return async (event) => (await generateScramble(CUBINGCENTER[event] ?? event)).scramble;
    },
    async cubekit() {
        const { scramble } = await import("@xkalfdev/cube-kit");
        return (event) => scramble(event);
    },
};

const opened = performance.now();
const scramble = await LIBRARIES[library]();
const sample = String(await scramble(event)).trim();
const first = performance.now() - opened;

let turns = 0;
let made = 0;
let slowest = 0;
const started = performance.now();
while (made < Number(count) && performance.now() - started < Number(limit)) {
    const before = performance.now();
    const text = String(await scramble(event)).trim();
    slowest = Math.max(slowest, performance.now() - before);
    turns += event === "sq1" ? text.split("/").length - 1 : text.split(/\s+/).length;
    made += 1;
}
const each = (performance.now() - started) / made;
console.log(JSON.stringify({ library, event, first, each, slowest, made, turns: turns / made, run: RUNS[count] ?? "usual", sample }));
process.exit(0);
