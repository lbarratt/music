import assert from 'node:assert/strict';
import test from 'node:test';
import {auditionBanks} from './lanes.mjs';
import {barPosition, changedAttacks, noteTimeline, pitchName} from './roll.mjs';

test('the same shortcut addresses the same take in either bank', () => {
  const names = ['Dry/Tight', 'Room/Tight', 'Dry/Wide', 'Room/Wide'];
  const banks = auditionBanks(names);

  assert.deepEqual(banks.map(b => b.name), ['Dry', 'Room']);
  assert.deepEqual(banks.map(b => b.slots[1].index), [2, 3]);
  assert.ok(banks.every(b => b.slots[1].name === 'Wide'));
});

test('empty, flat, incomplete or reordered lists keep the existing keys', () => {
  for (const names of [
    [],
    ['One', 'Two'],
    ['One', 'Dry/B'],
    ['Dry/A', 'Dry/B', 'Room/A'],
    ['Dry/A', 'Dry/B', 'Room/B', 'Room/A'],
  ]) {
    const banks = auditionBanks(names);

    assert.equal(banks.length, 1);
    assert.deepEqual(banks[0].slots.map(s => s.name), names);
  }
});


const chord = {
  bpm: 174, ppq: 960, startBeat: 262,
  notes: [
    {start: 12552, duration: 483, pitch: 72, velocity: 79},
    {start: 13035, duration: 484, pitch: 79, velocity: 94},
  ],
};

test('the Arrangement ruler uses Live octaves and honours the clip offset', () => {
  assert.deepEqual([58, 60, 72, 76].map(pitchName), ['B♭2', 'C3', 'C4', 'E4']);
  assert.equal(barPosition(262.75), '66.3.4');

  const line = noteTimeline(chord, 48000);
  assert.equal(line.position(0), '66.3.1');
  assert.equal(line.position(line.attacks[0]), '69.4.1');
  assert.equal(line.position(Math.round(line.framesPerBeat * 28)), '73.3.1');
  assert.equal(line.position(Math.round(line.framesPerBeat * 29)), '73.4.1');
  assert.deepEqual(line.sounding(line.attacks[1] - 1).map(n => n.pitch), [72]);
  assert.deepEqual(line.sounding(line.attacks[1]).map(n => n.pitch), [79]);
});

test('changed hits compare pitches, dynamics and note ends at the sample rate', () => {
  const original = noteTimeline(chord, 48000);
  const notes = chord.notes.map(n => ({...n, start: 2 * n.start, duration: 2 * n.duration}));
  const compare = () => changedAttacks([original, noteTimeline({...chord, notes, ppq: 1920}, 48000)]);

  assert.deepEqual(changedAttacks([]), []);
  assert.deepEqual(changedAttacks([original]), []);
  assert.deepEqual(compare(), []);

  notes[0].velocity++;
  assert.deepEqual(compare(), [original.attacks[0]]);

  notes[1].duration++;
  assert.deepEqual(compare(), original.attacks);

  notes.pop();
  notes[0].velocity--;
  assert.deepEqual(compare(), [original.attacks[1]]);

  notes.push({...notes[0], pitch: 76});
  assert.deepEqual(compare(), original.attacks);
});
