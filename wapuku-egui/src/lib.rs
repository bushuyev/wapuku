#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]

#[cfg(target_arch = "wasm32")]
use std::alloc::System;
#[cfg(target_arch = "wasm32")]
use std::cell::RefCell;
#[cfg(target_arch = "wasm32")]
use std::rc::Rc;
#[cfg(target_arch = "wasm32")]
use std::sync::atomic::{AtomicUsize, Ordering};

#[cfg(target_arch = "wasm32")]
use log::debug;

#[cfg(target_arch = "wasm32")]
pub use wapuku_common_web::allocator::tracing::*;
#[cfg(target_arch = "wasm32")]
mod engine;
#[cfg(all(target_arch = "wasm32", target_feature = "atomics"))]
pub use wapuku_common_web::pool;
#[cfg(target_arch = "wasm32")]
use wasm_bindgen::prelude::*;

#[cfg(target_arch = "wasm32")]
use app::ActionRs;
#[cfg(target_arch = "wasm32")]
pub use app::WapukuApp;

#[cfg(target_arch = "wasm32")]
use crate::app::WapukuAppModel;

#[cfg(target_arch = "wasm32")]
mod app;
#[cfg(target_arch = "wasm32")]
mod model_views;
#[cfg(target_arch = "wasm32")]
mod edit_models;

#[cfg(not(target_arch = "wasm32"))]
pub struct WapukuApp;
#[cfg(not(target_arch = "wasm32"))]
pub struct WapukuAppModel;
#[cfg(not(target_arch = "wasm32"))]
pub enum ActionRq {}
#[cfg(not(target_arch = "wasm32"))]
pub enum ActionRs {}

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = console)]
    pub fn log(s: &str);
}

#[cfg(target_arch = "wasm32")]
static TOTAL_MEM:f32 = 50000.0 * 65536.0;

#[cfg(target_arch = "wasm32")]
static ALLOCATED:AtomicUsize = AtomicUsize::new(0);

#[cfg(target_arch = "wasm32")]
#[no_mangle]
#[allow(unused)]
pub extern "C" fn on_alloc(size: usize, align: usize, pointer: *mut u8) {
    ALLOCATED.fetch_add(size, Ordering::Relaxed);
}

#[cfg(target_arch = "wasm32")]
#[no_mangle]
#[allow(unused)]
pub extern "C" fn on_dealloc(size: usize, align: usize, pointer: *mut u8) {
    ALLOCATED.fetch_sub(size, Ordering::Relaxed);
}


#[cfg(target_arch = "wasm32")]
#[no_mangle]
#[allow(unused)]
pub extern "C" fn on_alloc_zeroed(size: usize, align: usize, pointer: *mut u8) {
    ALLOCATED.fetch_add(size, Ordering::Relaxed);
}

#[cfg(target_arch = "wasm32")]
#[no_mangle]
#[allow(unused)]
pub extern "C" fn on_realloc(
    old_pointer: *mut u8,
    new_pointer: *mut u8,
    old_size: usize,
    new_size: usize,
    align: usize,
) {
    ALLOCATED.fetch_add(new_size - old_size, Ordering::Relaxed);
}

#[cfg(target_arch = "wasm32")]
#[global_allocator]
static GLOBAL_ALLOCATOR: TracingAllocator<System> = TracingAllocator(System);

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen]
pub async fn run() {
    let window = web_sys::window().unwrap();

    std::panic::set_hook(Box::new(console_error_panic_hook::hook));
    console_log::init_with_level(log::Level::Trace).expect("Couldn't initialize logger");


    let runner_rc = Rc::new(eframe::WebRunner::new());
    let runner_rc_1 = Rc::clone(&runner_rc);


    let model = WapukuAppModel::new();
    let model_box = Box::pin(model);

    debug!("wapuku: model_box_ptr={:p}", &model_box);
    model_box.debug_ptr();

    let wapuku_app_model = Rc::new(RefCell::new(model_box));
    let wapuku_app_model_rc1 = Rc::clone(&wapuku_app_model);
    let wapuku_app_model_rc2 = Rc::clone(&wapuku_app_model);

    let mut engine = engine::Engine::default();

    let timer_closure = Closure::wrap(Box::new(move || {

        if let Ok(mut model_borrowed) = wapuku_app_model_rc1.try_borrow_mut() {

            if let Some(action) = model_borrowed.get_next_action() {
                engine.submit(action);
            }
            model_borrowed.run_ui_actions();

            if let Some(data_msg) = engine::take_result() {
                match data_msg {

                    ActionRs::LoadFrame {  frame } => {
                        model_borrowed.add_frame(frame);
                    }

                    ActionRs::Histogram { frame_id, histogram } => {
                        model_borrowed.add_histogram(frame_id, histogram);
                    }

                    ActionRs::DataLump { frame_id, lump } => {
                        debug!("wapuku: running in pool, got data lump");

                        model_borrowed.add_data_lump(frame_id, lump);
                    }

                    ActionRs::Convert { frame_id, name, new_type } => {
                        debug!("wapuku: ActionRs::Convert frame_id={:?} name={:?} new_type={:?}", frame_id, name, new_type );
                        model_borrowed.change_column_type(frame_id, name, new_type);
                    }

                    ActionRs::Corr { frame_id, corrs } => {
                        debug!("wapuku: ActionRs::Corr frame_id={:?} corrs={:?}", frame_id, corrs );
                        model_borrowed.add_corrs(frame_id, corrs);
                    }

                    ActionRs::ColumnsPlot { frame_id, columns_plot } => {
                        debug!("wapuku: ActionRs::ColumnsPlot frame_id={:?} columns_plot={:?}", frame_id, columns_plot );
                        model_borrowed.add_columns_plot(frame_id, columns_plot);
                    }

                    ActionRs::Err { msg } => {
                        debug!("wapuku: error={:?}", msg);
                        model_borrowed.set_error(msg);
                    }
                }
            }

            model_borrowed.set_memory_allocated(ALLOCATED.load(Ordering::Relaxed) as f32 / TOTAL_MEM);
        }

    }) as Box<dyn FnMut()>);

    if window.set_interval_with_callback_and_timeout_and_arguments_0(&timer_closure.as_ref().unchecked_ref(), 100).is_err() {
        panic!("set_interval_with_callback_and_timeout_and_arguments_0");
    }
    timer_closure.forget();

    // eframe::WebLogger::init(log::LevelFilter::Debug).ok();

    let web_options = eframe::WebOptions::default();


    wasm_bindgen_futures::spawn_local(async move {runner_rc_1.start(
        "the_canvas_id", // hardcode it
        web_options,
        Box::new(|cc| {
            debug!("eframe::WebRunner WapukuApp::new");
            Box::new(WapukuApp::new(cc, wapuku_app_model_rc2))
        }),
    )
    .await
    .expect("failed to start eframe")});
}

#[cfg(not(target_arch = "wasm32"))]
pub async fn run() {
    panic!("wapuku-egui is only supported on wasm32 targets");
}

#[cfg(all(target_arch = "wasm32", feature = "wasm-smoke"))]
mod smoke;
