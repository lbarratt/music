// A complete Bank/Take matrix shares the same numbered keys in every bank.
// Leave arbitrary labels and partial matrices in their original flat list.
export function auditionBanks(names) {
  const flat = [{name: '', slots: names.map((name, index) => ({name, index}))}];
  const groups = new Map();

  for (const [index, label] of names.entries()) {
    const parts = label.split('/');

    if (parts.length !== 2 || !parts[0].trim() || !parts[1].trim()) {
      return flat;
    }

    const [bank, name] = parts;
    const slots = groups.get(bank) ?? [];
    slots.push({name, index});
    groups.set(bank, slots);
  }

  const banks = Array.from(groups, ([name, slots]) => ({name, slots}));

  if (banks.length < 2 || banks[0].slots.length < 2) {
    return flat;
  }

  const first = banks[0].slots;
  const matches = ({slots}) => slots.length === first.length &&
    slots.every((slot, i) => slot.name === first[i].name);

  return banks.every(matches) ? banks : flat;
}

// Keep the take and its editable copy separate. Only the host's Stop reply
// can supply recorded points. Cursor motion and mouse timestamps are visual.
export function createEditor({catalog, request, performanceData, currentChain, selectSource, record, replay, manual, choose, fail}) {
  const find = selector => document.querySelector(selector);
  const graph = find('#curve');
  const note = find('#takeStatus');
  const laneSelect = find('#lane');
  const takeSelect = find('#takes');
  const sessions = new Map();
  const key = () => JSON.stringify([performanceData().name, currentChain().name]);
  const current = () => sessions.get(key());
  const take = () => current()?.takes[current().index];
  const enabled = () => current()?.enabled ?? false;
  const documentInUse = () => enabled() ? take().doc : undefined;
  const editing = () => !running && !capturing && take();
  const selected = () => take()?.lanes[laneSelect.selectedIndex];
  const points = () => selected()?.points ?? [];
  const index = () => Number(find('#point').value) - 1;
  const count = doc => doc.stages.flatMap(s => s.controls).reduce((n, c) => n + c.points.length, 0);
  const pick = (node, entries) => node.replaceChildren(...entries.map(name => new Option(name)));
  const position = find('#automationHead');
  const inputs = ['#point', '#frame', '#amount', '#deletePoint'].map(find);

  let running = false;
  let capturing = false;
  let drag;

  function select(i) {
    if (capturing || !current()?.takes[i]) {
      return;
    }

    current().index = i;
    current().enabled = true;
    display();
    choose();
  }

  const banks = auditionBanks(catalog.auditions.map(item => item.name));
  const activeIndex = () => catalog.auditions.indexOf(take()?.audition);
  const activeBank = () => banks.find(bank => bank.slots.some(slot => slot.index === activeIndex())) ?? banks[0];
  const slotIndex = () => activeBank().slots.findIndex(slot => slot.index === activeIndex());

  // Shortcuts address the whole catalog. Edits, recordings and the take menu
  // belong to the selected performance and chain only.
  function selectAudition(index) {
    if (capturing || find('#compare').hidden) {
      return;
    }

    const audition = catalog.auditions[index];
    selectSource(audition.automation);
    select(current().takes.findIndex(item => item.audition === audition));
  }

  function selectBank(bank) {
    selectAudition(bank.slots[Math.max(0, slotIndex())].index);
  }

  const bankButtons = banks.length === 1 ? [] : banks.map(bank => {
    const button = document.createElement('button');
    button.textContent = bank.name;
    button.title = 'Switch bank (W)';
    button.onclick = () => selectBank(bank);
    find('#banks').append(button);

    return button;
  });

  const shortcuts = banks[0].slots.map(({name}, index) => {
    const button = document.createElement('button');
    button.textContent = name;

    if (index < 9) {
      const keycap = document.createElement('kbd');
      keycap.textContent = index + 1;
      button.append(keycap);
    }

    button.onclick = () => selectAudition(activeBank().slots[index].index);
    find('#choices').append(button);

    return button;
  });

  function sync() {
    const item = take();
    const point = points()[index()];
    find('#record').textContent = capturing ? '■ Finish' : '● Record pass';
    find('#record').classList.toggle('recording', capturing);
    find('#editor').hidden = !item || capturing;
    find('#openTake').disabled = running || capturing;
    find('#replay').disabled = !item || capturing;
    find('#manual').hidden = !enabled() || capturing;
    find('#takeStatus').textContent = capturing
      ? 'Recording one pass · move a slider'
      : item?.status ?? 'Record from the start, then edit or replay.';

    find('#compare').hidden = !current()?.takes[0].audition || capturing;
    find('#match').disabled = !enabled() || !item?.audition;

    for (const [i, button] of shortcuts.entries()) {
      button.setAttribute('aria-pressed', enabled() && slotIndex() === i);
    }

    for (const [i, button] of bankButtons.entries()) {
      button.setAttribute('aria-pressed', enabled() && slotIndex() >= 0 && activeBank() === banks[i]);
    }

    if (!item) {
      return;
    }

    takeSelect.disabled = capturing;
    find('#initial').disabled = !editing() || !selected();
    find('#initial').value = selected()?.initial ?? '';
    find('#saveTake').disabled = running || capturing;
    find('#restoreTake').disabled = running || capturing || !item.dirty;
    find('#addPoint').disabled = running || capturing || !selected();
    find('#takeMode').textContent = enabled() ? 'Read' : 'Manual';
    find('#pointCount').textContent = '/ ' + points().length;

    for (const input of inputs) {
      input.disabled = running || capturing || !point;
    }

    if (point) {
      find('#frame').value = point.frame;
      find('#amount').value = point.value;
      find('#atTime').textContent = (point.frame / catalog.rate).toFixed(4) + ' s';

      return;
    }

    find('#frame').value = '';
    find('#amount').value = '';
    find('#atTime').textContent = '';
  }

  function draw() {
    const lane = selected();

    if (!lane || capturing) {
      return;
    }

    const w = graph.clientWidth;
    const h = graph.clientHeight;
    const scale = window.devicePixelRatio || 1;
    graph.width = w * scale;
    graph.height = h * scale;

    const ctx = graph.getContext('2d');
    ctx.scale(scale, scale);

    const x = frame => frame / take().doc.frames * w;
    const y = value => 7 + (1 - value) * (h - 14);
    const beats = take().doc.frames * performanceData().bpm / (60 * catalog.rate);
    ctx.fillStyle = '#29383c';

    for (let beat = 0; beat < beats; beat += Math.max(1, Math.ceil(beats / 80))) {
      ctx.fillRect(Math.round(beat / beats * w), 0, 1, h);
    }

    for (const value of [0, .25, .5, .75, 1]) {
      ctx.fillRect(0, y(value), w, 1);
    }

    ctx.beginPath();
    ctx.moveTo(0, y(lane.initial));

    for (const [i, point] of lane.points.entries()) {
      ctx.lineTo(x(point.frame), y(lane.points[i - 1]?.value ?? lane.initial));
      ctx.lineTo(x(point.frame), y(point.value));
    }

    ctx.lineTo(w, y(lane.points.at(-1)?.value ?? lane.initial));
    ctx.strokeStyle = '#ceb7ff';
    ctx.lineWidth = 1.6;
    ctx.stroke();
    ctx.lineTo(w, h);
    ctx.lineTo(0, h);
    ctx.fillStyle = '#bda4ff19';
    ctx.fill();

    for (const [i, point] of lane.points.entries()) {
      ctx.fillStyle = i === index() ? '#fff' : '#ceb7ff';
      ctx.beginPath();
      ctx.arc(x(point.frame), y(point.value), i === index() ? 5 : 2.5, 0, 2 * Math.PI);
      ctx.fill();
    }
  }

  function focusPoint(i) {
    find('#point').max = points().length;
    find('#point').value = points().length ? Math.min(points().length, Math.max(1, i + 1)) : '';
    sync();
    draw();
  }

  function display() {
    const item = take();

    if (!item) {
      sync();

      return;
    }

    pick(takeSelect, current().takes.map(t => t.title));
    takeSelect.selectedIndex = current().index;

    const rows = item.doc.stages.flatMap((stage, i) => stage.bypass ? [] :
      stage.controls.map(lane => ({lane, name: (i + 1) + ' · ' + stage.name + ' / ' + lane.name})));

    item.lanes = rows.map(row => row.lane);
    pick(laneSelect, rows.map(row => row.name));
    laneSelect.selectedIndex = Math.max(0, item.lanes.findIndex(lane => lane.points.length));
    find('#frame').max = item.doc.frames - 1;
    focusPoint(0);
  }

  function add(doc, title, pcm, audition) {
    const chain = currentChain();

    if (doc.version !== 1 || doc.performance !== performanceData().name || doc.rate !== catalog.rate ||
        doc.frames !== performanceData().frames || doc.chain !== chain.name ||
        doc.stages.length !== chain.stages.length || doc.stages[0].bypass || count(doc) > 2048) {
      throw Error('Choose a take matching the current performance and chain.');
    }

    for (const [i, stage] of doc.stages.entries()) {
      const target = chain.stages[i];

      if (stage.name !== target.name || typeof stage.bypass !== 'boolean' ||
          stage.controls.length !== target.controls.length) {
        throw Error('Take has a different signal chain.');
      }

      for (const [j, lane] of stage.controls.entries()) {
        const unit = n => Number.isFinite(n) && n >= 0 && n <= 1;

        if (lane.name !== target.controls[j].name || !unit(lane.initial) || !Number.isSafeInteger(lane.id) ||
            !Array.isArray(lane.points) || (stage.bypass && lane.points.length)) {
          throw Error('Take has invalid controls.');
        }

        if (lane.points.some((p, k) => !unit(p.value) || !Number.isSafeInteger(p.frame) ||
          p.frame < 0 || p.frame >= doc.frames || (k && p.frame <= lane.points[k - 1].frame))) {
          throw Error('Invalid take timing or value.');
        }
      }
    }

    const state = current() ?? {takes: []};
    sessions.set(key(), state);

    // Retain PCM for the newest recording only. Every take keeps its points.
    if (pcm) {
      for (const set of sessions.values()) {
        for (const old of set.takes) {
          old.pcm = undefined;
        }
      }
    }

    const item = {
      doc, audition, title: title ?? 'Take ' + (state.takes.length + 1),
      original: structuredClone(doc), pcm, status: count(doc) + ' points · ready to replay',
    };

    state.index = state.takes.push(item) - 1;
    state.enabled = true;
    display();

    if (pcm?.length) {
      crypto.subtle.digest('SHA-256', pcm).then(hash => {
        const hex = Array.from(new Uint8Array(hash), b => b.toString(16).padStart(2, '0')).join('');
        item.digest = hex;
        note.title = 'Recorded PCM · SHA-256 ' + hex;
      });
    }
  }

  function changed() {
    take().dirty = true;
    take().status = count(take().doc) + ' points · edited';
    sync();
    draw();
  }

  function move(frame, value) {
    if (!editing() || !points()[index()]) {
      return;
    }

    const i = index();
    const low = (points()[i - 1]?.frame ?? -1) + 1;
    const high = (points()[i + 1]?.frame ?? take().doc.frames) - 1;

    if (!Number.isFinite(frame) || !Number.isFinite(value)) {
      sync();

      return;
    }

    points()[i] = {
      frame: Math.min(high, Math.max(low, Math.round(frame))),
      value: Math.max(0, Math.min(1, value)),
    };

    changed();
  }

  function insert(frame, value) {
    if (!editing() || !selected()) {
      return;
    }

    if (count(take().doc) >= 2048) {
      fail('This take already contains 2,048 points.');

      return;
    }

    const existing = points().findIndex(p => p.frame === frame);

    if (existing >= 0) {
      focusPoint(existing);

      return;
    }

    const i = points().filter(p => p.frame < frame).length;
    points().splice(i, 0, {frame, value: value ?? points()[i - 1]?.value ?? selected().initial});
    focusPoint(i);
    changed();
  }

  function coordinates(event) {
    const box = graph.getBoundingClientRect();
    const x = event.clientX - box.left;
    const y = event.clientY - box.top;

    return {
      frame: Math.max(0, Math.min(take().doc.frames - 1, Math.round(x * take().doc.frames / box.width))),
      value: Math.min(1, Math.max(0, 1 - (y - 7) / (box.height - 14))),
    };
  }

  graph.onpointerdown = event => {
    if (!editing() || !selected()) {
      return;
    }

    const {frame, value} = coordinates(event);
    const distance = p => Math.hypot((p.frame - frame) * graph.clientWidth / take().doc.frames,
      (p.value - value) * (graph.clientHeight - 14));

    const nearest = points().map((p, i) => ({i, d: distance(p)})).sort((a, b) => a.d - b.d)[0];

    if (!nearest || nearest.d > 12) {
      insert(frame, value);

      return;
    }

    focusPoint(nearest.i);
    graph.setPointerCapture(event.pointerId);
    drag = event.pointerId;
  };

  graph.onpointermove = event => {
    if (drag === event.pointerId && graph.hasPointerCapture(drag)) {
      const {frame, value} = coordinates(event);
      move(frame, Math.round(value * 1000) / 1000);
    }
  };

  graph.onlostpointercapture = () => { drag = undefined; };
  find('#frame').onchange = () => move(find('#frame').valueAsNumber, find('#amount').valueAsNumber);
  find('#amount').onchange = find('#frame').onchange;
  find('#point').onchange = () => focusPoint(index());
  find('#addPoint').onclick = () => insert(Number(position.dataset.frame ?? 0));

  find('#deletePoint').onclick = () => {
    const i = index();
    points().splice(i, 1);
    focusPoint(i);
    changed();
  };

  find('#restoreTake').onclick = () => {
    const item = take();
    item.doc = structuredClone(item.original);
    item.dirty = false;
    item.status = 'Original points restored';
    display();
  };

  laneSelect.onchange = () => focusPoint(0);

  takeSelect.onchange = () => {
    takeSelect.blur();
    select(takeSelect.selectedIndex);
  };

  find('#initial').onchange = event => {
    const value = event.target.valueAsNumber;

    if (!editing() || !selected() || !Number.isFinite(value) || value < 0 || value > 1) {
      sync();

      return;
    }

    selected().initial = value;
    changed();
  };

  find('#record').onclick = () => {
    if (!capturing) {
      capturing = true;
      sync();
      record();

      return;
    }

    find('#play').click();
  };

  find('#manual').onclick = () => {
    current().enabled = false;
    manual(false);
    sync();
  };

  find('#replay').onclick = () => {
    current().enabled = true;
    sync();
    replay();
  };

  find('#openTake').onclick = () => find('#file').click();

  find('#file').onchange = async event => {
    const file = event.target.files[0];
    event.target.value = '';

    if (!file || file.size > 2000000) {
      fail('Choose an automation file under 2 MB.');

      return;
    }

    try {
      const doc = JSON.parse(await file.text());

      if (running || capturing) {
        return;
      }

      add(doc, file.name);
      manual(true);
    } catch (error) {
      fail(error.message);
    }
  };

  find('#saveTake').onclick = async () => {
    const item = take();

    try {
      if (catalog.saving) {
        const saved = await request({op: 'save', automation: item.doc});
        item.status = 'Saved ' + saved.name;
        sync();

        return;
      }

      const link = document.createElement('a');
      const blob = new Blob([JSON.stringify(item.doc, null, 2)], {type: 'application/json'});
      link.href = URL.createObjectURL(blob);
      link.download = 'take.automation.json';
      link.click();
      setTimeout(() => URL.revokeObjectURL(link.href), 1000);
    } catch (error) {
      fail(error.message);
    }
  };

  for (const audition of catalog.auditions) {
    selectSource(audition.automation);
    add(structuredClone(audition.automation), audition.name, undefined, audition);
  }

  new ResizeObserver(draw).observe(graph);

  return {
    display, documentInUse,
    trim(reference) {
      const match = take()?.audition;

      if (!enabled() || !match || !find('#match').checked) {
        return 1;
      }

      return reference ? match.referenceGain : match.gain;
    },
    choose(index) {
      if (!find('#compare').hidden && shortcuts[index]) {
        shortcuts[index].click();
      }
    },
    nextBank() {
      if (banks.length > 1) {
        selectBank(banks[(banks.indexOf(activeBank()) + 1) % banks.length]);
      }
    },
    disarm() {
      if (current()) {
        current().enabled = false;
      }

      sync();
    },
    running(value) {
      running = value;
      sync();
    },
    tick(frame) {
      position.style.left = frame / performanceData().frames * 100 + '%';
      position.dataset.frame = frame;
    },
    begin(active) {
      if (active.record && performanceData().frames <= 60 * catalog.rate) {
        active.pcm = new Uint8Array(performanceData().frames * 8);
      }

      if (active.automation && active.first === 0 && take()?.pcm?.length) {
        active.comparison = take();
      }
    },
    packet(active, data) {
      const start = active.sent * 8;

      if (active.pcm) {
        active.pcm.set(new Uint8Array(data), start);
      }

      const item = active.comparison;

      if (!item) {
        return;
      }

      const bytes = new Uint8Array(data);
      const expected = item.pcm.subarray(start, start + bytes.length);
      const mismatch = expected.findIndex((b, i) => bytes[i] !== b);

      if (mismatch >= 0) {
        item.status = 'First change at frame ' + Math.floor((start + mismatch) / 8);
      } else if (start + data.byteLength >= item.pcm.byteLength) {
        const length = item.pcm.byteLength / 8;
        item.status = length.toLocaleString() + ' frames identical' +
          (length < item.doc.frames ? ' · partial take' : '') +
          (item.digest ? ' · PCM ' + item.digest.slice(0, 12) : '');
      } else {
        return;
      }

      active.comparison = undefined;
      sync();
    },
    finish(active, doc) {
      capturing = false;

      if (doc && count(doc)) {
        add(doc, undefined, active.pcm?.subarray(0, active.sent * 8));

        return;
      }

      sync();
      note.textContent = 'No slider changes captured.';
    },
  };
}
