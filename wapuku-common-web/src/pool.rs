//! Shared-memory bootstrap. Only Web Workers may block on Rayon or the channel.
use crossbeam_channel::{unbounded, Receiver, Sender};
use rayon::{ThreadBuilder, ThreadPoolBuilder};
use std::sync::LazyLock;
use wasm_bindgen::prelude::*;

static THREADS: LazyLock<(Sender<ThreadBuilder>, Receiver<ThreadBuilder>)> =
    LazyLock::new(unbounded);

#[wasm_bindgen]
pub fn worker_module() -> JsValue {
    wasm_bindgen::module()
}

/// Called once on the coordinator before any Polars operation. On wasm32
/// Polars delegates its parallel work to Rayon's global registry.
#[wasm_bindgen]
pub fn init_pool(threads: usize) -> Result<usize, JsValue> {
    if threads == 0 {
        return Err(JsValue::from_str("Expected at least one Rayon worker"));
    }
    ThreadPoolBuilder::new()
        .num_threads(threads)
        .spawn_handler(|thread| {
            THREADS
                .0
                .send(thread)
                .map_err(|_| std::io::Error::other("worker channel closed"))
        })
        .build_global()
        .map_err(|e| JsValue::from_str(&e.to_string()))?;

    // Check that every worker can execute work before accepting UI requests.
    Ok(rayon::broadcast(|_| ()).len())
}

#[wasm_bindgen]
pub fn init_worker() {
    THREADS.1.recv().expect("Rayon thread").run();
}
