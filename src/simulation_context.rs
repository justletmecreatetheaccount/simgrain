use serde::{Deserialize, Serialize};

#[derive(Deserialize, Serialize)]
pub struct SimulationContext {
    dim: u32,
    gravity: [f32; 3],
    n_grains: u32,
    attributes: Vec<String>,
    n_planes: u32,
    n_rects: u32,
    n_tris: u32,
    n_lines: u32,
    n_segments: u32,
    dt: f32,
    tmax: f32,
}

impl SimulationContext {
    pub fn dim(&self) -> u32 {
        self.dim
    }

    pub fn n_grains(&self) -> u32 {
        self.n_grains
    }

    pub fn n_attributes(&self) -> u32 {
        self.attributes.len() as u32
    }

    pub fn n_planes(&self) -> u32 {
        self.n_planes
    }

    pub fn n_rects(&self) -> u32 {
        self.n_rects
    }

    pub fn n_tris(&self) -> u32 {
        self.n_tris
    }

    pub fn n_lines(&self) -> u32 {
        self.n_lines
    }

    pub fn n_segments(&self) -> u32 {
        self.n_segments
    }

    pub fn dt(&self) -> f32 {
        self.dt
    }

    pub fn tmax(&self) -> f32 {
        self.tmax
    }
}

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
pub(crate) struct GPUSimulationContext {
    gravity: [f32; 3],
    friction_coeff: f32,
    n_grains: u32,
    n_planes: u32,
    n_rects: u32,
    n_tris: u32,
    n_lines: u32,
    n_segments: u32,
    dt: f32,
    _padding: u32, //the whole struct is padded to 16 (gravity)
}

impl GPUSimulationContext {
    pub(crate) fn new(sim_ctx: &SimulationContext) -> GPUSimulationContext {
        GPUSimulationContext {
            gravity: sim_ctx.gravity,
            friction_coeff: 0.1,
            n_grains: sim_ctx.n_grains,
            n_planes: sim_ctx.n_planes,
            n_rects: sim_ctx.n_rects,
            n_tris: sim_ctx.n_tris,
            n_lines: sim_ctx.n_lines,
            n_segments: sim_ctx.n_segments,
            dt: sim_ctx.dt,
            _padding: 0,
        }
    }
}
