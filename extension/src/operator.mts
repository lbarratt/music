import type { DeviceParameter } from "@ableton-extensions/sdk";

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

function best(trials: Trial[]) {
  return trials.reduce((a, b) => a.metrics.release_mae_db <= b.metrics.release_mae_db ? a : b);
}

function refine(trials: Trial[]) {
  const sorted = trials.map(take => take.value).sort((a, b) => a - b);
  const center = best(trials).value;
  const index = sorted.indexOf(center);

  return [sorted[index - 1], sorted[index + 1]]
    .filter(neighbour => neighbour !== undefined)
    .map(neighbour => (center + neighbour) / 2);
}

// Search the shorter side of this patch's release. Keep the SDK's actual
// floating-point readings so the reported values can be written back.
export async function sweep(
  parameters: Parameter[],
  capture: (score?: boolean) => Promise<Take>,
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

    try {
      for (let round = 0; round <= 2; round++) {
        const targets = round === 0 ? [original, 0.45, 0.35, 0.25, 0.15, 0.05, 0] : refine(trials);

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
      }

      return { original, trials, best: best(trials) };
    } finally {
      await release.setValue(original);
      expected[index] = original;
    }
  });
}
