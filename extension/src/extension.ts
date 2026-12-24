import {
  AudioClip,
  initialize,
  MidiClip,
  MidiTrack,
  type ActivationContext,
  type ExtensionContext,
  type NoteDescription,
  type Song,
} from "@ableton-extensions/sdk";

import { readFileSync } from "node:fs";
import { join, resolve } from "node:path";

type ClipData = { duration: number; notes: NoteDescription[] };
type Addon = { decodeClip(bytes: Buffer): ClipData };
type Context = ExtensionContext<"1.0.0">;

const destination = "Archie Bass Candidate";
const start = (66 - 1) * 4 + (3 - 1); // 66.3.1 in the lab's 4/4 Arrangement
const tolerance = 0.5 / 960;

function checkLab(song: Song<"1.0.0">, root: string) {
  const stems = resolve(root, "Archie Lab Project/Samples/Processed/Stems");

  if (song.tempo !== 174) {
    throw new Error("Expected Archie at 174 BPM");
  }

  for (const name of ["Bass", "Drums", "Vocals", "Others"]) {
    const matches = song.tracks.filter(track => track.name === name + " Archie");
    const clips = matches[0]?.arrangementClips;
    const source = clips?.[0];

    const file = join(stems, "Archie [2026-12-24 205437] (" + name + ").wav");

    if (matches.length !== 1 || clips?.length !== 1 || !(source instanceof AudioClip)
        || source.filePath !== file || source.startTime !== 0 || source.warping) {
      throw new Error("Expected the original unwarped lab copy of " + name);
    }
  }
}

function verify(song: Song<"1.0.0">, data: ClipData) {
  const matches = song.tracks.filter(track => track.name === destination);
  const track = matches[0];

  if (matches.length !== 1 || !(track instanceof MidiTrack)) {
    throw new Error("Expected exactly one candidate MIDI track");
  }

  const clips = track.arrangementClips;
  const clip = clips[0];

  if (clips.length !== 1 || !(clip instanceof MidiClip) || clip.name !== destination
      || clip.startTime !== start || clip.duration !== data.duration
      || clip.startMarker !== 0 || clip.looping || clip.muted) {
    throw new Error("Unexpected candidate clip or Arrangement boundaries");
  }

  const order = (a: NoteDescription, b: NoteDescription) => a.startTime - b.startTime || a.pitch - b.pitch;
  const actual = clip.notes.sort(order);

  if (actual.length !== data.notes.length) {
    throw new Error("Unexpected note count " + actual.length);
  }

  let maxError = 0;

  for (const [index, expected] of data.notes.entries()) {
    const note = actual[index]!;

    maxError = Math.max(
      maxError,
      Math.abs(note.startTime - expected.startTime),
      Math.abs(note.duration - expected.duration),
    );

    if (note.pitch !== expected.pitch || note.velocity !== expected.velocity || note.muted
        || !Number.isFinite(maxError) || maxError >= tolerance) {
      throw new Error("Note mismatch " + JSON.stringify({ index, expected, note }));
    }
  }

  console.log("Verified", JSON.stringify({
    start: clip.startTime,
    end: clip.endTime,
    notes: actual.length,
    first: actual[0]?.startTime,
    maxErrorTicks: maxError * 960,
    devices: track.devices.map(device => device.name),
    muted: track.mute,
  }));
}

async function run(api: Context, root: string, data: ClipData, action: string) {
  const song = api.application.song;

  checkLab(song, root);

  if (data.duration !== 33 || data.notes.length !== 19 || data.notes[0]?.startTime !== 0.075) {
    throw new Error("Unexpected Archie MIDI input");
  }

  console.log("Lab", song.tempo, JSON.stringify(song.tracks.map(track => track.name)));

  if (action === "inspect") {
    return;
  }

  const exists = song.tracks.some(track => track.name === destination);

  if (action === "place" && !exists) {
    const track = await song.createMidiTrack();

    api.withinTransaction(() => {
      track.name = destination;
      track.mute = true;
      track.arm = false;
    });

    const clip = await track.createMidiClip(start, data.duration);

    api.withinTransaction(() => {
      clip.name = destination;
      clip.looping = false;
      clip.notes = data.notes;
    });

    // A quiet starting point for audition, with no processing on the reference.
    if (track.devices.length === 0) {
      await track.insertDevice("Operator", 0);
    }
  }

  verify(api.application.song, data);
}

export function activate(activation: ActivationContext) {
  const api = initialize(activation, "1.0.0");
  const addon: Addon = require(join(__dirname, "clip.node"));

  console.log("Native addon loaded", process.version, process.versions.napi);

  const root = process.env.ARCHIE_ROOT;
  const action = process.env.ARCHIE_ACTION ?? "inspect";

  if (!root || !["inspect", "place", "verify"].includes(action)) {
    return;
  }

  const bytes = readFileSync(resolve(root, "archie/bass-candidate.mid"));
  const data = addon.decodeClip(bytes);

  api.commands.registerCommand("archie.run", async () => {
    try {
      await run(api, root, data, action);

      console.log("Archie complete", action);
    } catch (error) {
      console.error("Archie failed", String(error));
    }
  });

  // Allow the host to finish activation before dispatching one developer command.
  setTimeout(() => api.commands.executeCommand("archie.run"), 0);
}
