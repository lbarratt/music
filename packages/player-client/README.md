# @music/player-client

A private TypeScript package for the [local player](../../docs/bridge.md). It speaks one ordered, bidirectional Connect WebSocket RPC on the same loopback origin. The Rust executable embeds the compiled ES module. Running the player needs no separate JavaScript server.

```ts
import {exchange} from '@music/player-client';

const request = exchange(location.href);
const catalog = await request({op: 'catalog'});
const stages = catalog.chains[0].stages;

const {session} = await request({
  op: 'start',
  performance: 0,
  chain: 0,
  bypass: stages.map(() => false),
  values: stages.map(stage => stage.controls.map(control => control.value)),
  reference: false,
  looping: true,
  offset: 0,
});

const {frame, value} = await request({
  op: 'automate',
  session,
  stage: 1,
  control: 0,
  value: 0.65,
});

const pcm = await request({op: 'pull', session});

await request({op: 'stop', session});
```

To record, set `record: true`, `looping: false`, `reference: false` and `offset: 0` on Start. Use Automate during playback. Keep the `recording` returned by Stop. Pass that typed document as `automation` to a fresh Start for replay. The host uses the document's initial values and bypass flags. Record and replay are mutually exclusive. If `catalog.saving` is true, `request({op: 'save', automation})` returns a new server-assigned filename. See [gesture editing and offline replay](../../docs/bridge.md#record-edit-and-replay).

Stage and control indexes refer to the original catalog, including bypassed slots. Omitting `frame` requests the next writable frame. Supplying `frame: 0` explicitly requests the beginning. An empty audio buffer denotes the end of a finite phrase. Callers can abort interest in a response using an AbortSignal. The client still consumes that reply to preserve ordering.

Bazel builds the module and declarations from the pnpm lockfile. Run `bazel test //packages/player-client:exchange_test`. For local TypeScript or direct Cargo work, run `pnpm install --frozen-lockfile --ignore-scripts` then `pnpm test` at the repository root. The beta Live extension stays in its existing npm environment.

The codec and [Rust bindings](../../crates/bridge/src/wire.rs) are handwritten for [player.proto](../../crates/bridge/player.proto). Keep field numbers stable. Update the schema, both bindings and their interoperability tests together. The browser handles Connect metadata and status separately from binary Protobuf application messages.
