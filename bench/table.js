import { readFileSync } from "node:fs";

const LIBRARIES = { ours: "This", cubingcenter: "cubingcenter", cstimer: "csTimer", cubekit: "cube-kit", cubing: "cubing.js", tnoodle: "TNoodle" };
const NAMES = {
    333: "3x3x3", 222: "2x2x2", 444: "4x4x4", 555: "5x5x5", 666: "6x6x6", 777: "7x7x7",
    clock: "Clock", minx: "Megaminx", pyram: "Pyraminx", skewb: "Skewb", sq1: "Square-1", fto: "FTO",
};
const every = readFileSync(process.argv[2], "utf8").trim().split("\n").map((line) => JSON.parse(line));
const runs = every.filter((r) => r.run !== "long");
const median = (values) => values.sort((a, b) => a - b)[values.length >> 1];
const short = (ms) => (ms >= 10 ? ms.toFixed(0) : ms >= 1 ? ms.toFixed(1) : ms.toFixed(2));

for (const [title, value] of [
    ["First scramble, ms", (some) => short(median(some.map((r) => r.first)))],
    ["Each one after it, ms", (some) => short(median(some.filter((r) => r.run !== "cold").map((r) => r.each)))],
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

console.log("\n| Over up to 5,000 scrambles, ms | Normal | Large |\n| --- | ---: | ---: |");
for (const event of ["333", "sq1"]) {
    const some = (library) => every.filter((r) => r.run === "long" && r.library === library && r.event === event);
    for (const [title, field] of [["first", "first"], ["each one after it", "each"], ["slowest", "slowest"]]) {
        const [normal, large] = ["ours", "large"].map((library) => short(median(some(library).map((r) => r[field]))));
        console.log(`| ${NAMES[event]}, ${title} | ${normal} | ${large} |`);
    }
}
