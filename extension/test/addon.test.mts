import assert from "node:assert/strict";
import { existsSync, readFileSync } from "node:fs";
import { createRequire } from "node:module";
import { resolve } from "node:path";
import { test } from "node:test";

import type { Addon } from "../src/addon.mts";

const { decodeClip, refine, loadCandidate, labSettings }: Addon = createRequire(import.meta.url)("../dist/clip.node");

test("the native binding reports malformed input as a JS exception", () => {
  assert.throws(() => decodeClip(Buffer.alloc(0)), /invalid MIDI/);
});

test("native verification checks the original MIDI even when JS edits its copy", () => {
  // One note at beat 0.25, PPQ 128. No local project required.
  const source = Buffer.from("4d546864000000060000000100804d54726b0000000c20903c5a40803c0020ff2f00", "hex");
  const clip = decodeClip(source);
  const notes = clip.notes;

  assert.equal(clip.ppq, 128);
  assert.equal(clip.duration, 1);
  assert.deepEqual(JSON.parse(JSON.stringify(clip)), { duration: 1, notes });
  assert.deepEqual(clip.verifyNotes(notes), { notes: 1, first: 0.25, maxErrorTicks: 0 });

  const first = notes[0]!;

  first.duration += 0.25 / clip.ppq;

  assert.equal(clip.verifyNotes(notes).maxErrorTicks, 0.25);
  assert.throws(() => clip.verifyNotes([{ ...first, muted: true }]), /Note mismatch/);
  assert.throws(() => clip.verifyNotes([{ ...first, pitch: 60.5 }]), /Invalid MIDI/);

  first.velocity = 1;

  assert.throws(() => clip.verifyNotes(notes), /Note mismatch/);
  assert.equal(clip.notes[0]?.velocity, 90);
});

test("native scalar refinement returns the winning take and the next targets", () => {
  assert.deepEqual(
    refine([{ value: 1, loss: 2 }, { value: 0, loss: 1 }]),
    { best: 1, targets: [0.5] },
  );

  assert.throws(() => refine([{ value: 0.5, loss: NaN }]), /finite/);
});

for (const [variant, count] of [["candidate", 19], ["raw", 142]] as const) {
  const path = resolve(import.meta.dirname, "../../local/archie/bass-" + variant + ".mid");

  test("Archie " + variant + " retains its original boundaries", { skip: !existsSync(path) }, () => {
    const data = decodeClip(readFileSync(path));

    assert.equal(data.duration, 33);
    assert.equal(data.notes.length, count);
    assert.equal(data.verifyNotes(data.notes.reverse()).maxErrorTicks, 0);

    const first = data.notes[0];
    const last = data.notes.at(-1);

    assert.ok(first && last);
    assert.equal(first.startTime * 960, 72);
    assert.equal(Math.round((last.startTime + last.duration) * 960), 31360);
  });
}

test("the SDK uses the offline Operator experiment settings", () => {
  assert.deepEqual(labSettings(), {
    bpm: 174,
    waveforms: ["Saw 3", "Saw 8", "Saw 16", "Saw 32", "Saw D"],
    waveRelease: 0.425,
  });
});

const local = resolve(import.meta.dirname, "../../local");

test("load the guarded lab performance", { skip: !existsSync(resolve(local, "archie/bass-candidate.mid")) }, () => {
  const candidate = loadCandidate(local);

  assert.equal(candidate.duration, 33);
  assert.equal(candidate.notes.length, 19);
  assert.equal(candidate.verifyNotes(candidate.notes).maxErrorTicks, 0);
});
