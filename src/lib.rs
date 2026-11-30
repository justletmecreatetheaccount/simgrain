use wgpu::{CommandEncoder, ComputePassDescriptor, Device, Queue};

use crate::{simulation_context::SimulationContext, simulator::SimulatorContext};

mod buffers;
mod pipelines;
mod simulation_context;
mod simulator;

pub static VEC2_SIZE: u64 = 2 * 4;
pub static VEC3_SIZE: u64 = 4 * 4;
pub static VEC4_SIZE: u64 = 4 * 4;

pub struct Simulator {
    context: SimulatorContext,
    sim_context: SimulationContext,
    use_other_bg: bool,
}

impl Simulator {
    pub fn new(device: Device, queue: Queue, config_file_path: &String) -> Simulator {
        let context_pair = SimulatorContext::new(device, queue, config_file_path);
        Simulator {
            context: context_pair.0,
            sim_context: context_pair.1,
            use_other_bg: false,
        }
    }

    pub fn record_compute_passes(&mut self, encoder: &mut CommandEncoder) {
        {
            let physics_resolution_pass_desc = ComputePassDescriptor {
                label: Some("Simulation Physics Resolution Pass"),
                timestamp_writes: None, // Not even sure what this is
            };
            let mut physics_resolution_pass =
                encoder.begin_compute_pass(&physics_resolution_pass_desc);
            physics_resolution_pass.set_pipeline(self.context.pipelines().physics_resolution());
            if !self.use_other_bg {
                physics_resolution_pass.set_bind_group(0, self.context.buffers().sim_bg_A(), &[]);
            } else {
                physics_resolution_pass.set_bind_group(0, self.context.buffers().sim_bg_B(), &[]);
            }
            physics_resolution_pass.dispatch_workgroups(
                self.sim_context
                    .n_grains()
                    .div_ceil(self.context.workgroup_size()),
                1,
                1,
            );
        }
        {
            let collision_resolution_pass_desc = ComputePassDescriptor {
                label: Some("Simulation Collision Resolution Pass"),
                timestamp_writes: None, // Not even sure what this is
            };
            let mut collision_resolution_pass =
                encoder.begin_compute_pass(&collision_resolution_pass_desc);
            collision_resolution_pass.set_pipeline(self.context.pipelines().collision_resolution());
            if !self.use_other_bg {
                collision_resolution_pass.set_bind_group(0, self.context.buffers().sim_bg_A(), &[]);
            } else {
                collision_resolution_pass.set_bind_group(0, self.context.buffers().sim_bg_B(), &[]);
            }
            collision_resolution_pass.dispatch_workgroups(
                self.sim_context
                    .n_grains()
                    .div_ceil(self.context.workgroup_size()),
                1,
                1,
            );
        }

        {
            let kin_collision_resolution_pass_desc = ComputePassDescriptor {
                label: Some("Simulation KIN Collision Resolution Pass"),
                timestamp_writes: None, // Not even sure what this is
            };
            let mut kin_collision_resolution_pass =
                encoder.begin_compute_pass(&kin_collision_resolution_pass_desc);
            kin_collision_resolution_pass
                .set_pipeline(self.context.pipelines().kinematic_collision_resolution());
            if !self.use_other_bg {
                kin_collision_resolution_pass.set_bind_group(
                    0,
                    self.context.buffers().sim_bg_A(),
                    &[],
                );
            } else {
                kin_collision_resolution_pass.set_bind_group(
                    0,
                    self.context.buffers().sim_bg_B(),
                    &[],
                );
            }
            kin_collision_resolution_pass.dispatch_workgroups(
                self.sim_context
                    .n_grains()
                    .div_ceil(self.context.workgroup_size()),
                1,
                1,
            );
        }

        self.use_other_bg = !self.use_other_bg
    }

    pub fn context(&self) -> &SimulatorContext {
        &self.context
    }

    pub fn sim_context(&self) -> &SimulationContext {
        &self.sim_context
    }

    pub fn use_other_bg(&self) -> bool {
        self.use_other_bg
    }
}

#[cfg(test)]
mod tests {
    use pollster::FutureExt;
    use wgpu::Trace;

    use super::*;

    #[test]
    fn it_works() {
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor {
            backends: wgpu::Backends::PRIMARY,
            flags: Default::default(),
            memory_budget_thresholds: Default::default(),
            backend_options: Default::default(),
            display: None,
        });

        let adapter = instance
            .request_adapter(&wgpu::RequestAdapterOptions {
                power_preference: wgpu::PowerPreference::HighPerformance,
                force_fallback_adapter: Default::default(),
                compatible_surface: None,
                apply_limit_buckets: Default::default(),
            })
            .block_on()
            .expect("No compatible Adapter, cry");

        // let adapter = instance.request_adapter(RequestAdapterOptions {});

        println!("Chosan adapah : {:?}", adapter.get_info());

        let (device, queue) = adapter
            .request_device(&wgpu::DeviceDescriptor {
                label: Some("HighPower Rendering Device"),
                required_features: Default::default(),
                required_limits: Default::default(),
                experimental_features: Default::default(),
                memory_hints: wgpu::MemoryHints::MemoryUsage,
                trace: Trace::Off,
            })
            .block_on()
            .expect("Can't create a Device and Queue, don't know how that could happen");

        let simulator = Simulator::new(
            device,
            queue,
            &String::from("test_simulation_state/latticeSquare"),
        );

        assert_eq!(4, 4);
    }
}
