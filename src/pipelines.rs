use wgpu::{
    BindGroupLayout, BindGroupLayoutDescriptor, BindGroupLayoutEntry, ComputePipeline,
    ComputePipelineDescriptor, Device, PipelineLayoutDescriptor, ShaderModuleDescriptor,
    include_wgsl,
};

pub struct Pipelines {
    collision_resolution: ComputePipeline,
    kinematic_collision_resolution: ComputePipeline,
    physics_resolution: ComputePipeline,
    sim_bgl: BindGroupLayout,
}

impl Pipelines {
    pub fn new(device: &Device, dim: u32) -> Pipelines {
        let mut compute_shader_module_desc: ShaderModuleDescriptor<'_>;
        if dim == 3 {
            compute_shader_module_desc = include_wgsl!("./shaders/compute_shaders.wgsl");
        } else {
            compute_shader_module_desc = include_wgsl!("./shaders/compute_shaders_2D.wgsl");
        }
        let compute_shader_module = device.create_shader_module(compute_shader_module_desc);

        let sim_params_buffer_entry = BindGroupLayoutEntry {
            binding: 0,
            visibility: wgpu::ShaderStages::COMPUTE,
            ty: wgpu::BindingType::Buffer {
                ty: wgpu::BufferBindingType::Uniform,
                has_dynamic_offset: false,
                min_binding_size: None,
            },
            count: None,
        };

        let position_hot_buffer_entry = BindGroupLayoutEntry {
            binding: 1,
            visibility: wgpu::ShaderStages::COMPUTE,
            ty: wgpu::BindingType::Buffer {
                ty: wgpu::BufferBindingType::Storage { read_only: false },
                has_dynamic_offset: false,
                min_binding_size: None,
            },
            count: None,
        };

        let velocity_in_hot_buffer_entry = BindGroupLayoutEntry {
            binding: 2,
            visibility: wgpu::ShaderStages::COMPUTE,
            ty: wgpu::BindingType::Buffer {
                ty: wgpu::BufferBindingType::Storage { read_only: false },
                has_dynamic_offset: false,
                min_binding_size: None,
            },
            count: None,
        };

        let velocity_out_hot_buffer_entry = BindGroupLayoutEntry {
            binding: 3,
            visibility: wgpu::ShaderStages::COMPUTE,
            ty: wgpu::BindingType::Buffer {
                ty: wgpu::BufferBindingType::Storage { read_only: false },
                has_dynamic_offset: false,
                min_binding_size: None,
            },
            count: None,
        };

        let orientation_hot_buffer_entry = BindGroupLayoutEntry {
            binding: 4,
            visibility: wgpu::ShaderStages::COMPUTE,
            ty: wgpu::BindingType::Buffer {
                ty: wgpu::BufferBindingType::Storage { read_only: false },
                has_dynamic_offset: false,
                min_binding_size: None,
            },
            count: None,
        };

        let angular_vel_in_hot_buffer_entry = BindGroupLayoutEntry {
            binding: 5,
            visibility: wgpu::ShaderStages::COMPUTE,
            ty: wgpu::BindingType::Buffer {
                ty: wgpu::BufferBindingType::Storage { read_only: false },
                has_dynamic_offset: false,
                min_binding_size: None,
            },
            count: None,
        };

        let angular_vel_out_hot_buffer_entry = BindGroupLayoutEntry {
            binding: 6,
            visibility: wgpu::ShaderStages::COMPUTE,
            ty: wgpu::BindingType::Buffer {
                ty: wgpu::BufferBindingType::Storage { read_only: false },
                has_dynamic_offset: false,
                min_binding_size: None,
            },
            count: None,
        };

        let forces_hot_buffer_entry = BindGroupLayoutEntry {
            binding: 7,
            visibility: wgpu::ShaderStages::COMPUTE,
            ty: wgpu::BindingType::Buffer {
                ty: wgpu::BufferBindingType::Storage { read_only: false },
                has_dynamic_offset: false,
                min_binding_size: None,
            },
            count: None,
        };

        let moments_hot_buffer_entry = BindGroupLayoutEntry {
            binding: 8,
            visibility: wgpu::ShaderStages::COMPUTE,
            ty: wgpu::BindingType::Buffer {
                ty: wgpu::BufferBindingType::Storage { read_only: false },
                has_dynamic_offset: false,
                min_binding_size: None,
            },
            count: None,
        };

        let radii_buffer_entry = BindGroupLayoutEntry {
            binding: 9,
            visibility: wgpu::ShaderStages::COMPUTE,
            ty: wgpu::BindingType::Buffer {
                ty: wgpu::BufferBindingType::Storage { read_only: true },
                has_dynamic_offset: false,
                min_binding_size: None,
            },
            count: None,
        };

        let mass_buffer_entry = BindGroupLayoutEntry {
            binding: 10,
            visibility: wgpu::ShaderStages::COMPUTE,
            ty: wgpu::BindingType::Buffer {
                ty: wgpu::BufferBindingType::Storage { read_only: true },
                has_dynamic_offset: false,
                min_binding_size: None,
            },
            count: None,
        };

        let planes_buffer_entry = BindGroupLayoutEntry {
            binding: 11,
            visibility: wgpu::ShaderStages::COMPUTE,
            ty: wgpu::BindingType::Buffer {
                ty: wgpu::BufferBindingType::Storage { read_only: true },
                has_dynamic_offset: false,
                min_binding_size: None,
            },
            count: None,
        };

        let sim_blg_desc = BindGroupLayoutDescriptor {
            label: Some("Compute BGL"),
            entries: &[
                sim_params_buffer_entry,
                position_hot_buffer_entry,
                velocity_in_hot_buffer_entry,
                velocity_out_hot_buffer_entry,
                orientation_hot_buffer_entry,
                angular_vel_in_hot_buffer_entry,
                angular_vel_out_hot_buffer_entry,
                forces_hot_buffer_entry,
                moments_hot_buffer_entry,
                radii_buffer_entry,
                mass_buffer_entry,
                planes_buffer_entry,
            ],
        };

        let sim_bgl = device.create_bind_group_layout(&sim_blg_desc);

        let compute_pipeline_layout_desc = PipelineLayoutDescriptor {
            label: Some("Compute Pipelines Layouts"),
            bind_group_layouts: &[Some(&sim_bgl)],
            immediate_size: 0,
        };

        let compute_pipeline_layout = device.create_pipeline_layout(&compute_pipeline_layout_desc);

        let collision_detection_desc = ComputePipelineDescriptor {
            label: Some("Collision detection pipeline"),
            layout: Some(&compute_pipeline_layout),
            module: &compute_shader_module,
            entry_point: Some("collision_resolution"),
            compilation_options: Default::default(),
            cache: Default::default(),
        };

        let kinematic_collision_detection_desc = ComputePipelineDescriptor {
            label: Some("KIN Collision detection pipeline"),
            layout: Some(&compute_pipeline_layout),
            module: &compute_shader_module,
            entry_point: Some("kin_collision_resolution"),
            compilation_options: Default::default(),
            cache: Default::default(),
        };

        let physics_resolution_desc = ComputePipelineDescriptor {
            label: Some("Physics resolution pipeline"),
            layout: Some(&compute_pipeline_layout),
            module: &compute_shader_module,
            entry_point: Some("physics_resolution"),
            compilation_options: Default::default(),
            cache: Default::default(),
        };

        let collision_resolution = device.create_compute_pipeline(&collision_detection_desc);
        let kinematic_collision_resolution =
            device.create_compute_pipeline(&kinematic_collision_detection_desc);
        let physics_resolution = device.create_compute_pipeline(&physics_resolution_desc);

        Pipelines {
            collision_resolution,
            kinematic_collision_resolution,
            physics_resolution,
            sim_bgl,
        }
    }

    pub fn sim_bgl(&self) -> &BindGroupLayout {
        &self.sim_bgl
    }

    pub fn collision_resolution(&self) -> &ComputePipeline {
        &self.collision_resolution
    }

    pub fn kinematic_collision_resolution(&self) -> &ComputePipeline {
        &self.kinematic_collision_resolution
    }

    pub fn physics_resolution(&self) -> &ComputePipeline {
        &self.physics_resolution
    }
}
