use std::{
    array,
    io::Read,
    path::{Path, PathBuf},
};

use wgpu::{CommandEncoder, ComputePassDescriptor, Device, Queue, TextureView};

use crate::{
    Simulator,
    buffers::Buffers,
    pipelines::Pipelines,
    simulation_context::{self, GPUSimulationContext, SimulationContext},
};

// Device and Queue are a cheap Arc bump beneath the hood (Normally)
pub struct SimulatorContext {
    device: Device,
    queue: Queue,
    pipelines: Pipelines,
    buffers: Buffers,
    workgroup_size: u32,
}

impl SimulatorContext {
    pub(crate) fn new(
        device: Device,
        queue: Queue,
        config_dir_path: &String,
    ) -> (SimulatorContext, SimulationContext) {
        let dir_path = PathBuf::from(config_dir_path);
        let simulation_context: SimulationContext = toml::from_str(
            std::fs::read_to_string(&dir_path.join("config.toml"))
                .expect(
                    &format!(
                        "Couldn't read simulation config file: {}",
                        &dir_path
                            .join("config.toml")
                            .to_str()
                            .expect("Couldn't transform path to string to give debug data"),
                    )
                    .into_boxed_str(),
                )
                .as_str(),
        )
        .expect("Could turn string to toml object");

        let pipelines = Pipelines::new(&device, simulation_context.dim());

        let buffers = Buffers::new(&device, &simulation_context, pipelines.sim_bgl());

        // Load data in buffers
        // Simulation Params
        let gpu_sim_ctx = GPUSimulationContext::new(&simulation_context);
        let sim_context_bytes = bytemuck::bytes_of(&gpu_sim_ctx);
        queue.write_buffer(buffers.sim_params_buffer(), 0, &sim_context_bytes);

        // POSITIONS vec3<f32>
        let mut buf = vec![];
        std::fs::File::open(&dir_path.join("positions.bin"))
            .unwrap()
            .read_to_end(&mut buf)
            .unwrap();
        if simulation_context.dim() == 3 {
            let padded_data: Vec<[f32; 4]> = bytemuck::pod_collect_to_vec::<u8, [f32; 3]>(&buf)
                .iter()
                .map(|&[x, y, z]| [x, y, z, 0.0])
                .collect();
            queue.write_buffer(buffers.hot_buffer(), 0, bytemuck::cast_slice(&padded_data));

            let floats: Vec<f32> = bytemuck::cast_slice(&padded_data)
                .chunks_exact(4)
                .map(|chunk| f32::from_le_bytes(chunk.try_into().unwrap()))
                .collect();
            // println!(" huh : {:?}", floats);
        } else {
            queue.write_buffer(buffers.hot_buffer(), 0, &buf);
        }

        // ORIENTATIONS
        if simulation_context.dim() == 3 {
            let buf = vec![glam::Quat::IDENTITY; simulation_context.n_grains() as usize];
            let buf = bytemuck::cast_slice(&buf);
            queue.write_buffer(
                buffers.hot_buffer(),
                buffers.buffers_layout().orientations_offset,
                &buf,
            );
        }

        // RADII
        let mut buf = vec![];
        std::fs::File::open(&dir_path.join("radii.bin"))
            .unwrap()
            .read_to_end(&mut buf)
            .unwrap();

        queue.write_buffer(buffers.cold_buffer(), 0, &buf);

        // MASSES
        let mut buf = vec![];
        std::fs::File::open(&dir_path.join("masses.bin"))
            .unwrap()
            .read_to_end(&mut buf)
            .unwrap();

        queue.write_buffer(
            buffers.cold_buffer(),
            buffers.buffers_layout().masses_offset,
            &buf,
        );

        // PLANES
        let mut buf = vec![];
        if simulation_context.dim() == 3 {
            if simulation_context.n_planes() > 0 {
                std::fs::File::open(&dir_path.join("planes.bin"))
                    .unwrap()
                    .read_to_end(&mut buf)
                    .unwrap();
                let padded_data: Vec<[f32; 4]> = bytemuck::pod_collect_to_vec::<u8, [f32; 3]>(&buf)
                    .iter()
                    .map(|&[x, y, z]| [x, y, z, 0.0])
                    .collect();
                queue.write_buffer(buffers.kin_buffer(), 0, bytemuck::cast_slice(&padded_data));

                let floats: Vec<f32> = bytemuck::cast_slice(&padded_data)
                    .chunks_exact(4)
                    .map(|chunk| f32::from_le_bytes(chunk.try_into().unwrap()))
                    .collect();
                println!(" huh : {:?}", floats);
            }
        }

        (
            SimulatorContext {
                device,
                queue,
                pipelines,
                buffers,
                workgroup_size: 64,
            },
            simulation_context,
        )
    }

    pub fn buffers(&self) -> &Buffers {
        &self.buffers
    }

    pub fn pipelines(&self) -> &Pipelines {
        &self.pipelines
    }

    pub fn workgroup_size(&self) -> u32 {
        self.workgroup_size
    }
}
