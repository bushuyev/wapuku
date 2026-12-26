//! Requests are serialized on the coordinator. Only owned data crosses threads.
//! The data frames themselves remain local to the worker or inline executor.
use crate::app::{ActionRq, ActionRs};
use crossbeam_channel::{unbounded, Receiver, Sender};
use std::collections::HashMap;
use std::sync::LazyLock;
use wapuku_model::model::{wa_id, Data, WaFrame, WapukuError};
use wapuku_model::polars_df::PolarsData;

static RESULTS: LazyLock<(Sender<ActionRs>, Receiver<ActionRs>)> = LazyLock::new(unbounded);

#[cfg(target_feature = "atomics")]
static REQUESTS: LazyLock<(Sender<ActionRq>, Receiver<ActionRq>)> = LazyLock::new(unbounded);

#[cfg(target_feature = "atomics")]
#[wasm_bindgen::prelude::wasm_bindgen]
pub fn run_in_pool() {
    let mut engine = Engine::default();
    for request in &REQUESTS.1 {
        engine.execute(request);
    }
}

pub fn take_result() -> Option<ActionRs> {
    RESULTS.1.try_recv().ok()
}

#[derive(Default)]
pub struct Engine {
    frames: HashMap<u128, Box<dyn Data>>,
}

impl Engine {
    pub fn submit(&mut self, request: ActionRq) {
        #[cfg(target_feature = "atomics")]
        REQUESTS.0.send(request).expect("coordinator channel");
        #[cfg(not(target_feature = "atomics"))]
        self.execute(request);
    }

    fn execute(&mut self, request: ActionRq) {
        if let Err(e) = self.handle(request) {
            Self::send(ActionRs::Err { msg: e.to_string() });
        }
    }

    fn send(result: ActionRs) {
        RESULTS.0.send(result).expect("UI channel");
    }

    fn add_frame(&mut self, data: Box<dyn Data>, name: String) {
        let id = wa_id();
        let frame = WaFrame::new(id, name, data.build_summary(id, None));
        self.frames.insert(id, data);
        Self::send(ActionRs::LoadFrame { frame });
    }

    fn handle(&mut self, request: ActionRq) -> Result<(), WapukuError> {
        match request {
            ActionRq::LoadFrame { name, data } => {
                for df in PolarsData::load(Box::new(data), Box::new(name))? {
                    let name = df.name();
                    self.add_frame(Box::new(df), name);
                }
            }
            ActionRq::Histogram { frame_id, name } => Self::send(ActionRs::Histogram {
                frame_id,
                histogram: self.frames[&frame_id].build_histogram(frame_id, name, None)?,
            }),
            ActionRq::Convert {
                frame_id,
                name,
                pattern,
            } => {
                let new_type = self
                    .frames
                    .get_mut(&frame_id)
                    .expect("frame")
                    .convert_column(frame_id, name.clone(), pattern)?;
                Self::send(ActionRs::Convert {
                    frame_id,
                    name,
                    new_type,
                });
            }
            ActionRq::DataLump {
                frame_id,
                offset,
                limit,
            } => Self::send(ActionRs::DataLump {
                frame_id,
                lump: self.frames[&frame_id].fetch_data(frame_id, offset, limit)?,
            }),
            ActionRq::ApplyFilter { frame_id, filter } => {
                let filtered = self.frames[&frame_id].apply_filter(frame_id, filter)?;
                let name = format!("{} filtered", filtered.data().name());
                self.add_frame(filtered.into(), name);
            }
            ActionRq::Corr { frame_id, columns } => Self::send(ActionRs::Corr {
                frame_id,
                corrs: self.frames[&frame_id].clc_corrs(frame_id, columns)?,
            }),
            ActionRq::PlotColumns { frame_id, columns } => Self::send(ActionRs::ColumnsPlot {
                frame_id,
                columns_plot: self.frames[&frame_id].plot_columns(frame_id, columns)?,
            }),
        }
        Ok(())
    }
}
