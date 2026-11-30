use std::num::NonZero;

use wgpu::{
    BindGroup, BindGroupDescriptor, BindGroupEntry, BindGroupLayout, Buffer, BufferDescriptor,
    Device,
};

use crate::{
    VEC2_SIZE, VEC3_SIZE, VEC4_SIZE,
    simulation_context::{GPUSimulationContext, SimulationContext},
};

pub struct Buffers {
    sim_params_buffer: Buffer,
    hot_buffer: Buffer,
    cold_buffer: Buffer,
    kin_buffer: Buffer,

    sim_bg_A: BindGroup,
    sim_bg_B: BindGroup,

    buffers_layout: BuffersLayout,
}

impl Buffers {
    pub(crate) fn new(
        device: &Device,
        simulation_context: &SimulationContext,
        sim_bgl: &BindGroupLayout,
    ) -> Buffers {
        // TODO Clean this up
        if simulation_context.n_attributes() < 2 {
            panic!("The simulation config does not contain enough data")
        }

        let buffers_layout = if simulation_context.dim() == 3 {
            // Actual size
            let positions_size = VEC3_SIZE * simulation_context.n_grains() as u64;
            let velocities_size = VEC3_SIZE * simulation_context.n_grains() as u64;
            let orientations_size = VEC4_SIZE * simulation_context.n_grains() as u64;
            let angular_vel_size = VEC3_SIZE * simulation_context.n_grains() as u64;
            let forces_size = VEC3_SIZE * simulation_context.n_grains() as u64;
            let moments_size = VEC3_SIZE * simulation_context.n_grains() as u64;

            // Offset rounded
            let positions_offset = 0;
            let velocities_A_offset = round_up(positions_offset + positions_size, 256);
            let velocities_B_offset = round_up(velocities_A_offset + velocities_size, 256);
            let orientations_offset = round_up(velocities_B_offset + velocities_size, 256);
            let angular_vel_A_offset = round_up(orientations_offset + orientations_size, 256);
            let angular_vel_B_offset = round_up(angular_vel_A_offset + angular_vel_size, 256);
            let forces_offset = round_up(angular_vel_B_offset + angular_vel_size, 256);
            let moments_offset = round_up(forces_offset + forces_offset, 256);

            let radii_offset = 0;
            let masses_offset = round_up(4 * simulation_context.n_grains() as u64, 256);

            // Kinematic Objects
            let planes_size = size_of::<Plane>() as u64 * simulation_context.n_planes() as u64;

            let planes_offset = 0;
            let rects_offset = 0;
            let tris_offset = 0;

            BuffersLayout {
                last_hot_elem_size: moments_size,
                last_hot_elem_offset: moments_offset,
                last_cold_elem_size: 4 * simulation_context.n_grains() as u64,
                last_cold_elem_offset: masses_offset,
                last_kin_elem_size: planes_size,
                last_kin_elem_offset: planes_offset,

                positions_offset,
                velocities_A_offset,
                velocities_B_offset,
                orientations_offset,
                angular_vel_A_offset,
                angular_vel_B_offset,
                forces_offset,
                moments_offset,

                radii_offset,
                masses_offset,

                planes_offset,
                rects_offset,
                tris_offset,
                lines_offset: 0,
                segments_offset: 0,
            }
        } else {
            // Actual size
            let positions_size = VEC2_SIZE * simulation_context.n_grains() as u64;
            let velocities_size = VEC2_SIZE * simulation_context.n_grains() as u64;
            let orientations_size = 4 * simulation_context.n_grains() as u64;
            let angular_vel_size = 4 * simulation_context.n_grains() as u64;
            let forces_size = VEC2_SIZE * simulation_context.n_grains() as u64;
            let moments_size = VEC2_SIZE * simulation_context.n_grains() as u64;

            // Offset rounded
            let positions_offset = 0;
            let velocities_A_offset = round_up(positions_offset + positions_size, 256);
            let velocities_B_offset = round_up(velocities_A_offset + velocities_size, 256);
            let orientations_offset = round_up(velocities_B_offset + velocities_size, 256);
            let angular_vel_A_offset = round_up(orientations_offset + orientations_size, 256);
            let angular_vel_B_offset = round_up(angular_vel_A_offset + angular_vel_size, 256);
            let forces_offset = round_up(angular_vel_B_offset + angular_vel_size, 256);
            let moments_offset = round_up(forces_offset + forces_offset, 256);

            let radii_offset = 0;
            let masses_offset = round_up(4 * simulation_context.n_grains() as u64, 256);

            let lines_size = size_of::<Line>() as u64 * simulation_context.n_lines() as u64;
            let lines_offset = 0;
            let segments_offset = 0;

            BuffersLayout {
                last_hot_elem_size: moments_size,
                last_hot_elem_offset: moments_offset,
                last_cold_elem_size: 4 * simulation_context.n_grains() as u64,
                last_cold_elem_offset: masses_offset,
                last_kin_elem_size: lines_size,
                last_kin_elem_offset: 0,

                positions_offset,
                velocities_A_offset,
                velocities_B_offset,
                orientations_offset,
                angular_vel_A_offset,
                angular_vel_B_offset,
                forces_offset,
                moments_offset,

                radii_offset,
                masses_offset,

                planes_offset: 0,
                rects_offset: 0,
                tris_offset: 0,
                lines_offset,
                segments_offset,
            }
        };

        let sim_params_buffer_desc = BufferDescriptor {
            label: Some("Sim Params Uniform"),
            size: size_of::<GPUSimulationContext>() as u64, // gravity, dt, n_grains, n_planes
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        };

        let hot_buffer_desc = BufferDescriptor {
            label: Some("Hot Buffer"),
            size: buffers_layout.last_hot_elem_offset + buffers_layout.last_hot_elem_size,
            usage: wgpu::BufferUsages::STORAGE
                | wgpu::BufferUsages::COPY_DST
                | wgpu::BufferUsages::COPY_SRC,
            mapped_at_creation: false,
        };

        let cold_buffer_desc = BufferDescriptor {
            label: Some("Cold Buffer"),
            size: buffers_layout.last_cold_elem_offset + buffers_layout.last_cold_elem_size,
            usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        };

        let kin_buffer_desc = BufferDescriptor {
            label: Some("Kinematics Buffer"),
            size: buffers_layout.last_kin_elem_offset + buffers_layout.last_kin_elem_size,
            usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        };

        let sim_params_buffer = device.create_buffer(&sim_params_buffer_desc);
        let hot_buffer = device.create_buffer(&hot_buffer_desc);
        let cold_buffer = device.create_buffer(&cold_buffer_desc);
        let kin_buffer = device.create_buffer(&kin_buffer_desc);

        let sim_params_buffer_entry = BindGroupEntry {
            binding: 0,
            resource: wgpu::BindingResource::Buffer(wgpu::BufferBinding {
                buffer: &sim_params_buffer,
                offset: 0,
                size: None,
            }),
        };

        let position_hot_buffer_entry = BindGroupEntry {
            binding: 1,
            resource: wgpu::BindingResource::Buffer(wgpu::BufferBinding {
                buffer: &hot_buffer,
                offset: 0,
                size: NonZero::<u64>::new(
                    buffers_layout.velocities_A_offset - buffers_layout.positions_offset,
                ),
            }),
        };

        let velocity_in_hot_buffer_A_entry = BindGroupEntry {
            binding: 2,
            resource: wgpu::BindingResource::Buffer(wgpu::BufferBinding {
                buffer: &hot_buffer,
                offset: buffers_layout.velocities_A_offset,
                size: NonZero::<u64>::new(
                    buffers_layout.velocities_B_offset - buffers_layout.velocities_A_offset,
                ),
            }),
        };

        let velocity_out_hot_buffer_A_entry = BindGroupEntry {
            binding: 3,
            resource: wgpu::BindingResource::Buffer(wgpu::BufferBinding {
                buffer: &hot_buffer,
                offset: buffers_layout.velocities_B_offset,
                size: NonZero::<u64>::new(
                    buffers_layout.orientations_offset - buffers_layout.velocities_B_offset,
                ),
            }),
        };

        // Buffers are inverted for the second bindgroup
        let velocity_in_hot_buffer_B_entry = BindGroupEntry {
            binding: 3,
            resource: wgpu::BindingResource::Buffer(wgpu::BufferBinding {
                buffer: &hot_buffer,
                offset: buffers_layout.velocities_A_offset,
                size: NonZero::<u64>::new(
                    buffers_layout.velocities_B_offset - buffers_layout.velocities_A_offset,
                ),
            }),
        };

        let velocity_out_hot_buffer_B_entry = BindGroupEntry {
            binding: 2,
            resource: wgpu::BindingResource::Buffer(wgpu::BufferBinding {
                buffer: &hot_buffer,
                offset: buffers_layout.velocities_B_offset,
                size: NonZero::<u64>::new(
                    buffers_layout.orientations_offset - buffers_layout.velocities_B_offset,
                ),
            }),
        };

        let orientation_hot_buffer_entry = BindGroupEntry {
            binding: 4,
            resource: wgpu::BindingResource::Buffer(wgpu::BufferBinding {
                buffer: &hot_buffer,
                offset: buffers_layout.orientations_offset,
                size: NonZero::<u64>::new(
                    buffers_layout.angular_vel_A_offset - buffers_layout.orientations_offset,
                ),
            }),
        };

        let angular_vel_in_hot_buffer_A_entry = BindGroupEntry {
            binding: 5,
            resource: wgpu::BindingResource::Buffer(wgpu::BufferBinding {
                buffer: &hot_buffer,
                offset: buffers_layout.angular_vel_A_offset,
                size: NonZero::<u64>::new(
                    buffers_layout.angular_vel_B_offset - buffers_layout.angular_vel_A_offset,
                ),
            }),
        };

        let angular_vel_out_hot_buffer_A_entry = BindGroupEntry {
            binding: 6,
            resource: wgpu::BindingResource::Buffer(wgpu::BufferBinding {
                buffer: &hot_buffer,
                offset: buffers_layout.angular_vel_B_offset,
                size: None,
            }),
        };

        // Inverted buffers for second layout
        let angular_vel_in_hot_buffer_B_entry = BindGroupEntry {
            binding: 6,
            resource: wgpu::BindingResource::Buffer(wgpu::BufferBinding {
                buffer: &hot_buffer,
                offset: buffers_layout.angular_vel_A_offset,
                size: NonZero::<u64>::new(
                    buffers_layout.angular_vel_B_offset - buffers_layout.angular_vel_A_offset,
                ),
            }),
        };

        let angular_vel_out_hot_buffer_B_entry = BindGroupEntry {
            binding: 5,
            resource: wgpu::BindingResource::Buffer(wgpu::BufferBinding {
                buffer: &hot_buffer,
                offset: buffers_layout.angular_vel_B_offset,
                size: NonZero::<u64>::new(
                    buffers_layout.forces_offset - buffers_layout.angular_vel_B_offset,
                ),
            }),
        };

        let forces_hot_buffer_entry = BindGroupEntry {
            binding: 7,
            resource: wgpu::BindingResource::Buffer(wgpu::BufferBinding {
                buffer: &hot_buffer,
                offset: buffers_layout.forces_offset,
                size: NonZero::<u64>::new(
                    buffers_layout.moments_offset - buffers_layout.forces_offset,
                ),
            }),
        };

        let moments_hot_buffer_entry = BindGroupEntry {
            binding: 8,
            resource: wgpu::BindingResource::Buffer(wgpu::BufferBinding {
                buffer: &hot_buffer,
                offset: buffers_layout.moments_offset,
                size: None,
            }),
        };

        let radii_buffer_entry = BindGroupEntry {
            binding: 9,
            resource: wgpu::BindingResource::Buffer(wgpu::BufferBinding {
                buffer: &cold_buffer,
                offset: buffers_layout.radii_offset,
                size: NonZero::<u64>::new(
                    buffers_layout.masses_offset - buffers_layout.radii_offset,
                ),
            }),
        };

        let mass_buffer_entry = BindGroupEntry {
            binding: 10,
            resource: wgpu::BindingResource::Buffer(wgpu::BufferBinding {
                buffer: &cold_buffer,
                offset: buffers_layout.masses_offset,
                size: None,
            }),
        };

        let planes_buffer_entry = BindGroupEntry {
            binding: 11,
            resource: wgpu::BindingResource::Buffer(wgpu::BufferBinding {
                buffer: &kin_buffer,
                offset: buffers_layout.planes_offset,
                size: None,
            }),
        };

        let sim_bg_A_desc = BindGroupDescriptor {
            label: Some("Compute Pipeline BG"),
            layout: sim_bgl,
            entries: &[
                sim_params_buffer_entry.clone(),
                position_hot_buffer_entry.clone(),
                velocity_in_hot_buffer_A_entry,
                velocity_out_hot_buffer_A_entry,
                orientation_hot_buffer_entry.clone(),
                angular_vel_in_hot_buffer_A_entry,
                angular_vel_out_hot_buffer_A_entry,
                forces_hot_buffer_entry.clone(),
                moments_hot_buffer_entry.clone(),
                radii_buffer_entry.clone(),
                mass_buffer_entry.clone(),
                planes_buffer_entry.clone(),
            ],
        };
        let sim_bg_B_desc = BindGroupDescriptor {
            label: Some("Compute Pipeline BG"),
            layout: sim_bgl,
            entries: &[
                sim_params_buffer_entry,
                position_hot_buffer_entry,
                velocity_in_hot_buffer_B_entry,
                velocity_out_hot_buffer_B_entry,
                orientation_hot_buffer_entry,
                angular_vel_in_hot_buffer_B_entry,
                angular_vel_out_hot_buffer_B_entry,
                forces_hot_buffer_entry,
                moments_hot_buffer_entry,
                radii_buffer_entry,
                mass_buffer_entry,
                planes_buffer_entry,
            ],
        };

        let sim_bg_A = device.create_bind_group(&sim_bg_A_desc);
        let sim_bg_B = device.create_bind_group(&sim_bg_B_desc);

        Buffers {
            sim_params_buffer,
            hot_buffer,
            cold_buffer,
            kin_buffer,
            sim_bg_A,
            sim_bg_B,

            buffers_layout,
        }
    }

