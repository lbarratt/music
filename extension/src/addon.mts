import type { NoteDescription } from "@ableton-extensions/sdk";

export type ClipData = {
  readonly ppq: number;
  readonly duration: number;
  readonly notes: NoteDescription[];
  verifyNotes(notes: NoteDescription[]): {
    notes: number;
    first: number;
    maxErrorTicks: number;
  };
};

export type LabSettings = {
  bpm: number;
  waveforms: string[];
  waveRelease: number;
};

export type MuteEdit = { index: number; expected: boolean; muted: boolean };

type TrackState = { name: string; muted: boolean; solo: boolean };

export type Addon = {
  loadPulse(local: string): ClipData;
  serumPlan(tracks: TrackState[], action: string): {
    patch: number;
    reference: number;
    group: number;
    clip: string;
    device: string;
    start: number;
    active: "patch" | "reference";
    edits: MuteEdit[];
  };
  loadCandidate(local: string): ClipData;
  labSettings(): LabSettings;
  decodeClip(bytes: Buffer): ClipData;
  captureOperator(workspace: string, score?: boolean): Promise<string>;
  refine(trials: { value: number; loss: number }[]): {
    best: number;
    targets: number[];
  };
};
