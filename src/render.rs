// SPDX-License-Identifier: GPL-3.0-only
// Horizon owns presentation, including its GUI-only path, safe area and glyph uploads.
fn render_map_only(game: &mut crate::game::Game<'_>) {
    let opaque = crate::game::reworked_maps::covers_world(game)
        && game.integrated_starting.is_none()
        && game.pending_entry.is_none()
        && game.pack_reload.is_none()
        && game.screenshot_sequence.is_none()
        && !game.remote_loading()
        && game.renderer.is_some();
    ::xaero_minimap::prepare_map_frame(opaque);
    // GUI-only frames skip world camera extraction, including listener positioning.
    if opaque
        && let Some((camera, yaw, pitch)) = game.camera_view(game.clock.camera_fraction() as f32)
    {
        game.audio.set_listener(camera.to_array(), yaw, pitch);
    }
}
