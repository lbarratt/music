import { AudioClip, type Device, type ExtensionContext, type Song } from "@ableton-extensions/sdk";
import { writeFileSync } from "node:fs";
import { join, resolve } from "node:path";

type Context = ExtensionContext<"1.0.0">;

export function checkLab(song: Song<"1.0.0">, root: string, bpm: number) {
  const stems = resolve(root, "Archie Lab Project/Samples/Processed/Stems");

  if (song.tempo !== bpm) {
    throw new Error("Expected Archie at " + bpm + " BPM");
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

export async function inventory(
  api: Context,
  root: string,
  prefix: "operator" | "serum",
  track: string,
  device: Device<"1.0.0">,
) {
  const storage = api.environment.storageDirectory;

  if (!storage || resolve(storage) !== resolve(root, "archie")) {
    throw new Error("Run the inventory command from the repository root");
  }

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

  const path = join(storage, prefix + "-" + Date.now() + ".json");
  const snapshot = { track, device: device.name, parameters };

  writeFileSync(path, JSON.stringify(snapshot, null, 2) + "\n", { flag: "wx" });

  return { path, count: parameters.length };
}
