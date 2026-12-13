mod accel;
mod graph;
mod math;
mod net;
mod optimizer;
mod pickle;
mod weights;

pub use accel::{factory, install, Accelerator, AcceleratorFactory};
pub use graph::MeshGraph;
pub use net::{Network, WIDTH};
pub use optimizer::{free_rms, History, Optimizer, Step, MIN_LOG_SCALE};
pub use weights::{Tensor, Weights, EXPECTED};

pub const MODEL_ID: &str = "nedo-2026-12-08";
pub const MODEL_FILE: &str = "nedo-2026-12-08.pt";
pub const MODEL_URL: &str = "https://raw.githubusercontent.com/zhojyu/nedo/50b39c715a5ccbe2599a58eaea6a425e58de780c/checkpoints/2026-12-08.pt";
pub const MODEL_SHA256: &str = "5df65e05d5b5f9247aa3b35abc78bd22505d395375afcaa14f8263476f85762a";
pub const MODEL_BYTES: u64 = 462_235;
pub const MODEL_LICENSE: &str = "Apache-2.0";
pub const MODEL_CITATION: &str = "Zhou, Zhou, Cao, Macklin and Chen, Neural Deformable Optimizer, 2026";
