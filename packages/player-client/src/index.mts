// Public types use plain arrays for the host's parallel stage lists. The
// transport encodes these as music.v1 messages, including empty stage rows.
export type Session = number | bigint;

export interface Note {
  pitch: number;
  velocity: number;
  start: number;
  duration: number;
}

export interface Performance {
  name: string;
  frames: number;
  bpm: number;
  ppq: number;
  startBeat: number;
  notes: Note[];
}

export interface Stage {
  name: string;
  controls: {name: string; value: number}[];
  cues: {performance: string; name: string; frame: number}[];
}

export interface Point {
  frame: number;
  value: number;
}

export interface Lane {
  name: string;
  id: number;
  initial: number;
  points: Point[];
}

export interface Automation {
  version: number;
  performance: string;
  chain: string;
  rate: number;
  frames: number;
  stages: {name: string; bypass: boolean; controls: Lane[]}[];
}

export interface Audition {
  name: string;
  automation: Automation;
  gain: number;
  referenceGain: number;
}

export interface Catalog {
  auditions: Audition[];
  saving: boolean;
  rate: number;
  performances: Performance[];
  chains: {name: string; stages: Stage[]}[];
}

export interface Start {
  op: 'start';
  performance: number;
  chain: number;
  bypass: boolean[];
  values: number[][];
  reference: boolean;
  offset: number;
  looping?: boolean;
  record?: boolean;
  automation?: Automation;
}

export interface Automate {
  op: 'automate';
  session: Session;
  stage: number;
  control: number;
  value: number;
  /** Omit for the first writable sample. Frame zero is an explicit time. */
  frame?: number;
}

export type Command =
  | Start
  | Automate
  | {op: 'catalog'}
  | {op: 'pull'; session: Session}
  | {op: 'stop'; session: Session}
  | {op: 'shutdown'}
  | {op: 'save'; automation: Automation};

export interface Replies {
  catalog: Catalog;
  start: {session: Session; frames: number; latency: number};
  automate: {frame: number; value: number};
  pull: ArrayBuffer;
  stop: {recording?: Automation};
  save: {name: string};
  shutdown: Record<string, never>;
}

export type Request = <T extends Command>(body: T, signal?: AbortSignal) => Promise<Replies[T['op']]>;

interface Pending {
  bytes: Uint8Array<ArrayBuffer>;
  tag: number;
  resolve: (value: unknown) => void;
  reject: (error: unknown) => void;
}

type Schema = [name: string, type: 0 | 1 | 2 | 'bool' | Schema | {single: Schema}][];
type Field = [number, 0, Session] | [number, 1 | 2 | 5, Uint8Array];

