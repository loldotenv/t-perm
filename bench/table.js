import { readFileSync } from "node:fs";

const LIBRARIES = { ours: "This", cubingcenter: "cubingcenter", cstimer: "csTimer", cubekit: "cube-kit", cubing: "cubing.js", tnoodle: "TNoodle" };
const NAMES = {
    333: "3x3x3", 222: "2x2x2", 444: "4x4x4", 555: "5x5x5", 666: "6x6x6", 777: "7x7x7",
    clock: "Clock", minx: "Megaminx", pyram: "Pyraminx", skewb: "Skewb", sq1: "Square-1", fto: "FTO",
};
const runs = readFileSync(process.argv[2], "utf8").trim().split("\n").map((line) => JSON.parse(line));
const median = (values) => values.sort((a, b) => a - b)[values.length >> 1];
const short = (ms) => (ms >= 10 ? ms.toFixed(0) : ms >= 1 ? ms.toFixed(1) : ms.toFixed(2));

for (const [title, value] of [
    ["First scramble, ms", (some) => short(median(some.map((r) => r.first)))],
    ["Each one after it, ms", (some) => short(median(some.filter((r) => !r.cold).map((r) => r.each)))],
    ["Moves", (some) => (some.reduce((sum, r) => sum + r.turns * r.made, 0) / some.reduce((sum, r) => sum + r.made, 0)).toFixed(1)],
]) {
    console.log(`\n| ${title} | ${Object.values(LIBRARIES).join(" | ")} |\n| --- |${" ---: |".repeat(6)}`);
    for (const event of ["222", "333", "444", "555", "666", "777", "clock", "minx", "pyram", "skewb", "sq1", "fto"]) {
        const cells = Object.keys(LIBRARIES).map((library) => {
            const some = runs.filter((r) => r.library === library && r.event === event);
            return some.length ? value(some) : "-";
        });
        console.log(`| ${NAMES[event]} | ${cells.join(" | ")} |`);
    }
}
