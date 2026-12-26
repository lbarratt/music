import {
  AudioClip,
  AudioTrack,
  initialize,
  MidiClip,
  MidiTrack,
  type ActivationContext,
  type ExtensionContext,
  type Song,
} from "@ableton-extensions/sdk";

import { constants, copyFileSync, writeFileSync } from "node:fs";
import { basename, dirname, extname, join, resolve } from "node:path";
import type { Addon, ClipData } from "./addon.mts";
import { confirmedAudition } from "./audition.mts";
import { probe, sweep, waves } from "./operator.mts";
import { checkLab, inventory } from "./sdk.mts";

type Context = ExtensionContext<"1.0.0">;

const destination = "Archie Bass Candidate";
const start = (66 - 1) * 4 + (3 - 1); // 66.3.1 in the lab's 4/4 Arrangement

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

  return {
    start: clip.startTime,
    end: clip.endTime,
    ...data.verifyNotes(clip.notes),
    devices: track.devices.map(device => device.name),
    muted: track.mute,
  };
}

async function render(api: Context, root: string, data: ClipData, target: "bass" | "bounce") {
  const storage = api.environment.storageDirectory;
  const bounce = target === "bounce";
  const name = bounce ? destination + " (Bounce)" : "Bass Archie";
  const matches = api.application.song.tracks.filter(track => track.name === name);
  const track = matches[0];

  if (!storage || resolve(storage) !== resolve(root, "archie")) {
    throw new Error("Use the music CLI to set the SDK storage directory");
  }

  if (matches.length !== 1 || !(track instanceof AudioTrack)) {
    const hint = bounce ? ". Select the candidate clip and use Bounce to New Track." : "";

    throw new Error("Expected one audio track named " + name + hint);
  }

  const clip = track.arrangementClips[0];
  const end = start + data.duration;
  const tolerance = 0.5 / data.ppq;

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

async function run(api: Context, root: string, action: string, addon: Addon) {
  const song = api.application.song;

  const settings = addon.labSettings();

  checkLab(song, root, settings.bpm);

  if (action === "inspect") {
    return { tempo: song.tempo, tracks: song.tracks.map(track => track.name) };
  }

  if (action.startsWith("serum-")) {
    const pulse = addon.loadPulse(root);
    const { track, device, report } = await confirmedAudition(api, action, pulse, addon);

    if (action === "serum-list") {
      const snapshot = await inventory(api, root, "serum", track, device);

      return { ...report, ...snapshot };
    }

    return report;
  }

  const data = addon.loadCandidate(root);

  if (action === "operator-list") {
    return inventory(api, root, "operator", destination, operator(song, data));
  }

  if (action === "operator-probe" || action === "operator-sweep" || action === "operator-waves") {
    const device = operator(song, data);

    const capture = async (score = false) => {
      const report = await addon.captureOperator(resolve(root, ".."), score);

      return JSON.parse(report);
    };

    if (action === "operator-probe") {
      return probe(device.parameters, capture);
    }

    const prefix = join(root, "archie", (action === "operator-waves" ? "waves-" : "release-") + Date.now());

    const log = (file: string, data: unknown) => {
      writeFileSync(file, JSON.stringify(data) + "\n", { flag: "wx" });
    };

    if (action === "operator-waves") {
      const report = await waves(device.parameters, capture, settings, take => {
        log(prefix + "-" + take.waveform.replace(" ", "") + ".json", take);
      });

      const path = prefix + ".json";
      log(path, report);

      return { path, checked: report.checked, restored: report.restored.identical };
    }

    const report = await sweep(device.parameters, capture, addon.refine, take => {
      log(prefix + "-" + take.value + ".json", take);
    });

    const path = prefix + ".json";
    log(path, report);

    return { path, checked: report.checked, best: report.changed.best.value, restored: report.restored.identical };
  }

  if (action === "render-bass" || action === "render-bounce") {
    return render(api, root, data, action === "render-bounce" ? "bounce" : "bass");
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

  const actions = [
    "inspect", "place", "verify", "render-bass", "render-bounce",
    "operator-list", "operator-probe", "operator-sweep", "operator-waves",
    "serum-list", "serum-patch", "serum-reference",
  ];

  if (!root || !actions.includes(action)) {
    return;
  }

  api.commands.registerCommand("archie.run", async () => {
    try {
      const result = await run(api, root, action, addon);

      console.log("Archie complete " + JSON.stringify({ action, ...result }));
    } catch (error) {
      console.error("Archie failed", String(error));
    }
  });

  // Allow the host to finish activation before dispatching one developer command.
  setTimeout(() => api.commands.executeCommand("archie.run"), 0);
}
