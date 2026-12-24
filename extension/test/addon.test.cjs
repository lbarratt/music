const assert = require("node:assert/strict");
const { test } = require("node:test");
const { readFileSync, existsSync } = require("node:fs");
const { resolve } = require("node:path");

const { decodeClip } = require("../dist/clip.node");

test("the native binding reports malformed input as a JS exception", () => {
  assert.throws(() => decodeClip(Buffer.alloc(0)), /invalid MIDI/);
});

for (const [variant, count] of [["candidate", 19], ["raw", 142]]) {
  const path = resolve(__dirname, "../../local/archie/bass-" + variant + ".mid");

  test("Archie " + variant + " retains its original boundaries", { skip: !existsSync(path) }, () => {
    const data = decodeClip(readFileSync(path));

    assert.equal(data.duration, 33);
    assert.equal(data.notes.length, count);

    assert.equal(data.notes[0].startTime * 960, 72);

    const last = data.notes.at(-1);

    assert.equal(Math.round((last.startTime + last.duration) * 960), 31360);
  });
}
