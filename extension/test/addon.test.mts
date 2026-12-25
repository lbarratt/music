import assert from "node:assert/strict";
import { existsSync, readFileSync } from "node:fs";
import { createRequire } from "node:module";
import { resolve } from "node:path";
import { test } from "node:test";

type Clip = {
  duration: number;
  notes: { startTime: number; duration: number }[];
};

const require = createRequire(import.meta.url);
const { decodeClip }: { decodeClip(bytes: Buffer): Clip } = require("../dist/clip.node");

test("the native binding reports malformed input as a JS exception", () => {
  assert.throws(() => decodeClip(Buffer.alloc(0)), /invalid MIDI/);
});

for (const [variant, count] of [["candidate", 19], ["raw", 142]] as const) {
  const path = resolve(import.meta.dirname, "../../local/archie/bass-" + variant + ".mid");

  test("Archie " + variant + " retains its original boundaries", { skip: !existsSync(path) }, () => {
    const data = decodeClip(readFileSync(path));

    assert.equal(data.duration, 33);
    assert.equal(data.notes.length, count);

    const first = data.notes[0];
    const last = data.notes.at(-1);

    assert.ok(first && last);
    assert.equal(first.startTime * 960, 72);
    assert.equal(Math.round((last.startTime + last.duration) * 960), 31360);
  });
}
