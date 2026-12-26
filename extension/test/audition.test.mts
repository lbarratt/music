import assert from "node:assert/strict";
import { existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync } from "node:fs";
import { createRequire } from "node:module";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { test } from "node:test";
import { AudioClip, AudioTrack, MidiClip, MidiTrack, type ExtensionContext } from "@ableton-extensions/sdk";
import type { Addon } from "../src/addon.mts";
import { audition, confirmedAudition } from "../src/audition.mts";
import { checkLab, inventory } from "../src/sdk.mts";

const addon: Addon = createRequire(import.meta.url)("../dist/clip.node");
const input = Buffer.from("4d546864000000060000000100804d54726b0000000c20903c5a40803c0020ff2f00", "hex");

// Exercise the real SDK class guards and native planner, replacing only
// host properties and transaction handling. No running Live session needed.
function fixture() {
  const pulse = addon.decodeClip(input);
  const root = "/test/local";
  const group = { name: "Source Track Stems", mute: false, solo: false };
  const full = { name: "Source Full Track", mute: true, solo: false };
  const writes: string[] = [];
  const device = {
    name: "Serum 2",
    parameters: [{
      name: "Example", min: 0, max: 1, defaultValue: 0, isQuantized: false, getValue: async () => 0.25,
    }],
  };

  const clip = {
    name: "Archie Light +18", startTime: 262, duration: pulse.duration, endTime: 263,
    startMarker: 0, looping: false, muted: false, notes: pulse.notes,
  };

  Object.setPrototypeOf(clip, MidiClip.prototype);

  const patch = {
    name: "Serum 2 - Light +18", mute: false, solo: false, arm: false, groupTrack: null,
    devices: [device], arrangementClips: [clip],
  };

  Object.setPrototypeOf(patch, MidiTrack.prototype);

  function stem(name: string) {
    const filePath = join(root, "Archie Lab Project/Samples/Processed/Stems/Archie [2026-12-24 205437] (" + name + ").wav");
    const source = { filePath, startTime: 0, endTime: 300, startMarker: 0, warping: false, looping: false, muted: false };

    Object.setPrototypeOf(source, AudioClip.prototype);

    const track = {
      name: name + " Archie", mute: name === "Bass", solo: false, arm: false,
      groupTrack: group, arrangementClips: [source],
    };

    Object.setPrototypeOf(track, AudioTrack.prototype);

    return track;
  }

  const bass = stem("Bass");
  const tracks = [group, patch, bass, full, stem("Drums"), stem("Vocals"), stem("Others")];
  const song = { tempo: 174, tracks, returnTracks: [] };

  const api = {
    application: { song },
    withinTransaction(edit: () => void) {
      writes.push("transaction");
      edit();
    },
  } as unknown as ExtensionContext<"1.0.0">;

  const run = (action: string) => {
    const current = api.application.song;

    checkLab(current, root, addon.labSettings().bpm);

    return audition(api, current, action, pulse, addon);
  };

  return { api, clip, patch, bass, tracks, writes, run, pulse, device };
}

test("the Serum inventory reports only parameters the SDK exposes and never changes tracks", async t => {
  const { api, run, writes } = fixture();
  const { track, device, report } = run("serum-list");
  const root = mkdtempSync(join(tmpdir(), "archie-test-"));
  const storageDirectory = join(root, "archie");

  t.after(() => rmSync(root, { recursive: true, force: true }));

  mkdirSync(storageDirectory);
  Object.assign(api, { environment: { storageDirectory } });

  const { count, path } = await inventory(api, root, "serum", track, device);

  assert.equal(count, 1);
  assert.equal(JSON.parse(readFileSync(path, "utf8")).parameters[0].value, 0.25);
  assert.equal(report.active, "patch");
  assert.equal(report.maxErrorTicks, 0);
  assert.deepEqual(writes, []);
});

test("each switch is one transaction, repeated requests do nothing", () => {
  const { run, patch, bass, writes } = fixture();

  assert.equal(run("serum-patch").report.changed, false);
  assert.equal(run("serum-reference").report.active, "reference");
  assert.equal(patch.mute, true);
  assert.equal(bass.mute, false);
  assert.equal(run("serum-reference").report.changed, false);
  assert.equal(run("serum-patch").report.active, "patch");
  assert.equal(patch.mute, false);
  assert.equal(bass.mute, true);
  assert.equal(writes.length, 2);
});

test("rejects missing, duplicate, renamed or unsafe tracks and edited performances before writing", () => {
  const changes: ((f: ReturnType<typeof fixture>) => void)[] = [
    f => f.tracks.splice(1, 1),
    f => f.tracks.push(f.patch),
    f => { f.patch.name = "Other"; },
    f => { f.patch.arm = true; },
    f => { f.patch.devices[0]!.name = "Different instrument"; },
    f => { f.bass.arrangementClips[0]!.filePath = "/other.wav"; },
    f => { f.clip.notes[0]!.velocity = 1; },
    f => { f.clip.startTime += 1; },
  ];

  for (const change of changes) {
    const state = fixture();
    change(state);

    assert.throws(() => state.run("serum-reference"));
    assert.deepEqual(state.writes, []);
  }
});

test("a stale plan never writes to a new SDK object with the same name", () => {
  const { api, run, tracks, patch, bass } = fixture();

  api.withinTransaction = edit => {
    tracks[1] = { ...patch };

    return edit();
  };

  assert.throws(() => run("serum-reference"), /changed before the switch/);
  assert.equal(patch.mute, false);
  assert.equal(bass.mute, true);
});

test("a silent second write failure restores the first track", () => {
  const { run, patch, bass } = fixture();

  Object.defineProperty(bass, "mute", {
    get: () => true,
    set() {},
  });

  assert.throws(() => run("serum-reference"), /readback failed/);
  assert.equal(patch.mute, false);
  assert.equal(bass.mute, true);
});

test("a failed second write restores both original mutes even if it changed before throwing", () => {
  const { run, patch, bass } = fixture();
  let muted = bass.mute;

  Object.defineProperty(bass, "mute", {
    get: () => muted,
    set(value: boolean) {
      muted = value;

      if (!value) {
        throw new Error("Host rejected edit");
      }
    },
  });

  assert.throws(() => run("serum-reference"), /Host rejected edit/);
  assert.equal(patch.mute, false);
  assert.equal(bass.mute, true);
});

const local = resolve(import.meta.dirname, "../../local");
const present = ["archie/native-audition/Pulse 174.mid", "archie/bass-candidate.mid"].every(
  file => existsSync(join(local, file)),
);

test("Pulse uses the approved velocity edits, rejecting the Operator baseline", { skip: !present }, () => {
  const pulse = addon.loadPulse(local);

  assert.equal(pulse.verifyNotes(pulse.notes).notes, 19);
  assert.throws(() => pulse.verifyNotes(addon.loadCandidate(local).notes), /Note mismatch/);
});

test("confirmation waits for the SDK and detects a lost change without toggling again", async () => {
  const { api, pulse, device, patch, bass, writes } = fixture();

  device.parameters[0]!.getValue = async () => {
    await Promise.resolve();
    patch.mute = false;
    bass.mute = true;

    return 1;
  };

  await assert.rejects(confirmedAudition(api, "serum-reference", pulse, addon), /did not retain/);
  assert.deepEqual(writes, ["transaction"]);

  device.parameters.length = 0;

  await assert.rejects(confirmedAudition(api, "serum-reference", pulse, addon), /Missing device parameter/);
  assert.deepEqual(writes, ["transaction"]);
});
