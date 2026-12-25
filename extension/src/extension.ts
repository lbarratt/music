import {
  AudioClip,
  AudioTrack,
  initialize,
  MidiClip,
  MidiTrack,
  type ActivationContext,
  type ExtensionContext,
  type NoteDescription,
  type Song,
} from "@ableton-extensions/sdk";

import { constants, copyFileSync, readFileSync, writeFileSync } from "node:fs";
import { basename, dirname, extname, join, resolve } from "node:path";
import { probe, sweep } from "./operator.mts";

type ClipData = { duration: number; notes: NoteDescription[] };
type Addon = {
  decodeClip(bytes: Buffer): ClipData;
  captureOperator(workspace: string, score?: boolean): Promise<string>;
};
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
        || source.filePath !== file || source.startTime !== 0 || source.startMarker !== 0
        || source.warping || source.looping) {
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

  return {
    start: clip.startTime,
    end: clip.endTime,
    notes: actual.length,
    first: actual[0]?.startTime,
    maxErrorTicks: maxError * 960,
    devices: track.devices.map(device => device.name),
    muted: track.mute,
  };
}

async function render(api: Context, root: string, duration: number, target: "bass" | "bounce") {
  const storage = api.environment.storageDirectory;
  const bounce = target === "bounce";
  const name = bounce ? destination + " (Bounce)" : "Bass Archie";
  const matches = api.application.song.tracks.filter(track => track.name === name);
  const track = matches[0];

  if (!storage || resolve(storage) !== resolve(root, "archie")) {
    throw new Error("Use the Archie CLI to set the SDK storage directory");
  }

  if (matches.length !== 1 || !(track instanceof AudioTrack)) {
    const hint = bounce ? ". Select the candidate clip and use Bounce to New Track." : "";

    throw new Error("Expected one audio track named " + name + hint);
  }

  const clip = track.arrangementClips[0];
  const end = start + duration;

  if (track.arrangementClips.length !== 1 || !(clip instanceof AudioClip) || clip.muted
      || clip.startTime > start || clip.endTime < end - tolerance) {
    throw new Error("Expected a single active audio clip covering the candidate range");
  }

  if (bounce && (clip.startTime !== start || !clip.filePath
      || !basename(clip.filePath).startsWith("Bounce " + destination + " [")
      || dirname(clip.filePath) !== resolve(root, "Archie Lab Project/Samples/Processed/Bounce"))) {
    throw new Error("Expected the candidate bounce at 66.3.1 in the lab project");
  }

  const source = clip.filePath;
  const startMarker = clip.startMarker;
  const warping = clip.warping;

  const file = await api.resources.renderPreFxAudio(track, start, end);
  const path = join(storage, target + "-" + Date.now() + extname(file));

  copyFileSync(file, path, constants.COPYFILE_EXCL);

  return { name, start, end, source, startMarker, warping, path };
}

function operator(song: Song<"1.0.0">, data: ClipData) {
  verify(song, data);

  const track = song.tracks.find(item => item.name === destination)!;
  const devices = track.devices;

  if (devices[0]?.name !== "Operator" || devices.length !== 2 || devices[1]?.name !== "Archie Capture") {
    throw new Error("Expected Operator followed by Archie Capture");
  }

  return devices[0];
}

async function inventory(api: Context, root: string, data: ClipData) {
  const storage = api.environment.storageDirectory;

  if (!storage || resolve(storage) !== resolve(root, "archie")) {
    throw new Error("Run archie operator list from the repository root");
  }

  const device = operator(api.application.song, data);
  const parameters = await Promise.all(device.parameters.map(async (parameter, index) => ({
    index,
    name: parameter.name,
    min: parameter.min,
    max: parameter.max,
    quantized: parameter.isQuantized,
    defaultValue: parameter.defaultValue,
    items: parameter.isQuantized ? parameter.valueItems : [],
    value: await parameter.getValue(),
  })));

  const path = join(storage, "operator-" + Date.now() + ".json");
  const snapshot = { track: destination, device: device.name, parameters };

  writeFileSync(path, JSON.stringify(snapshot, null, 2) + "\n", { flag: "wx" });

  return { path, count: parameters.length };
}

async function run(api: Context, root: string, data: ClipData, action: string, addon: Addon) {
  const song = api.application.song;

  checkLab(song, root);

  if (data.duration !== 33 || data.notes.length !== 19 || data.notes[0]?.startTime !== 0.075) {
    throw new Error("Unexpected Archie MIDI input");
  }

  if (action === "inspect") {
    return { tempo: song.tempo, tracks: song.tracks.map(track => track.name) };
  }

  if (action === "operator-list") {
    return inventory(api, root, data);
  }

  if (action === "operator-probe" || action === "operator-sweep") {
    const device = operator(song, data);

    const capture = async (score = false) => {
      const report = await addon.captureOperator(resolve(root, ".."), score);

      return JSON.parse(report);
    };

    if (action === "operator-probe") {
      return probe(device.parameters, capture);
    }

    const prefix = join(root, "archie", "release-" + Date.now());
    const log = (file: string, data: unknown) => {
      writeFileSync(file, JSON.stringify(data) + "\n", { flag: "wx" });
    };

    const report = await sweep(device.parameters, capture, take => {
      log(prefix + "-" + take.value + ".json", take);
    });

    const path = prefix + ".json";
    log(path, report);

    return { path, checked: report.checked, best: report.changed.best.value, restored: report.restored.identical };
  }

  if (action === "render-bass" || action === "render-bounce") {
    return render(api, root, data.duration, action === "render-bounce" ? "bounce" : "bass");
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

  return verify(api.application.song, data);
}

export function activate(activation: ActivationContext) {
  const api = initialize(activation, "1.0.0");
  const addon: Addon = require(join(__dirname, "clip.node"));

  console.log("Native addon loaded", process.version, process.versions.napi);

  const root = process.env.ARCHIE_ROOT;
  const action = process.env.ARCHIE_ACTION ?? "inspect";

  const actions = ["inspect", "place", "verify", "render-bass", "render-bounce", "operator-list", "operator-probe", "operator-sweep"];

  if (!root || !actions.includes(action)) {
    return;
  }

  api.commands.registerCommand("archie.run", async () => {
    try {
      const bytes = readFileSync(resolve(root, "archie/bass-candidate.mid"));
      const result = await run(api, root, addon.decodeClip(bytes), action, addon);

      console.log("Archie complete " + JSON.stringify({ action, ...result }));
    } catch (error) {
      console.error("Archie failed", String(error));
    }
  });

  // Allow the host to finish activation before dispatching one developer command.
  setTimeout(() => api.commands.executeCommand("archie.run"), 0);
}
