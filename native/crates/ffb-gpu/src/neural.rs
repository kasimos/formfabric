use std::sync::{mpsc, Arc, Mutex};

use ffb_neural::{Accelerator, AcceleratorFactory, MeshGraph, Network, EXPECTED};
use wgpu::util::DeviceExt;

use crate::solver::request_adapter;

const NAMES: [(&str, &str); 24] = [
    ("W_E0", "input_encoder.0.weight"),
    ("B_E0", "input_encoder.0.bias"),
    ("W_E2", "input_encoder.2.weight"),
    ("B_E2", "input_encoder.2.bias"),
    ("G_N1", "blocks.0.norm1.weight"),
    ("B_N1", "blocks.0.norm1.bias"),
    ("W_P", "blocks.0.projection.weight"),
    ("B_P", "blocks.0.projection.bias"),
    ("G_N2", "blocks.0.norm2.weight"),
    ("B_N2", "blocks.0.norm2.bias"),
    ("W_M0", "blocks.0.mlp.0.weight"),
    ("B_M0", "blocks.0.mlp.0.bias"),
    ("W_M2", "blocks.0.mlp.2.weight"),
    ("B_M2", "blocks.0.mlp.2.bias"),
    ("G_OUT", "output_norm.weight"),
    ("B_OUT", "output_norm.bias"),
    ("W_D0", "direction_head.0.weight"),
    ("B_D0", "direction_head.0.bias"),
    ("W_D2", "direction_head.2.weight"),
    ("B_D2", "direction_head.2.bias"),
    ("W_S0", "scale_head.0.weight"),
    ("B_S0", "scale_head.0.bias"),
    ("W_S2", "scale_head.2.weight"),
    ("B_S2", "scale_head.2.bias"),
];

struct Inner {
    device: wgpu::Device,
    queue: wgpu::Queue,
    encode: wgpu::ComputePipeline,
    block: wgpu::ComputePipeline,
    pool: wgpu::ComputePipeline,
    bind: wgpu::BindGroup,
    features: wgpu::Buffer,
    dir: wgpu::Buffer,
    pooled: wgpu::Buffer,
    staging: wgpu::Buffer,
    n: usize,
}

pub struct GpuNetwork {
    inner: Mutex<Inner>,
    name: String,
}

impl std::fmt::Debug for GpuNetwork {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.name)
    }
}

fn entry(binding: u32, ty: wgpu::BufferBindingType) -> wgpu::BindGroupLayoutEntry {
    wgpu::BindGroupLayoutEntry { binding, visibility: wgpu::ShaderStages::COMPUTE, ty: wgpu::BindingType::Buffer { ty, has_dynamic_offset: false, min_binding_size: None }, count: None }
}

impl GpuNetwork {
    pub fn new(net: &Network, graph: &MeshGraph) -> Result<GpuNetwork, String> {
        let n = graph.vertices();
        if n == 0 {
            return Err("empty mesh".into());
        }
        let (_instance, adapter) = request_adapter().ok_or("no GPU adapter")?;
        let adapter_name = adapter.get_info().name;
        let (have, base) = (adapter.limits(), wgpu::Limits::default());
        let required_limits = wgpu::Limits {
            max_buffer_size: have.max_buffer_size.max(base.max_buffer_size),
            max_storage_buffer_binding_size: have.max_storage_buffer_binding_size.max(base.max_storage_buffer_binding_size),
            ..base
        };
        let scratch = (n as u64) * 96 * 3 * 4;
        if scratch > required_limits.max_storage_buffer_binding_size {
            return Err(format!("the mesh is too large for this GPU's storage limit ({n} vertices)"));
        }
        let (device, queue) = pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor { label: Some("ffb-neural"), required_limits, ..Default::default() })).map_err(|e| format!("device: {e}"))?;
        let w = net.weights();
        let mut flat: Vec<f32> = Vec::with_capacity(net.parameter_count());
        let mut consts = String::new();
        for (name, _) in EXPECTED {
            let label = NAMES.iter().find(|(_, t)| *t == name).map(|(c, _)| *c).ok_or("weight name")?;
            consts.push_str(&format!("const {label}: u32 = {}u;\n", flat.len()));
            flat.extend_from_slice(w.get(name));
        }
        let source = format!("{consts}{}", include_str!("neural.wgsl"));
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor { label: Some("neural"), source: wgpu::ShaderSource::Wgsl(source.into()) });
        let ro = wgpu::BufferBindingType::Storage { read_only: true };
        let rw = wgpu::BufferBindingType::Storage { read_only: false };
        let bgl = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("neural"),
            entries: &[entry(0, ro), entry(1, ro), entry(2, ro), entry(3, ro), entry(4, rw), entry(5, rw), entry(6, rw), entry(7, wgpu::BufferBindingType::Uniform)],
        });
        let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor { label: Some("neural"), bind_group_layouts: &[Some(&bgl)], immediate_size: 0 });
        let make = |e: &str| device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor { label: Some(e), layout: Some(&layout), module: &module, entry_point: Some(e), compilation_options: Default::default(), cache: None });
        let usage = wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST;
        let weights = device.create_buffer_init(&wgpu::util::BufferInitDescriptor { label: Some("weights"), contents: bytemuck::cast_slice(&flat), usage });
        let row = device.create_buffer_init(&wgpu::util::BufferInitDescriptor { label: Some("row"), contents: bytemuck::cast_slice(&graph.row), usage });
        let nb: Vec<u32> = if graph.neighbors.is_empty() { vec![0] } else { graph.neighbors.clone() };
        let neigh = device.create_buffer_init(&wgpu::util::BufferInitDescriptor { label: Some("neighbors"), contents: bytemuck::cast_slice(&nb), usage });
        let buffer = |label: &str, size: u64, extra: wgpu::BufferUsages| device.create_buffer(&wgpu::BufferDescriptor { label: Some(label), size: size.max(16), usage: usage | extra, mapped_at_creation: false });
        let features = buffer("features", n as u64 * 9 * 4, wgpu::BufferUsages::empty());
        let scratch_buf = buffer("scratch", scratch, wgpu::BufferUsages::empty());
        let dir = buffer("direction", n as u64 * 3 * 4, wgpu::BufferUsages::COPY_SRC);
        let pooled = buffer("pooled", 96 * 4, wgpu::BufferUsages::COPY_SRC);
        let params = device.create_buffer_init(&wgpu::util::BufferInitDescriptor { label: Some("params"), contents: bytemuck::cast_slice(&[n as u32, 0, 0, 0]), usage: wgpu::BufferUsages::UNIFORM });
        let staging = device.create_buffer(&wgpu::BufferDescriptor { label: Some("staging"), size: (n as u64 * 3 + 96) * 4, usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false });
        let bind = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("neural"),
            layout: &bgl,
            entries: &[
                wgpu::BindGroupEntry { binding: 0, resource: weights.as_entire_binding() },
                wgpu::BindGroupEntry { binding: 1, resource: features.as_entire_binding() },
                wgpu::BindGroupEntry { binding: 2, resource: row.as_entire_binding() },
                wgpu::BindGroupEntry { binding: 3, resource: neigh.as_entire_binding() },
                wgpu::BindGroupEntry { binding: 4, resource: scratch_buf.as_entire_binding() },
                wgpu::BindGroupEntry { binding: 5, resource: dir.as_entire_binding() },
                wgpu::BindGroupEntry { binding: 6, resource: pooled.as_entire_binding() },
                wgpu::BindGroupEntry { binding: 7, resource: params.as_entire_binding() },
            ],
        });
        let inner = Inner { encode: make("encode"), block: make("block"), pool: make("pool"), device, queue, bind, features, dir, pooled, staging, n };
        Ok(GpuNetwork { inner: Mutex::new(inner), name: format!("gpu: {adapter_name}") })
    }
}

