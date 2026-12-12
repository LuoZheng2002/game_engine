use wgpu::util::DeviceExt;

//
pub struct CameraParams {
    pub position: cgmath::Vector3<f32>,
    // pub target: cgmath::Point3<f32>,
    // pub up: cgmath::Vector3<f32>,
    pub aspect: f32,
    pub pitch: cgmath::Deg<f32>,
    pub yaw: cgmath::Deg<f32>,
    pub fovy: f32,
    pub znear: f32,
    pub zfar: f32,
}

pub struct Camera {
    pub params: CameraParams,
    pub bind_group_layout: wgpu::BindGroupLayout,
    pub bind_group: wgpu::BindGroup,
    pub camera_uniform: CameraUniform,
    pub camera_buffer: wgpu::Buffer,
}

impl Camera {
    pub fn new(device: &wgpu::Device, config: &wgpu::SurfaceConfiguration) -> Self {
        let params = CameraParams {
            position: (0.0, 0.0, -10.0).into(),
            aspect: config.width as f32 / config.height as f32,
            pitch: cgmath::Deg(0.0),
            yaw: cgmath::Deg(0.0),
            fovy: 45.0,
            znear: 0.1,
            zfar: 100.0,
        };
        let bind_group_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::VERTEX,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            }],
            label: Some("camera_bind_group_layout"),
        });
        let mut camera_uniform = CameraUniform::new();
        camera_uniform.update_view_proj(&params);

        let camera_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("Camera Buffer"),
            contents: bytemuck::cast_slice(&[camera_uniform]),
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        });
        let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            layout: &bind_group_layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: camera_buffer.as_entire_binding(),
            }],
            label: Some("camera_bind_group"),
        });
        Self {
            params,
            bind_group_layout,
            bind_group,
            camera_uniform,
            camera_buffer,
        }
    }
    // pub fn update_aspect(&mut self, queue: &wgpu::Queue, config: &wgpu::SurfaceConfiguration) {
    //     let aspect = config.width as f32 / config.height as f32;
    //     // println!("{}", aspect);
    //     self.camera_uniform.update_view_proj(&self.params, aspect);
    //     queue.write_buffer(
    //         &self.camera_buffer,
    //         0,
    //         bytemuck::cast_slice(&[self.camera_uniform]),
    //     );
    // }
    pub fn update_buffer(&mut self, queue: &wgpu::Queue) {
        self.camera_uniform.update_view_proj(&self.params);
        queue.write_buffer(
            &self.camera_buffer,
            0,
            bytemuck::cast_slice(&[self.camera_uniform]),
        );
    }
}

#[rustfmt::skip]
pub const OPENGL_TO_WGPU_MATRIX: cgmath::Matrix4<f32> = cgmath::Matrix4::from_cols(
    cgmath::Vector4::new(1.0, 0.0, 0.0, 0.0),
    cgmath::Vector4::new(0.0, 1.0, 0.0, 0.0),
    cgmath::Vector4::new(0.0, 0.0, 0.5, 0.0),
    cgmath::Vector4::new(0.0, 0.0, 0.5, 1.0),
);

impl CameraParams {
    fn build_view_projection_matrix(&self, aspect: f32) -> cgmath::Matrix4<f32> {
        let view = cgmath::Matrix4::from_angle_x(-self.pitch)
            * cgmath::Matrix4::from_angle_y(self.yaw)
            * cgmath::Matrix4::from_translation(-self.position);

        let proj = cgmath::perspective(cgmath::Deg(self.fovy), aspect, self.znear, self.zfar);

        return OPENGL_TO_WGPU_MATRIX * proj * view;
    }
}

// We need this for Rust to store our data correctly for the shaders
#[repr(C)]
// This is so we can store this in a buffer
#[derive(Debug, Copy, Clone, bytemuck::Pod, bytemuck::Zeroable)]
pub struct CameraUniform {
    // We can't use cgmath with bytemuck directly, so we'll have
    // to convert the Matrix4 into a 4x4 f32 array
    view_proj: [[f32; 4]; 4],
}

impl CameraUniform {
    pub fn new() -> Self {
        use cgmath::SquareMatrix;
        Self {
            view_proj: cgmath::Matrix4::identity().into(),
        }
    }

    pub fn update_view_proj(&mut self, camera_params: &CameraParams) {
        self.view_proj = camera_params
            .build_view_projection_matrix(camera_params.aspect)
            .into();
    }
}
