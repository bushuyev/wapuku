use wasm_bindgen::prelude::*;

pub mod allocator;
#[cfg(all(target_arch = "wasm32", target_feature = "atomics"))]
pub mod pool;

// The older WebGPU frontend still uses its own closure-based protocol.
#[cfg(feature = "legacy-ui")]
pub mod workers;
#[cfg(feature = "legacy-ui")]
pub use workers::run_in_pool;

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = console)]
    pub fn log(s: &str);
}