// One ordered Connect WebSocket RPC. The page embeds this module directly,
// so it needs no network imports, asset server or browser build step.
export function exchange(page: URL | string, Socket = WebSocket): Request {
  const base = new URL(page);

  if (base.protocol !== 'http:' || base.hostname !== '127.0.0.1' ||
      (typeof location !== 'undefined' && location.origin !== base.origin)) {
    throw Error('Expected the local player origin.');
  }

  const url = new URL('music.v1.Player/Exchange', base);
  url.protocol = 'ws:';

  const socket = new Socket(url, 'connectrpc.1+proto');
  socket.binaryType = 'arraybuffer';

  const decoder = new TextDecoder('utf-8', {fatal: true});
  const queue: Pending[] = [];
  let failure: unknown;

  // Commands and their corresponding replies share tags 1–6 in player.proto.
  const operations = ['catalog', 'start', 'automate', 'pull', 'stop', 'shutdown', undefined, 'save'];

  function uint(value: Session, bits = 64) {
    if (typeof value !== 'bigint' && !Number.isSafeInteger(value)) {
      throw Error('Expected an exact unsigned integer.');
    }

    let n = BigInt(value);

    if (BigInt.asUintN(bits, n) !== n) {
      throw Error('Integer out of range.');
    }

    const bytes = [];

    while (n >= 128n) {
      bytes.push(128 | Number(n & 127n));
      n >>= 7n;
    }

    bytes.push(Number(n));

    return bytes;
  }

  function bool(value: boolean) {
    if (typeof value !== 'boolean') {
      throw Error('Expected a boolean.');
    }

    return Number(value);
  }

  function doubles(values: number[]) {
    const view = new DataView(new ArrayBuffer(8 * values.length));

    values.forEach((value, index) => {
      if (!Number.isFinite(value)) {
        throw Error('Expected a finite control value.');
      }

      view.setFloat64(index * 8, value, true);
    });

    return new Uint8Array(view.buffer);
  }

  function nested(tag: number, bytes: number[] | Uint8Array) {
    return [(tag << 3) | 2, ...uint(bytes.length), ...bytes];
  }

  // One phrase, with at most 2,048 confirmed writes across all controls.
  function encodeTake(doc: Automation) {
    const encoder = new TextEncoder();
    const text = (tag: number, value: string) => nested(tag, encoder.encode(value));
    const points = doc.stages.flatMap(stage => stage.controls)
      .reduce((sum, lane) => sum + lane.points.length, 0);

    if (points > 2048) {
      throw Error('A take can contain up to 2,048 points.');
    }

    const bytes = [
      8, ...uint(doc.version, 32), ...text(2, doc.performance), ...text(3, doc.chain),
      32, ...uint(doc.rate, 32), 40, ...uint(doc.frames),
    ];

    for (const stage of doc.stages) {
      const row = [...text(1, stage.name), 16, bool(stage.bypass)];

      for (const lane of stage.controls) {
        const controls = [
          ...text(1, lane.name), 16, ...uint(lane.id, 32), 25, ...doubles([lane.initial]),
        ];

        for (const point of lane.points) {
          controls.push(...nested(4, [8, ...uint(point.frame), 17, ...doubles([point.value])]));
        }

        row.push(...nested(3, controls));
      }

      bytes.push(...nested(6, row));
    }

    if (bytes.length > 60000) {
      throw Error('Take exceeds the transport limit.');
    }

    return bytes;
  }

  function frame(body: Command, tag: number) {
    const data: number[] = [];

    switch (body.op) {
      case 'start':
        data.push(8, ...uint(body.performance, 32), 16, ...uint(body.chain, 32));
        data.push(...nested(3, body.bypass.map(bool)));

        for (const row of body.values) {
          data.push(...nested(4, nested(1, doubles(row))));
        }

        data.push(40, bool(body.reference), 48, ...uint(body.offset), 56, bool(body.looping ?? false));

        if (body.record) {
          data.push(64, 1);
        }

        if (body.automation) {
          data.push(...nested(9, encodeTake(body.automation)));
        }

        break;

      case 'save':
        data.push(...encodeTake(body.automation));

        break;

      case 'automate':
        data.push(8, ...uint(body.session), 16, ...uint(body.stage, 32), 24, ...uint(body.control, 32));
        data.push(33, ...doubles([body.value]));

        if (body.frame !== undefined) {
          data.push(40, ...uint(body.frame));
        }

        break;

      case 'pull':
      case 'stop':
        data.push(8, ...uint(body.session));

        break;

      case 'catalog':
      case 'shutdown':
        break;

      default:
        throw Error('Unknown player command.');
    }

    const packet = new Uint8Array([0x42, ...nested(tag, data)]);

    if (packet.length > 65537) {
      throw Error('Player command too large.');
    }

    return packet;
  }

  // Read only the wire types in player.proto. Keep uint64 exact even when a
  // session identifier exceeds the range of consecutive JavaScript integers.
  function* fields(bytes: Uint8Array): Generator<Field> {
    let offset = 0;

    function varint() {
      let n = 0n;

      for (let shift = 0n; shift <= 63n && offset < bytes.length; shift += 7n) {
        const byte = bytes[offset++];

        if (shift === 63n && byte > 1) {
          break;
        }

        n |= BigInt(byte & 127) << shift;

        if (byte < 128) {
          return n > Number.MAX_SAFE_INTEGER ? n : Number(n);
        }
      }

      throw Error('Invalid Protobuf integer.');
    }

    while (offset < bytes.length) {
      const key = varint();

      if (typeof key !== 'number' || key < 8 || key > 0xffffffff) {
        throw Error('Invalid Protobuf field.');
      }

      const tag = key >>> 3;
      const kind = key & 7;

      if (kind === 0) {
        yield [tag, kind, varint()];

        continue;
      }

      if (kind !== 1 && kind !== 2 && kind !== 5) {
        throw Error('Unsupported Protobuf wire type.');
      }

      const size = kind === 2 ? varint() : (kind === 1 ? 8 : 4);

      if (typeof size !== 'number' || size > bytes.length - offset) {
        throw Error('Truncated Protobuf field.');
      }

      const value = bytes.subarray(offset, offset + size);
      offset += size;

      yield [tag, kind, value];
    }
  }

  // The array index plus one is the field number. An array of fields marks
  // a repeated nested message, including empty controls or empty note lists.
  const note: Schema = [['pitch', 0], ['velocity', 0], ['start', 0], ['duration', 0]];
  const take: Schema = [
    ['name', 2], ['frames', 0], ['bpm', 1], ['ppq', 0], ['notes', note], ['startBeat', 1],
  ];
  const control: Schema = [['name', 2], ['value', 1]];
  const cue: Schema = [['performance', 2], ['name', 2], ['frame', 0]];
  const stage: Schema = [['name', 2], ['controls', control], ['cues', cue]];
  const chain: Schema = [['name', 2], ['stages', stage]];
  const started: Schema = [['session', 0], ['frames', 0], ['latency', 0]];
  const applied: Schema = [['frame', 0], ['value', 1]];
  const point: Schema = [['frame', 0], ['value', 1]];
  const lane: Schema = [['name', 2], ['id', 0], ['initial', 1], ['points', point]];
  const strip: Schema = [['name', 2], ['bypass', 'bool'], ['controls', lane]];

  const document: Schema = [
    ['version', 0], ['performance', 2], ['chain', 2], ['rate', 0], ['frames', 0], ['stages', strip],
  ];

  const audition: Schema = [
    ['name', 2], ['automation', {single: document}], ['gain', 1], ['referenceGain', 1],
  ];

  const catalog: Schema = [
    ['rate', 0], ['performances', take], ['chains', chain], ['saving', 'bool'], ['auditions', audition],
  ];

  const stopped: Schema = [['recording', {single: document}]];
  const saved: Schema = [['name', 2]];
  const schemas: Schema[] = [[], catalog, started, applied, [], stopped, [], [], saved];

  function read(schema: Schema, bytes: Uint8Array): Record<string, unknown> {
    const output: Record<string, unknown> = {};

    for (const [name, type] of schema) {
      if (typeof type === 'object') {
        if (Array.isArray(type)) {
          output[name] = [];
        }

        continue;
      }

      output[name] = type === 'bool' ? false : (type === 2 ? '' : 0);
    }

    for (const [tag, kind, value] of fields(bytes)) {
      if (tag > schema.length) {
        continue;
      }

      const [name, type] = schema[tag - 1];

      const expected = typeof type === 'object' ? 2 : (type === 'bool' ? 0 : type);

      if (kind !== expected) {
        throw Error('Incorrect Protobuf field type.');
      }

      if (kind === 0) {
        output[name] = type === 'bool' ? Boolean(value) : value;
      } else if (Array.isArray(type)) {
        (output[name] as unknown[]).push(read(type, value));
      } else if (typeof type === 'object') {
        output[name] = read(type.single, value);
      } else if (type === 2) {
        output[name] = decoder.decode(value);
      } else {
        output[name] = new DataView(value.buffer, value.byteOffset, 8).getFloat64(0, true);
      }
    }

    return output;
  }

  function unpack(buffer: ArrayBuffer, expected: number) {
    const bytes = new Uint8Array(buffer);

    if (bytes[0] !== 0x42) {
      throw Error('Expected a Connect response body.');
    }

    const parts = [...fields(bytes.subarray(1))];

    if (parts.length !== 1 || parts[0][1] !== 2) {
      throw Error('Invalid player reply.');
    }

    const [tag, , payload] = parts[0];

    if (tag === 7) {
      return {error: Error(decoder.decode(payload))};
    }

    if (tag !== expected) {
      throw Error('Out-of-order player reply.');
    }

    const value = tag === 4
      ? payload.slice().buffer
      : read(schemas[tag], payload);

    return {value};
  }

  function fail(error: unknown) {
    failure ??= error;

    for (const item of queue.splice(0)) {
      item.reject(failure);
    }

    if (socket.readyState === Socket.OPEN) {
      socket.close();
    }
  }

  socket.onopen = () => {
    socket.send('M[]');

    for (const item of queue) {
      socket.send(item.bytes);
    }
  };

  socket.onmessage = ({data}) => {
    try {
      if (typeof data === 'string') {
        if (data.startsWith('M')) {
          return;
        }

        const status = JSON.parse(data.slice(1));
        fail(Error(status.error?.message || 'Host stopped.'));

        return;
      }

      const item = queue[0];

      if (!item) {
        throw Error('Unexpected player response.');
      }

      const {error, value} = unpack(data, item.tag);
      queue.shift();

      if (error) {
        item.reject(error);

        return;
      }

      item.resolve(value);
    } catch (error) {
      fail(error);
    }
  };

  socket.onclose = () => fail(Error('Host disconnected. Reopen the player to reconnect.'));
  socket.onerror = () => fail(Error('Cannot reach the local VST3 host.'));

  return async <T extends Command,>(body: T, signal?: AbortSignal) => {
    if (failure) {
      throw failure;
    }

    signal?.throwIfAborted();

    const tag = operations.indexOf(body.op) + 1;
    const bytes = frame(body, tag);

    // Always consume the ordered reply, even when playback has moved on.
    const result = await new Promise((resolve, reject) => {
      queue.push({resolve, reject, bytes, tag});

      try {
        if (socket.readyState === Socket.OPEN) {
          socket.send(bytes);
        }
      } catch (error) {
        fail(error);
      }
    });

    signal?.throwIfAborted();

    return result as Replies[T['op']];
  };
}
