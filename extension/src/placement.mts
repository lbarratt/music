import { MidiClip, MidiTrack, type ExtensionContext, type Song } from "@ableton-extensions/sdk";
import type { ClipData } from "./addon.mts";

type Context = ExtensionContext<"1.0.0">;

export function verify(song: Song<"1.0.0">, data: ClipData, name: string, beat: number) {
  const matches = song.tracks.filter(track => track.name === name);
  const track = matches[0];

  if (matches.length !== 1 || !(track instanceof MidiTrack)) {
    throw new Error("Expected exactly one candidate MIDI track");
  }

  const clips = track.arrangementClips;
  const clip = clips[0];

  if (clips.length !== 1 || !(clip instanceof MidiClip) || clip.name !== name
      || clip.startTime !== beat || clip.duration !== data.duration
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

export async function placeOrVerify(api: Context, data: ClipData, name: string, beat: number, place: boolean) {
  const song = api.application.song;
  const exists = song.tracks.some(track => track.name === name);

  if (place && !exists) {
    const track = await song.createMidiTrack();

    api.withinTransaction(() => {
      track.name = name;
      track.mute = true;
      track.arm = false;
    });

    const clip = await track.createMidiClip(beat, data.duration);

    api.withinTransaction(() => {
      clip.name = name;
      clip.looping = false;
      clip.notes = data.notes;
    });

    // A quiet starting point for audition, with no processing on the reference.
    if (track.devices.length === 0) {
      await track.insertDevice("Operator", 0);
    }
  }

  return verify(api.application.song, data, name, beat);
}
