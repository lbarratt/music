import {
  AudioClip,
  AudioTrack,
  MidiClip,
  MidiTrack,
  type ExtensionContext,
  type Song,
  type Track,
} from "@ableton-extensions/sdk";
import type { Addon, ClipData, MuteEdit } from "./addon.mts";

type Context = ExtensionContext<"1.0.0">;
type LiveTrack = Track<"1.0.0">;

// Keep SDK object identity across the check and the synchronous edit. The SDK
// groups undo entries, but a transaction alone does not undo a failed setter.
function switchTracks(api: Context, tracks: LiveTrack[], edits: MuteEdit[]) {
  if (edits.length === 0) {
    return;
  }

  const changes = edits.map(edit => ({ ...edit, track: tracks[edit.index]! }));

  api.withinTransaction(() => {
    const current = api.application.song.tracks;

    for (const change of changes) {
      if (current[change.index] !== change.track || change.track.mute !== change.expected) {
        throw new Error("The audition tracks changed before the switch");
      }
    }

    try {
      for (const change of changes) {
        change.track.mute = change.muted;

        if (change.track.mute !== change.muted) {
          throw new Error("Mute readback failed for " + change.track.name);
        }
      }
    } catch (failure) {
      const errors = [failure];

      for (const { track, expected } of changes.reverse()) {
        try {
          if (track.mute !== expected) {
            track.mute = expected;
          }

          if (track.mute !== expected) {
            throw new Error("Could not restore " + track.name);
          }
        } catch (error) {
          errors.push(error);
        }
      }

      if (errors.length > 1) {
        throw new AggregateError(errors, "Audition rollback failed. Check both bass track mutes.");
      }

      throw failure;
    }
  });
}

// checkLab has already validated the source stem paths and tempo. Neither the
// inventory nor the switch writes MIDI, changes the synth or starts playback.
export function audition(
  api: Context,
  song: Song<"1.0.0">,
  action: string,
  pulse: ClipData,
  addon: Pick<Addon, "serumPlan">,
) {
  const tracks = song.tracks;
  const snapshot = tracks.map(track => ({ name: track.name, muted: track.mute, solo: track.solo }));
  const plan = addon.serumPlan(snapshot, action);
  const patch = tracks[plan.patch];
  const reference = tracks[plan.reference];

  if (!(patch instanceof MidiTrack) || !(reference instanceof AudioTrack)
      || patch.arm || reference.arm || patch.groupTrack !== null
      || reference.groupTrack !== tracks[plan.group] || song.returnTracks.some(track => track.solo)) {
    throw new Error("Expected disarmed Serum and grouped bass tracks with no soloed returns");
  }

  const clips = patch.arrangementClips;
  const clip = clips[0];
  const bass = reference.arrangementClips[0];
  const devices = patch.devices;
  const device = devices[0];

  if (devices.length !== 1 || device?.name !== plan.device) {
    throw new Error("Expected only " + plan.device + " on " + patch.name);
  }

  if (clips.length !== 1 || !(clip instanceof MidiClip) || clip.name !== plan.clip
      || clip.startTime !== plan.start || clip.duration !== pulse.duration
      || clip.startMarker !== 0 || clip.looping || clip.muted
      || !(bass instanceof AudioClip) || bass.muted || bass.endTime < clip.endTime) {
    throw new Error("Unexpected Serum performance or bass stem boundaries");
  }

  if (plan.edits.length && !device.parameters[0]) {
    throw new Error("Missing device parameter for Live readback");
  }

  const performance = pulse.verifyNotes(clip.notes);

  switchTracks(api, tracks, plan.edits);

  return {
    track: patch.name,
    device,
    report: { ...performance, active: plan.active, changed: plan.edits.length !== 0 },
  };
}

// Mute setters update a local proxy immediately. Wait for a host round trip
// before signalling completion to the CLI, which closes the SDK connection.
export async function confirmedAudition(
  api: Context,
  action: string,
  pulse: ClipData,
  addon: Pick<Addon, "serumPlan">,
) {
  const result = audition(api, api.application.song, action, pulse, addon);

  if (result.report.changed) {
    await result.device.parameters[0]!.getValue();

    const current = audition(api, api.application.song, "serum-list", pulse, addon);

    if (current.device !== result.device || current.report.active !== result.report.active) {
      throw new Error("Live did not retain the audition switch");
    }
  }

  return result;
}
