// SPDX-License-Identifier: GPL-3.0-only
// Injected into Horizon's CPU LOD module. Read existing immutable samples only.
use std::{collections::BTreeMap, sync::Arc};

// Nov 22: `Lod::ready` values are `Arc<TileColumns>`, a crate-private compact
// store, so columns are resampled per cell through `Lod::surface` instead of
// read directly. Each rebuilt `Vec<Column>` is cached against its tile's
// `TileColumns` pointer so a resampled tile re-submits while an unchanged one
// keeps the pointer the caller's `known` map deduplicates by.
static CACHE: std::sync::Mutex<
    BTreeMap<(i32, i32, u8), (usize, Arc<Vec<horizon_client::lod::Column>>)>,
> = std::sync::Mutex::new(BTreeMap::new());

pub fn priority(
    x: i32,
    z: i32,
    level: u8,
    focus: [f64; 2],
    span: [f64; 2],
) -> (bool, std::cmp::Reverse<u8>, u64, i32, i32) {
    let size = (16_i64 << level.min(22)) as f64;
    let dx = (focus[0] - (f64::from(x) + 0.5) * size).abs() - size / 2.;
    let dz = (focus[1] - (f64::from(z) + 0.5) * size).abs() - size / 2.;
    (
        dx > span[0] / 2. || dz > span[1] / 2.,
        std::cmp::Reverse(level),
        (dx.max(0.).powi(2) + dz.max(0.).powi(2)) as u64,
        x,
        z,
    )
}

pub fn snapshots(
    lod: &horizon_client::lod::Lod,
    known: &BTreeMap<(i32, i32, u8), usize>,
    focus: [f64; 2],
    span: [f64; 2],
    limit: usize,
) -> Vec<(
    horizon_client::lod::TileKey,
    Arc<Vec<horizon_client::lod::Column>>,
)> {
    use horizon_client::lod::{Column, TileKey};
    let limit = limit.min(8);
    if limit == 0 {
        return Vec::new();
    }
    let mut cache = CACHE.lock().unwrap();
    cache.retain(|&(x, z, level), _| {
        lod.ready.contains_key(&TileKey { x, z, level })
    });
    let mut available: Vec<_> = lod
        .ready
        .iter()
        .filter_map(|(key, tile)| {
            let id = (key.x, key.z, key.level);
            let source_ptr = Arc::as_ptr(tile) as usize;
            let built = match cache.get(&id) {
                Some((ptr, columns)) if *ptr == source_ptr => Arc::clone(columns),
                _ => {
                    let [ox, _, oz] = key.origin();
                    let stride = (key.size() / 16).max(1);
                    let mut sampled = Vec::with_capacity(16 * 16);
                    let mut any = false;
                    for cz in 0..16i32 {
                        for cx in 0..16i32 {
                            let surface = lod.surface(
                                ox + (cx * stride + stride / 2),
                                oz + (cz * stride + stride / 2),
                            );
                            any |= surface.is_some();
                            sampled.push(Column::from_surface(surface));
                        }
                    }
                    if !any {
                        return None;
                    }
                    let built = Arc::new(sampled);
                    cache.insert(id, (source_ptr, Arc::clone(&built)));
                    built
                }
            };
            if known.get(&id).copied() == Some(Arc::as_ptr(&built) as usize) {
                return None;
            }
            Some((priority(key.x, key.z, key.level, focus, span), *key, built))
        })
        .collect();
    if available.len() > limit {
        available.select_nth_unstable_by_key(limit, |v| v.0);
        available.truncate(limit);
    }
    available.sort_unstable_by_key(|v| v.0);
    available
        .into_iter()
        .take(limit)
        .map(|(_, key, columns)| (key, columns))
        .collect()
}
