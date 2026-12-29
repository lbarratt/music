// Live labels middle C as C3. The bridge timeline uses quarter notes in 4/4.
const pitchClasses = ['C', 'D♭', 'D', 'E♭', 'E', 'F', 'F♯', 'G', 'A♭', 'A', 'B♭', 'B'];

export function pitchName(pitch) {
  return pitchClasses[pitch % 12] + (Math.floor(pitch / 12) - 2);
}

export function barPosition(beat) {
  const step = Math.floor(beat * 4);

  return [Math.floor(step / 16) + 1, Math.floor(step / 4) % 4 + 1, step % 4 + 1].join('.');
}

// Use the host's tick rounding for both note edges, including rearticulations.
export function noteTimeline(performance, rate) {
  const framesPerBeat = rate * 60 / performance.bpm;
  const atTick = tick => Math.round(tick * (rate * 60) / (performance.ppq * performance.bpm));

  const notes = performance.notes.map(note => ({
    ...note,
    first: atTick(note.start),
    end: atTick(note.start + note.duration),
  }));

  const attacks = [...new Set(notes.map(note => note.first))].sort((a, b) => a - b);

  // A rounded frame exactly on a grid boundary belongs to the new subdivision.
  const position = frame => barPosition(performance.startBeat + (frame + .5) / framesPerBeat);
  const sounding = frame => notes.filter(n => n.first <= frame && frame < n.end).sort((a, b) => a.pitch - b.pitch);

  return {notes, attacks, position, sounding, framesPerBeat};
}

// Compare aligned takes in frames so equivalent PPQs produce the same labels.
export function changedAttacks(timelines) {
  if (timelines.length < 2) {
    return [];
  }

  const rows = timelines.map(({notes}) => {
    const chords = new Map();

    for (const note of notes) {
      const row = chords.get(note.first) ?? [];
      row.push([note.pitch, note.velocity, note.end].join(':'));
      chords.set(note.first, row);
    }

    return new Map([...chords].map(([first, chord]) => [first, chord.sort().join('/')]));
  });

  const frames = [...new Set(rows.flatMap(row => [...row.keys()]))];

  return frames.filter(frame => rows.some(row => row.get(frame) !== rows[0].get(frame))).sort((a, b) => a - b);
}

export function drawNotes(canvas, performance, timeline, changes) {
  const width = canvas.clientWidth;
  const height = canvas.clientHeight;
  const ratio = window.devicePixelRatio || 1;
  const gutter = 34;
  const bottom = height - 23;
  const {frames, startBeat} = performance;
  const {notes, framesPerBeat} = timeline;
  const low = notes.reduce((p, n) => Math.min(p, n.pitch), 127);
  const high = notes.reduce((p, n) => Math.max(p, n.pitch), 0);
  const row = bottom / Math.max(8, high - low + 1);
  const x = frame => gutter + frame / frames * (width - gutter);
  const y = pitch => (high - pitch) * row;

  canvas.width = width * ratio;
  canvas.height = height * ratio;

  const pen = canvas.getContext('2d');
  pen.scale(ratio, ratio);
  pen.font = '11px ui-monospace,monospace';
  pen.textBaseline = 'middle';

  const used = new Set(notes.map(n => n.pitch));
  const labelled = [];

  for (let p = high; p >= low; p--) {
    pen.fillStyle = [1, 3, 6, 8, 10].includes(p % 12) ? '#10191c' : '#192528';
    pen.fillRect(gutter, y(p), width - gutter, row);

    if (used.has(p) && (!labelled.length || y(p) - y(labelled.at(-1)) >= 11)) {
      pen.fillStyle = '#c3d4d3';
      pen.fillText(pitchName(p), 6, y(p) + row / 2);
      labelled.push(p);
    }
  }

  const beats = frames / framesPerBeat;
  const step = Math.max(1, Math.ceil(beats / Math.max(1, width - gutter) * 3));
  const stride = step === 1 ? 1 : 4 * Math.ceil(step / 4);
  const beatWidth = (width - gutter) / beats;
  const barStride = Math.max(1, Math.ceil(42 / (beatWidth * 4)));

  for (let beat = Math.ceil(startBeat / stride) * stride; beat < startBeat + beats; beat += stride) {
    const left = Math.round(x((beat - startBeat) * framesPerBeat));
    const downbeat = beat % 4 === 0;
    pen.fillStyle = downbeat ? '#516467' : '#304246';
    pen.fillRect(left, 0, 1, bottom);

    if (downbeat && (beat / 4) % barStride === 0) {
      pen.fillStyle = '#def1eb';
      pen.fillText(String(beat / 4 + 1), left + 3, bottom + 12);
    } else if (!downbeat && beatWidth >= 22) {
      pen.fillStyle = '#97aaad';
      pen.fillText('·' + (beat % 4 + 1), left + 2, bottom + 12);
    }
  }

  for (const frame of changes) {
    pen.fillStyle = '#ceb7ff24';
    pen.fillRect(x(frame), 0, Math.min(width - x(frame), Math.max(4, beatWidth / 2)), bottom);
  }

  for (const note of notes) {
    const left = x(note.first);
    const w = Math.max(1, x(note.end) - left - 1);
    const top = y(note.pitch);
    const name = pitchName(note.pitch);
    pen.globalAlpha = .4 + note.velocity / 215;
    pen.fillStyle = changes.includes(note.first) ? '#ceb7ff' : '#9feac6';
    pen.fillRect(left, top + 1, w, Math.max(1, row - 2));

    if (row >= 13 && w >= pen.measureText(name).width + 6) {
      pen.fillStyle = '#10191c';
      pen.globalAlpha = 1;
      pen.fillText(name, left + 3, top + row / 2);
    }
  }

  const frameAt = px => Math.min(frames - 1, Math.max(0, Math.round((px - gutter) / Math.max(1, width - gutter) * frames)));
  const pitchAt = py => high - Math.floor(py / row);

  return {x, frameAt, pitchAt};
}
