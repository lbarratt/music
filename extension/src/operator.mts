import type { DeviceParameter } from "@ableton-extensions/sdk";
import type { Addon, LabSettings } from "./addon.mts";

type Parameter = Pick<DeviceParameter<"1.0.0">, "name" | "min" | "valueItems" | "getValue" | "setValue">;
type Take = { identical: boolean; raw: string; aligned: string };

async function values(parameters: Parameter[]) {
  return Promise.all(parameters.map(parameter => parameter.getValue()));
}

function checkValues(parameters: Parameter[], expected: number[], actual: number[]) {
  const mismatch = expected.findIndex((value, index) => value !== actual[index]);

  if (mismatch !== -1) {
    throw new Error("Unexpected readback for " + parameters[mismatch]!.name
      + ": expected " + expected[mismatch] + ", received " + actual[mismatch]);
  }
}

// The capture callback waits for Max on a native worker. Keep restoration in
// the same SDK session, including failures during the write or the second take.
async function withSaw<T>(
  parameters: Parameter[],
  capture: () => Promise<Take>,
  measure: (expected: number[]) => Promise<T>,
) {
  const name = "Osc-A Wave";
  const matches = parameters.filter(parameter => parameter.name === name);
  const wave = matches[0];

  if (!wave || matches.length !== 1) {
    throw new Error("Expected exactly one Osc-A Wave parameter");
  }

  const index = parameters.indexOf(wave);
  const labels = wave.valueItems.map(item => item.name);
  const original = await values(parameters);
  const sine = original[index]!;
  const saw = wave.min + labels.indexOf("Saw 3");

  if (labels[sine - wave.min] !== "Sine" || saw < wave.min) {
    throw new Error("Expected Sine and an available Saw 3 waveform");
  }

  const before = await capture();

  if (!before.identical) {
    throw new Error("Baseline differs from the offline bounce. No parameter edits made. " + before.raw);
  }

  checkValues(parameters, original, await values(parameters));

  const expected = original.slice();
  expected[index] = saw;

  let changed: T;

  try {
    await wave.setValue(saw);

    checkValues(parameters, expected, await values(parameters));

    changed = await measure(expected);

    checkValues(parameters, expected, await values(parameters));
  } finally {
    await wave.setValue(sine);

    checkValues(parameters, original, await values(parameters));
  }

  const restored = await capture();

  checkValues(parameters, original, await values(parameters));

  if (!restored.identical) {
    throw new Error("Restored Sine differs from the offline bounce " + restored.raw);
  }

  return {
    name,
    index,
    checked: parameters.length,
    readback: [sine, saw, sine],
    labels: ["Sine", "Saw 3", "Sine"],
    before,
    changed,
    restored,
  };
}

export async function probe(parameters: Parameter[], capture: () => Promise<Take>) {
  return withSaw(parameters, capture, async () => {
    const changed = await capture();

    if (changed.identical) {
      throw new Error("Saw 3 unexpectedly matches Sine " + changed.raw);
    }

    return changed;
  });
}

type Scored = Take & { metrics: { release_mae_db: number } };
type Trial = Scored & { value: number; round: number };

// Search the shorter side of this patch's release. Keep the SDK's actual
// floating-point readings so the reported values can be written back.
export async function sweep(
  parameters: Parameter[],
  capture: (score?: boolean) => Promise<Take>,
  refine: Addon["refine"],
  checkpoint: (take: Trial) => void,
) {
  const matches = parameters.filter(p => p.name === "Ae Release");
  const release = matches[0];

  if (!release || matches.length !== 1 || release.min !== 0) {
    throw new Error("Expected exactly one normalised Ae Release");
  }

  const index = parameters.indexOf(release);

  return withSaw(parameters, capture, async expected => {
    const original = expected[index]!;
    const trials: Trial[] = [];

    if (original <= 0.45 || original > 1) {
      throw new Error("Unexpected starting release");
    }

    let targets = [original, 0.45, 0.35, 0.25, 0.15, 0.05, 0];
    let best = 0;

    try {
      for (let round = 0; round <= 2; round++) {
        for (const target of targets) {
          if (target !== expected[index]) {
            await release.setValue(target);
          }

          const value = await release.getValue();

          if (!Number.isFinite(value) || Math.abs(target - value) > 0.00001) {
            throw new Error("Unexpected Ae Release readback " + value);
          }

          expected[index] = value;
          checkValues(parameters, expected, await values(parameters));

          const take = await capture(true) as Scored;

          checkValues(parameters, expected, await values(parameters));

          if (take.identical || !Number.isFinite(take.metrics?.release_mae_db)) {
            throw new Error("Invalid sweep capture " + take.raw);
          }

          const trial = { ...take, round, value };
          checkpoint(trial);
          trials.push(trial);
        }

        const observations = trials.map(t => ({ value: t.value, loss: t.metrics.release_mae_db }));

        ({ best, targets } = refine(observations));
      }

      return { original, trials, best: trials[best]! };
    } finally {
      await release.setValue(original);
      expected[index] = original;
    }
  });
}

type WaveTake = Take & { waveform: string; release: number };

export async function waves(
  parameters: Parameter[],
  capture: () => Promise<Take>,
  { waveforms, waveRelease }: LabSettings,
  checkpoint: (take: WaveTake) => void,
) {
  const releases = parameters.filter(p => p.name === "Ae Release");
  const release = releases[0];
  const wave = parameters.find(p => p.name === "Osc-A Wave");

  if (!wave || releases.length !== 1 || !release || release.min !== 0) {
    throw new Error("Expected Osc-A Wave and one normalised Ae Release");
  }

  const choices = waveforms.map(waveform => {
    const index = wave.valueItems.findIndex(item => item.name === waveform);

    if (index < 0) {
      throw new Error("Unavailable waveform " + waveform);
    }

    return { waveform, value: wave.min + index };
  });

  const wi = parameters.indexOf(wave);
  const ri = parameters.indexOf(release);

  return withSaw(parameters, capture, async expected => {
    const original = expected[ri]!;
    const control = expected[wi]!;
    const trials: WaveTake[] = [];

    try {
      await release.setValue(waveRelease);
      const held = await release.getValue();

      if (!Number.isFinite(held) || Math.abs(held - waveRelease) > 0.00001) {
        throw new Error("Unexpected release " + held);
      }

      expected[ri] = held;

      for (const { waveform, value } of choices) {
        if (expected[wi] !== value) {
          await wave.setValue(value);
          expected[wi] = value;
        }

        checkValues(parameters, expected, await values(parameters));

        const take = await capture();

        checkValues(parameters, expected, await values(parameters));

        if (take.identical) {
          throw new Error(waveform + " unexpectedly matches Sine " + take.raw);
        }

        const trial = { ...take, waveform, release: held };
        checkpoint(trial);
        trials.push(trial);
      }

      return { original, trials };
    } finally {
      // The outer guard restores Sine even if either restoration fails.
      try {
        await wave.setValue(control);
        expected[wi] = control;
      } finally {
        await release.setValue(original);
        expected[ri] = original;
      }
    }
  });
}
