import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import vm from "node:vm";

const script = readFileSync(new URL("../../max/capture.js", import.meta.url), "utf8");

type State = ReturnType<typeof stopped>;

interface Controller {
  active: (State & {
    song: {
      call(name: string): void;
      set(name: string, value: number): void;
    };
    time: number;
    started: boolean;
  }) | null;
  last: string;
  requireSafe(state: State): void;
  write(name: string, result: { error: string }): void;
  advance(): void;
  readRequest(): string;
  poll(): void;
}

function controller() {
  const max = {
    jsarguments: ["capture.js", "/test"],
    Task: class {},
    outlet() {},
  };

  vm.runInNewContext(script, max);

  return max as unknown as Controller;
}

function stopped() {
  return {
    path: "/test/local/Archie Lab Project/Archie Capture.als",
    track: "Archie Bass Candidate",
    instrument: "Operator",
    devices: 2,
    start: 262,
    end: 295,
    bpm: 174,
    mutedClip: 0,
    playing: 0,
    recording: 0,
    metronome: 0,
    sessionRecord: 0,
    loop: 0,
    position: 8,
    insert: 4,
    tracks: [{ name: "Archie Bass Candidate", muted: 1, solo: 0, grouped: 0 }],
  };
}

test("the Max controller requires an idle, muted capture copy", () => {
  const max = controller();

  max.requireSafe(stopped());

  for (const key of ["mutedClip", "playing", "recording", "metronome", "sessionRecord", "loop"]) {
    assert.throws(() => max.requireSafe({ ...stopped(), [key]: 1 }));
  }

  assert.throws(() => max.requireSafe({ ...stopped(), path: "Archie Lab.als" }));
  assert.throws(() => max.requireSafe({ ...stopped(), devices: 3 }));

  const state = stopped();
  state.tracks[0]!.muted = 0;

  assert.throws(() => max.requireSafe(state));
});

test("a stalled transport stops and restores both transport positions", () => {
  const max = controller();
  const actions: (string | [string, number])[] = [];

  max.active = {
    ...stopped(),
    song: {
      call: name => actions.push(name),
      set: (name, value) => actions.push([name, value]),
    },
    time: Date.now() - 18000,
    started: true,
  };

  max.write = (_, result) => assert.match(result.error, /watchdog/);
  max.advance();

  assert.equal(max.active, null);

  assert.deepEqual(actions, [
    "stop_playing",
    ["start_time", 4],
    ["current_song_time", 8],
  ]);
});

test("expired requests cannot start playback after a Set reload", () => {
  const max = controller();

  max.readRequest = () => "capture " + (Date.now() - 5000);

  max.poll();

  assert.equal(max.active, null);
  assert.equal(max.last, "");
});
