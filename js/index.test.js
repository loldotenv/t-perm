import assert from "node:assert/strict";
import { test } from "node:test";
import { EVENTS, createScrambler } from "./index.js";

test("large tables make scrambles too", async () => {
    const scramble = await createScrambler({ large: true });
    for (const event of ["333", "333", "sq1"]) assert.ok(scramble(event).length > 0);
});

test("every event gets its own scrambles", async () => {
    const scramble = await createScrambler();
    for (const event of EVENTS) {
        const made = [scramble(event), scramble(event)];
        assert.ok(made.every((text) => text.length > 0));
        assert.notEqual(made[0], made[1]);
    }
    assert.throws(() => scramble("334"), RangeError);
});