impl Accelerator for GpuNetwork {
    fn name(&self) -> String {
        self.name.clone()
    }

    fn run(&self, features: &[f32], pooled: &mut [f32], direction: &mut [f32]) -> Result<(), String> {
        let g = self.inner.lock().map_err(|_| "gpu network lock")?;
        if features.len() != g.n * 9 || direction.len() != g.n * 3 || pooled.len() != 96 {
            return Err("size mismatch".into());
        }
        g.queue.write_buffer(&g.features, 0, bytemuck::cast_slice(features));
        let mut enc = g.device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("neural") });
        {
            let groups = (g.n as u32).div_ceil(64);
            let mut pass = enc.begin_compute_pass(&wgpu::ComputePassDescriptor { label: Some("neural"), timestamp_writes: None });
            pass.set_bind_group(0, &g.bind, &[]);
            pass.set_pipeline(&g.encode);
            pass.dispatch_workgroups(groups, 1, 1);
            pass.set_pipeline(&g.block);
            pass.dispatch_workgroups(groups, 1, 1);
            pass.set_pipeline(&g.pool);
            pass.dispatch_workgroups(1, 1, 1);
        }
        let dir_bytes = g.n as u64 * 12;
        enc.copy_buffer_to_buffer(&g.dir, 0, &g.staging, 0, dir_bytes);
        enc.copy_buffer_to_buffer(&g.pooled, 0, &g.staging, dir_bytes, 96 * 4);
        g.queue.submit(Some(enc.finish()));
        let (tx, rx) = mpsc::channel();
        g.staging.slice(..).map_async(wgpu::MapMode::Read, move |r| {
            let _ = tx.send(r);
        });
        let _ = g.device.poll(wgpu::PollType::wait_indefinitely());
        if !matches!(rx.recv(), Ok(Ok(()))) {
            return Err("the gpu result could not be read".into());
        }
        let bytes = g.staging.slice(..).get_mapped_range().map(|v| v.to_vec()).unwrap_or_default();
        g.staging.unmap();
        let data: &[f32] = bytemuck::try_cast_slice(&bytes).map_err(|_| "gpu result layout")?;
        if data.len() < g.n * 3 + 96 {
            return Err("the gpu result is short".into());
        }
        direction.copy_from_slice(&data[..g.n * 3]);
        pooled.copy_from_slice(&data[g.n * 3..g.n * 3 + 96]);
        Ok(())
    }
}

struct Factory;

impl AcceleratorFactory for Factory {
    fn make(&self, net: &Network, graph: &MeshGraph) -> Result<Arc<dyn Accelerator>, String> {
        Ok(Arc::new(GpuNetwork::new(net, graph)?))
    }
}

pub fn install(on: bool) {
    ffb_neural::install(if on { Some(Arc::new(Factory)) } else { None });
}