    pub fn sim_params_buffer(&self) -> &Buffer {
        &self.sim_params_buffer
    }

    pub fn hot_buffer(&self) -> &Buffer {
        &self.hot_buffer
    }

    pub fn cold_buffer(&self) -> &Buffer {
        &self.cold_buffer
    }

    pub fn kin_buffer(&self) -> &Buffer {
        &self.kin_buffer
    }

    pub fn buffers_layout(&self) -> &BuffersLayout {
        &self.buffers_layout
    }

    pub fn sim_bg_A(&self) -> &BindGroup {
        &self.sim_bg_A
    }

    pub fn sim_bg_B(&self) -> &BindGroup {
        &self.sim_bg_B
    }
}

pub struct BuffersLayout {
    pub last_hot_elem_size: u64,
    pub last_hot_elem_offset: u64,
    pub last_cold_elem_size: u64,
    pub last_cold_elem_offset: u64,
    pub last_kin_elem_size: u64,
    pub last_kin_elem_offset: u64,

    pub positions_offset: u64,
    pub velocities_A_offset: u64,
    pub velocities_B_offset: u64,
    pub orientations_offset: u64,
    pub angular_vel_A_offset: u64,
    pub angular_vel_B_offset: u64,
    pub forces_offset: u64,
    pub moments_offset: u64,

    pub radii_offset: u64,
    pub masses_offset: u64,

    pub planes_offset: u64,
    pub rects_offset: u64,
    pub tris_offset: u64,
    pub lines_offset: u64,
    pub segments_offset: u64,
}

fn round_up(value: u64, align: u64) -> u64 {
    if value % align != 0 {
        value + align - value % align
    } else {
        value
    }
}

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Plane {
    position: glam::Vec3,
    _padding: u32,
    normal: glam::Vec3,
    _padding2: u32,
}

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Line {
    position: glam::Vec2,
    angle: f32,
    _padding2: u32,
}
