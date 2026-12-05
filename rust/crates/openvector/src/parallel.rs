//! Worker-thread policy for the engine's data-parallel stages.
//!
//! The parallel stages are the ones whose items are independent and whose
//! results are collected back in input order, so the exported vectors stay
//! bit-for-bit what the sequential engine produced. The pool is sized from the
//! host: `OPENVECTOR_THREADS`, then `RAYON_NUM_THREADS`, then
//! `available_parallelism`. A host with one usable CPU never builds a pool, so
//! a 1–2 vCPU assistant pays no scheduling overhead and runs the sequential
//! code path unchanged. WASI builds keep that sequential path as well.
use std::sync::OnceLock;

/// Environment variable that overrides the worker count for every embedder.
pub const THREADS_ENV: &str = "OPENVECTOR_THREADS";
/// Rayon's own variable, honoured when it is set and `OPENVECTOR_THREADS` is not.
pub const RAYON_THREADS_ENV: &str = "RAYON_NUM_THREADS";

static RESOLVED: OnceLock<usize> = OnceLock::new();
#[cfg(not(target_os = "wasi"))]
static POOL: OnceLock<Option<rayon::ThreadPool>> = OnceLock::new();

fn environment_threads() -> Option<usize> {
    [THREADS_ENV, RAYON_THREADS_ENV].into_iter().find_map(|name| {
        std::env::var(name).ok()?.trim().parse::<usize>().ok().filter(|&n| n > 0)
    })
}

fn resolved() -> usize {
    *RESOLVED.get_or_init(|| environment_threads().unwrap_or_else(|| {
        std::thread::available_parallelism().map(|value| value.get()).unwrap_or(1)
    }))
}

/// Worker threads the parallel stages use. `1` means the engine stays sequential.
pub fn threads() -> usize { resolved() }

/// Visit two equal-length slices by index and collect the results in index order.
///
/// A worker visits each index once and its result keeps that index, so callers
/// that write into preallocated per-item buffers and merge the collected values
/// in order keep the sequential result exactly.
#[cfg(not(target_os = "wasi"))]
pub(crate) fn map_pair<A, B, R>(first: &[A], second: &mut [B], visit: impl Fn(usize, &A, &mut B) -> R + Sync + Send) -> Vec<R>
where A: Sync, B: Send, R: Send {
    use rayon::prelude::*;
    match pool() {
        Some(pool) => pool.install(|| second.par_iter_mut().zip(first.par_iter()).enumerate().map(|(index, (second, first))| visit(index, first, second)).collect()),
        None => second.iter_mut().zip(first.iter()).enumerate().map(|(index, (second, first))| visit(index, first, second)).collect(),
    }
}

#[cfg(target_os = "wasi")]
pub(crate) fn map_pair<A, B, R>(first: &[A], second: &mut [B], visit: impl Fn(usize, &A, &mut B) -> R + Sync + Send) -> Vec<R>
where A: Sync, B: Send, R: Send {
    second.iter_mut().zip(first.iter()).enumerate().map(|(index, (second, first))| visit(index, first, second)).collect()
}

#[cfg(not(target_os = "wasi"))]
fn pool() -> Option<&'static rayon::ThreadPool> {
    POOL.get_or_init(|| {
        let count = resolved();
        if count <= 1 { return None; }
        rayon::ThreadPoolBuilder::new().num_threads(count).thread_name(|index| format!("openvector-{index}")).build().ok()
    }).as_ref()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn map_pair_visits_every_index_once_and_keeps_input_order() {
        let items: Vec<u32> = (0..97).collect();
        let mut slots = vec![0u32; items.len()];
        let seen = map_pair(&items, &mut slots, |index, item, slot| { *slot = *item * 2; (index, *item) });
        assert_eq!(slots, items.iter().map(|item| item * 2).collect::<Vec<_>>());
        assert_eq!(seen, items.iter().enumerate().map(|(index, item)| (index, *item)).collect::<Vec<_>>());
    }

    #[test]
    fn threads_are_never_below_one() {
        assert!(threads() >= 1);
    }
}
