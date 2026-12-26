//! Test only. Exercise the same request queue and views without a DOM.
use crate::app::{ActionRq, ActionRs, ModelCtx};
use crate::engine::{take_result, Engine};
use crate::model_views::View;
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub struct Viewer(Engine);

#[wasm_bindgen]
impl Viewer {
    #[wasm_bindgen(constructor)]
    pub fn new() -> Viewer {
        std::panic::set_hook(Box::new(console_error_panic_hook::hook));
        Viewer(Engine::default())
    }

    pub fn polars_threads(&self) -> usize {
        polars_core::POOL.current_num_threads()
    }

    pub fn load(&mut self, name: String, data: Vec<u8>) {
        self.0.submit(ActionRq::LoadFrame { name, data });
    }

    pub fn poll(&mut self) -> Option<String> {
        match take_result()? {
            ActionRs::LoadFrame { frame } => {
                self.0.submit(ActionRq::DataLump {
                    frame_id: frame.id(),
                    offset: 0,
                    limit: 100,
                });
                Some(render(frame.summary()))
            }
            ActionRs::DataLump { lump, .. } => Some(render(&lump)),
            other => panic!("unexpected response: {other:?}"),
        }
    }
}

fn render(view: &dyn View) -> String {
    let ctx = egui::Context::default();
    let mut model = ModelCtx::new();
    let mut draw = || {
        ctx.run(Default::default(), |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| view.ui(ui, ctx, &mut model));
        })
    };
    let _ = draw(); // egui_extras hides the initial auto-sizing pass.
    let output = draw();
    let mut text = vec![view.title().to_string()];
    for shape in output.shapes {
        if let egui::Shape::Text(t) = shape.shape {
            text.push(t.galley.text().to_owned());
        }
    }
    text.join("|")
}
