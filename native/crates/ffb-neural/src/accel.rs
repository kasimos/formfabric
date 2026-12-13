use std::fmt::Debug;
use std::sync::{Arc, Mutex, OnceLock};

use crate::graph::MeshGraph;
use crate::net::Network;

pub trait Accelerator: Send + Sync + Debug {
    fn run(&self, features: &[f32], pooled: &mut [f32], direction: &mut [f32]) -> Result<(), String>;
    fn name(&self) -> String;
}

pub trait AcceleratorFactory: Send + Sync {
    fn make(&self, net: &Network, graph: &MeshGraph) -> Result<Arc<dyn Accelerator>, String>;
}

type Slot = Mutex<Option<Arc<dyn AcceleratorFactory>>>;

fn slot() -> &'static Slot {
    static SLOT: OnceLock<Slot> = OnceLock::new();
    SLOT.get_or_init(|| Mutex::new(None))
}

pub fn install(factory: Option<Arc<dyn AcceleratorFactory>>) {
    *slot().lock().unwrap_or_else(|e| e.into_inner()) = factory;
}

pub fn factory() -> Option<Arc<dyn AcceleratorFactory>> {
    slot().lock().unwrap_or_else(|e| e.into_inner()).clone()
}
