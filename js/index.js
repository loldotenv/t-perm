export const EVENTS = Object.freeze([
    "333", "222", "444", "555", "666", "777", "333bf", "333oh",
    "clock", "minx", "pyram", "skewb", "sq1", "444bf", "555bf", "fto",
]);

const drawn = new Uint32Array(256);
let left = 0;

function random() {
    if (left === 0) {
        crypto.getRandomValues(drawn);
        left = drawn.length;
    }
    return drawn[--left];
}

async function load() {
    const url = new URL("./scrambler.wasm", import.meta.url);
    if (url.protocol === "file:") {
        const { readFile } = await import(/* @vite-ignore */ /* webpackIgnore: true */ "node:fs/promises");
        return readFile(url);
    }
    const response = await fetch(url);
    if (!response.ok) throw new Error(`scrambler.wasm: ${response.status}`);
    return response.arrayBuffer();
}

export async function createScrambler({ source = load(), large = false } = {}) {
    const given = await source;
    const program = given instanceof WebAssembly.Module ? given : await WebAssembly.compile(given);
    const { exports } = await WebAssembly.instantiate(program, { browser: { random } });
    if (large) exports.use_large_tables();
    return (event) => {
        const index = EVENTS.indexOf(event);
        if (index < 0) throw new RangeError(`unknown event: ${event}`);
        const length = exports.scramble(index);
        return new TextDecoder().decode(new Uint8Array(exports.memory.buffer, exports.text(), length));
    };
}
