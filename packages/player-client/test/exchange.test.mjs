import assert from 'node:assert/strict';
import {test} from 'node:test';
import {exchange} from '../dist/index.mjs';

function harness() {
  const sent = [];
  const sockets = [];

  class Socket {
    static OPEN = 1;
    readyState = 0;

    constructor(url, protocol) {
      assert.equal(url.href, 'ws://127.0.0.1:5540/private/music.v1.Player/Exchange');
      assert.equal(protocol, 'connectrpc.1+proto');
      sockets.push(this);
    }

    send(bytes) {
      sent.push(bytes);
    }

    close() {
      this.readyState = 3;
    }
  }

  const request = exchange('http://127.0.0.1:5540/private/', Socket);
  const [socket] = sockets;

  function open() {
    socket.readyState = Socket.OPEN;
    socket.onopen();
    assert.equal(sent.shift(), 'M[]');
    socket.onmessage({data: 'M[]'});
  }

  function reply(...bytes) {
    socket.onmessage({data: Uint8Array.of(66, ...bytes).buffer});
  }

  return {sent, request, open, reply};
}

test('start matches the Rust fixture, including an empty stage and looping', async () => {
  const {sent, request, open, reply} = harness();

  const pending = request({
    op: 'start', performance: 1, chain: 0, bypass: [false, true],
    values: [[], [.5]], reference: false, offset: 178965, looping: true,
  });

  open();

  assert.deepEqual([...sent[0]], [
    66, 18, 32, 8, 1, 16, 0, 26, 2, 0, 1, 34, 2, 10, 0, 34, 10, 10, 8,
    0, 0, 0, 0, 0, 0, 224, 63, 40, 0, 48, 149, 246, 10, 56, 1,
  ]);

  reply(18, 4, 8, 5, 16, 99);
  assert.deepEqual(await pending, {session: 5, frames: 99, latency: 0});
});

test('a live edit and frame zero stay distinct with full-width session IDs', async () => {
  const {sent, request, open, reply} = harness();
  open();

  const edit = {op: 'automate', session: (1n << 64n) - 1n, stage: 1, control: 0, value: .5};
  const live = request(edit);
  const scheduled = request({...edit, frame: 0});

  assert.deepEqual([...sent[0].slice(3)], [
    8, 255, 255, 255, 255, 255, 255, 255, 255, 255, 1, 16, 1, 24, 0,
    33, 0, 0, 0, 0, 0, 0, 224, 63,
  ]);

  assert.deepEqual([...sent[1].slice(3)], [...sent[0].slice(3), 40, 0]);
  reply(26, 11, 8, 37, 17, 0, 0, 0, 0, 0, 0, 224, 63);
  reply(58, 4, ...new TextEncoder().encode('late'));

  assert.deepEqual(await live, {frame: 37, value: .5});
  await assert.rejects(scheduled, /late/);
  await assert.rejects(request({...edit, value: NaN}), /finite/);
  await assert.rejects(request({...edit, frame: -1}), /out of range/);

  const end = request({op: 'pull', session: 2});
  reply(34, 0);
  assert.equal((await end).byteLength, 0);
});

test('aborted pulls still consume their own reply and protocol failures close the stream', async () => {
  const {request, open, reply} = harness();
  const abort = new AbortController();
  open();

  const stale = request({op: 'pull', session: 1}, abort.signal);
  abort.abort();
  const fresh = request({op: 'pull', session: 2});

  reply(34, 0);
  reply(34, 2, 1, 2);

  await assert.rejects(stale, {name: 'AbortError'});
  assert.deepEqual([...new Uint8Array(await fresh)], [1, 2]);

  const catalog = request({op: 'catalog'});
  reply(10, 8, 0);
  await assert.rejects(catalog, /Truncated/);
  await assert.rejects(request({op: 'shutdown'}), /Truncated/);
});

test('reject remote origins before opening a socket', () => {
  assert.throws(() => exchange('https://example.com/', class {}), /local player/);
});

test('catalog decodes stage cues and supplies defaults for missing lists', async () => {
  const {request, open, reply} = harness();
  open();

  const pending = request({op: 'catalog'});

  // One chain with a single stage, a cue and no exposed sliders.
  reply(10, 17, 8, 128, 247, 2, 26, 11, 18, 9, 26, 7, 10, 1, 65, 18, 2, 66, 67);

  assert.deepEqual(await pending, {
    saving: false,
    auditions: [],
    rate: 48000,
    performances: [],
    chains: [{
      name: '',
      stages: [{name: '', controls: [], cues: [{performance: 'A', name: 'BC', frame: 0}]}],
    }],
  });
});

test('catalog preserves a fractional Arrangement origin and defaults to beat zero', async () => {
  const {request, open, reply} = harness();
  open();

  const pending = request({op: 'catalog'});
  const origin = new DataView(new ArrayBuffer(8));
  origin.setFloat64(0, 262.25, true);
  reply(10, 13, 18, 9, 49, ...new Uint8Array(origin.buffer), 18, 0);

  assert.deepEqual((await pending).performances.map(p => p.startBeat), [262.25, 0]);
});

test('record, stop, replay and save share a typed frame-domain take', async () => {
  const {request, sent, open, reply} = harness();
  open();

  const start = {
    op: 'start', performance: 0, chain: 0, bypass: [false], values: [[0.5]],
    reference: false, offset: 0,
  };

  const recording = request({...start, record: true});
  assert.deepEqual([...sent.shift().slice(-2)], [64, 1]);
  reply(18, 4, 8, 1, 16, 99);
  assert.equal((await recording).session, 1);

  const stopped = request({op: 'stop', session: 1});
  sent.shift();

  // A Prost-compatible message with omitted defaults, including parameter
  // ID zero, bypass false, and a point at the first sample with value zero.
  const doc = [
    8, 1, 18, 1, 65, 26, 1, 66, 32, 128, 247, 2, 40, 99,
    50, 19, 10, 1, 67, 26, 14, 10, 1, 68, 25, 0, 0, 0, 0, 0, 0, 224, 63, 34, 0,
  ];

  reply(42, doc.length + 2, 10, doc.length, ...doc);
  const {recording: automation} = await stopped;

  assert.deepEqual(automation, {
    version: 1, performance: 'A', chain: 'B', rate: 48000, frames: 99,
    stages: [{
      name: 'C', bypass: false,
      controls: [{name: 'D', id: 0, initial: .5, points: [{frame: 0, value: 0}]}],
    }],
  });

  const catalog = request({op: 'catalog'});
  sent.shift();

  const entry = [
    10, 1, 67, 18, doc.length, ...doc,
    25, 0, 0, 0, 0, 0, 0, 240, 63,
    33, 0, 0, 0, 0, 0, 0, 224, 63,
  ];

  reply(10, entry.length + 2, 42, entry.length, ...entry);
  assert.deepEqual((await catalog).auditions, [{name: 'C', automation, gain: 1, referenceGain: .5}]);

  const save = request({op: 'save', automation});
  const saved = sent.shift();
  assert.equal(saved[1], 66);
  reply(66, 3, 10, 1, 65);
  assert.deepEqual(await save, {name: 'A'});

  const replay = request({...start, automation});
  const replayBytes = sent.shift();
  const data = saved.subarray(3);

  assert.deepEqual([...replayBytes.slice(-data.length - 2)], [74, data.length, ...data]);
  reply(18, 4, 8, 2, 16, 99);
  assert.equal((await replay).session, 2);
});
