# Client map

`src/lib.rs` registers controls, preferences and Horizon callbacks.
`src/key.rs` opens the map or waypoint screen. `src/client.rs` owns the
screen state and sends terrain snapshots to the worker in `src/runtime.rs`.
`src/packet.rs` observes vanilla chunk arrivals and player deaths.
`src/compat.rs` adapts Horizon settings and chunks. The client stores map
data under its own `xaero_minimap` directory in the active instance.

`src/render.rs` checks whether the selected screen covers the world and
keeps the positional audio listener current. The SDK's `render_frame`
callback requests a GUI-only frame for an opaque map. Horizon handles HUD
layout, safe areas and presentation on every platform. The LOD and picture
adapters require the matching staged SDK's exposed renderer internals.

Run `cargo test --offline --lib` with that SDK available. In an isolated
development instance, validate all hooks with
`horizon-launcher native-build --trust-native-code .`. Check the map,
waypoints, text entry, dimension changes and disconnects in an approved
client run. Never use a player's map data for tests.
