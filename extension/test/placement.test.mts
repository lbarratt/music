import assert from "node:assert/strict";
import { existsSync, readFileSync } from "node:fs";
import { createRequire } from "node:module";
import { resolve } from "node:path";
import { test } from "node:test";
import { MidiClip, MidiTrack, type ExtensionContext, type NoteDescription } from "@ableton-extensions/sdk";
import type { Addon } from "../src/addon.mts";
import { placeOrVerify } from "../src/placement.mts";

const addon: Addon = createRequire(import.meta.url)("../dist/clip.node");

// Simultaneous note-ons, reversed note-offs and a trailing rest.
const chord = addon.decodeClip(Buffer.from(
  "4d546864000000060000000100804d54726b0000001420903c5a009040554080400000803c0020ff2f00", "hex",
));

function fixture() {
  const clip = {
    name: "", startTime: 0, endTime: 0, duration: 0, startMarker: 0, looping: true,
    muted: false, notes: [] as NoteDescription[],
  };

  Object.setPrototypeOf(clip, MidiClip.prototype);

  const track = {
    name: "", mute: false, arm: true, devices: [] as { name: string }[], arrangementClips: [clip],

    async createMidiClip(start: number, duration: number) {
      Object.assign(clip, { startTime: start, duration, endTime: start + duration });

      return clip;
    },

    async insertDevice(name: string) {
      this.devices.push({ name });
    },
  };

  Object.setPrototypeOf(track, MidiTrack.prototype);

  const tracks: typeof track[] = [];

  const song = {
    tracks,

    async createMidiTrack() {
      tracks.push(track);

      return track;
    },
  };

  const api = {
    application: { song },
    withinTransaction: (callback: () => void) => callback(),
  } as unknown as ExtensionContext<"1.0.0">;

  return { api, track, tracks, clip };
}

test("read-only by default, create once, compare reordered chord notes without rewriting", async () => {
  const { api, track, tracks, clip } = fixture();
  const run = (place: boolean) => placeOrVerify(api, chord, "Keys", 16.5, place);

  await assert.rejects(run(false), /exactly one/);
  assert.equal(tracks.length, 0);

  const report = await run(true);
  assert.equal(report.start, 16.5);
  assert.equal(report.end, 17.5);
  assert.equal(report.notes, 2);
  assert.equal(report.muted, true);
  assert.equal(track.arm, false);
  assert.deepEqual(report.devices, ["Operator"]);

  clip.notes.reverse();
  assert.deepEqual(await run(false), report);
  assert.deepEqual(await run(true), report);
  assert.equal(tracks.length, 1);
  assert.equal(track.devices.length, 1);

  clip.notes[0]!.velocity = 1;
  await assert.rejects(run(true), /Note mismatch/);
  assert.equal(clip.notes[0]!.velocity, 1);

  tracks.push(track);
  await assert.rejects(run(true), /exactly one/);
});

const local = resolve(import.meta.dirname, "../../local/archie/poly/Core.mid");

test("the local poly clip survives placement and native readback", { skip: !existsSync(local) }, async () => {
  const data = addon.decodeClip(readFileSync(local));
  const { api, clip } = fixture();
  const report = await placeOrVerify(api, data, "Poly", 262, true);

  assert.equal(report.end, 295);
  assert.equal(report.notes, data.notes.length);
  assert.ok(report.notes > 0);
  assert.equal(data.verifyNotes(clip.notes.reverse()).maxErrorTicks, 0);
});
