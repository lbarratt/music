import assert from "node:assert/strict";
import { test } from "node:test";
import { probe, sweep } from "../src/operator.mts";

function oscillator() {
  let current = 0;
  const writes: number[] = [];

  const parameter = {
    name: "Osc-A Wave",
    min: 0,
    valueItems: ["Sine", "Other", "Saw 3"].map(name => ({ name, shortName: name })),
    getValue: async () => current,
    setValue: async (value: number) => {
      writes.push(value);
      current = value;
    },
  };

  return { parameter, writes };
}

const take = { raw: "raw.wav", aligned: "aligned.wav", identical: true };

test("the probe verifies all three captures and resolves waveforms by label", async () => {
  const { parameter, writes } = oscillator();

  const result = await probe([parameter], async () => ({
    ...take,
    identical: await parameter.getValue() === 0,
  }));

  assert.deepEqual(writes, [2, 0]);
  assert.deepEqual(result.readback, [0, 2, 0]);
  assert.equal(result.restored.identical, true);
});

test("a baseline mismatch prevents writes", async () => {
  const { parameter, writes } = oscillator();

  await assert.rejects(probe([parameter], async () => ({ ...take, identical: false })), /Baseline/);

  assert.deepEqual(writes, []);
});

test("a rejected capture still restores the original value", async () => {
  const { parameter, writes } = oscillator();

  await assert.rejects(probe([parameter], async () => {
    if (await parameter.getValue() !== 0) {
      throw new Error("Failed take");
    }

    return take;
  }), /Failed take/);

  assert.deepEqual(writes, [2, 0]);
  assert.equal(await parameter.getValue(), 0);
});

function controls() {
  const wave = oscillator().parameter;
  const release = { ...oscillator().parameter, name: "Ae Release" };

  return { wave, release };
}

test("the release sweep brackets its best result twice and restores both values", async () => {
  const { wave, release } = controls();
  await release.setValue(0.54);

  const report = await sweep([wave, release], async score => ({
    ...take,
    identical: !score,
    metrics: { release_mae_db: Math.abs(await release.getValue() - 0.318) },
  }), () => {});

  assert.equal(report.changed.trials.length, 11);
  assert.ok(Math.abs(report.changed.best.value - 0.325) < 1e-6);
  assert.equal(await release.getValue(), 0.54);
  assert.equal(await wave.getValue(), 0);
});

test("a failed sweep checkpoint restores release and waveform", async () => {
  const { wave, release } = controls();
  await release.setValue(0.54);

  await assert.rejects(sweep([wave, release], async score => ({
    ...take,
    identical: !score,
    metrics: { release_mae_db: 10 },
  }), trial => {
    if (trial.value < 0.5) {
      throw new Error("Disk full");
    }
  }), /Disk full/);

  assert.equal(await release.getValue(), 0.54);
  assert.equal(await wave.getValue(), 0);
});
