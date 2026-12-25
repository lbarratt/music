import type { AudioTrack, ExtensionContext, MidiTrack } from "@ableton-extensions/sdk";

// Type-check only. Revisit the capture path if a future SDK accepts a MIDI track.
declare const api: ExtensionContext<"1.0.0">;
declare const audio: AudioTrack<"1.0.0">;
declare const midi: MidiTrack<"1.0.0">;

api.resources.renderPreFxAudio(audio, 262, 295);

// @ts-expect-error SDK beta.2 requires an AudioTrack even with an instrument loaded.
api.resources.renderPreFxAudio(midi, 262, 295);
