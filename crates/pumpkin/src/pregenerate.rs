//! `--pregenerate`: fills a square around 0,0 with generated chunks.

use std::{
    sync::{Arc, atomic::Ordering},
    time::{Duration, Instant},
};

use pumpkin_core::{SHOULD_STOP, server::Server, world::World};
use pumpkin_data::dimension::Dimension;
use pumpkin_util::math::vector2::Vector2;
use pumpkin_world::level::Level;
use tokio::task::JoinSet;
use tracing::{info, warn};

/// Chunks requested at once. Enough to keep every generation thread busy.
const MAX_IN_FLIGHT: usize = 384;
/// Chunks are requested in tiles of this size, so neighbors share their dependencies.
const TILE: i32 = 16;
/// Requesting stops above this many loaded chunks until the server has saved and unloaded some.
const MAX_LOADED: usize = 12_000;
/// Chunks normally take a few seconds at most, even with a full queue on a slow machine.
const CHUNK_TIMEOUT: Duration = Duration::from_mins(2);

pub async fn run(server: &Arc<Server>, radius: u32, all_dimensions: bool) {
    let worlds = server.worlds.load_full();
    for world in worlds.iter() {
        if (all_dimensions || world.dimension == Dimension::OVERWORLD)
            && !pregenerate_world(world, radius).await
        {
            warn!("Pregeneration interrupted. Run the same command again to continue.");
            return;
        }
    }
    info!("Pregeneration finished.");
}

/// Returns `false` if the server was told to stop first.
async fn pregenerate_world(world: &Arc<World>, radius: u32) -> bool {
    let name = world.dimension.minecraft_name;
    let chunks = chunk_order(radius);
    let total = chunks.len();
    info!("Pregenerating {total} chunks in {name} ({radius} blocks around 0,0)...");

    let start = Instant::now();
    let mut last_report = start;
    let mut done = 0;
    let mut tasks = JoinSet::new();
    let mut remaining = chunks.into_iter();
    loop {
        if SHOULD_STOP.load(Ordering::Relaxed) {
            tasks.shutdown().await;
            return false;
        }
        while tasks.len() < MAX_IN_FLIGHT && world.level.loaded_chunk_count() < MAX_LOADED {
            let Some(pos) = remaining.next() else { break };
            let level = world.level.clone();
            tasks.spawn(async move { generate_chunk(&level, pos).await });
        }
        // The timeout keeps the stop check and the loaded chunk limit responsive.
        match tokio::time::timeout(Duration::from_millis(250), tasks.join_next()).await {
            Ok(Some(Ok(()))) => done += 1,
            Ok(Some(Err(error))) => warn!("A chunk failed to generate: {error}"),
            Ok(None) if remaining.len() == 0 => break,
            Ok(None) => tokio::time::sleep(Duration::from_millis(50)).await,
            Err(_) => {}
        }
        if last_report.elapsed() >= Duration::from_secs(5) {
            last_report = Instant::now();
            let rate = f64::from(done) / start.elapsed().as_secs_f64();
            info!(
                "{name}: {done}/{total} chunks ({:.1}%), {rate:.0} chunks/s",
                f64::from(done) * 100.0 / total as f64
            );
        }
    }
    info!(
        "{name}: {done}/{total} chunks in {:.1}s",
        start.elapsed().as_secs_f64()
    );
    done as usize == total
}

/// Asks again if a chunk takes far too long, so that one lost request can't hold up the whole run.
async fn generate_chunk(level: &Arc<Level>, pos: Vector2<i32>) {
    while tokio::time::timeout(CHUNK_TIMEOUT, level.get_or_fetch_chunk(pos, |_| ()))
        .await
        .is_err()
    {
        warn!("Chunk {}, {} is taking long, asking again", pos.x, pos.y);
    }
}

/// Every chunk that touches the square, nearest tiles first.
fn chunk_order(radius: u32) -> Vec<Vector2<i32>> {
    let radius = radius as i32;
    let (min, max) = ((-radius) >> 4, (radius - 1) >> 4);
    let mut chunks: Vec<_> = (min..=max)
        .flat_map(|x| (min..=max).map(move |z| Vector2::new(x, z)))
        .collect();
    chunks.sort_by_key(|pos| {
        let (x, z) = (pos.x.div_euclid(TILE), pos.y.div_euclid(TILE));
        // Tile -1 is as close to 0,0 as tile 0.
        let ring = x.max(-x - 1).max(z.max(-z - 1));
        (ring, x, z, pos.x, pos.y)
    });
    chunks
}

#[cfg(test)]
mod tests {
    use super::chunk_order;

    #[test]
    fn covers_the_square_once() {
        let chunks = chunk_order(320);
        assert_eq!(chunks.len(), 40 * 40);
        let unique: std::collections::HashSet<_> = chunks.iter().map(|c| (c.x, c.y)).collect();
        assert_eq!(unique.len(), chunks.len());
        assert!(
            chunks
                .iter()
                .all(|c| (-20..20).contains(&c.x) && (-20..20).contains(&c.y))
        );
    }
}
