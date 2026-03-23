use glam::{Mat4, Vec3, vec3, vec4};
use sdl3::{gpu::*, video::Window};
use std::{error::Error, mem::offset_of};

const MISC_BUFFER_SIZE: u32 = 1 << 20;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Transform {
    pub position: Vec3,
    pub scale: Vec3,
}

pub struct Camera {
    pub transform: Transform,
    pub yaw: f32,
    pub pitch: f32,
    pub fov: f32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MiscData {
    pub transform: Transform,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct Vertex {
    position: Vec3,
    normal: Vec3,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct IndexTriangle {
    a: u32,
    b: u32,
    c: u32,
}

pub struct Video<'a> {
    pub camera: Camera,
    draw_queue: Vec<MiscData>,
    frame_index: usize,
    depth_texture: Texture<'a>,
    vertex_buffer: Buffer,
    index_buffer: Buffer,
    misc_buffer: Buffer,
    misc_transfer_buffers: Box<[TransferBuffer]>,
    pipeline: GraphicsPipeline,
    gpu: Device,
    window: Window,
}

impl Camera {
    pub fn forward(&self) -> Vec3 {
        let (sy, cy) = self.yaw.sin_cos();
        let (sp, cp) = self.pitch.sin_cos();

        vec3(cp * sy, cp * cy, sp)
    }

    pub fn right(&self) -> Vec3 {
        let (sy, cy) = self.yaw.sin_cos();

        vec3(cy, -sy, 0.0)
    }

    pub fn up(&self) -> Vec3 {
        self.right().cross(self.forward())
    }
}

impl Video<'_> {
    pub fn new(subsystem: sdl3::VideoSubsystem) -> Result<Self, Box<dyn Error>> {
        let window = subsystem.window("Hello, world", 1280, 720).build()?;
        let gpu = Device::new(ShaderFormat::SPIRV, true)?.with_window(&window)?;

        let shaders = Shaders::load(&gpu)?;

        let pipeline = gpu
            .create_graphics_pipeline()
            .with_vertex_shader(&shaders.vertex)
            .with_fragment_shader(&shaders.fragment)
            .with_primitive_type(PrimitiveType::TriangleList)
            .with_depth_stencil_state(
                DepthStencilState::new()
                    .with_compare_op(CompareOp::Less)
                    .with_enable_depth_test(true)
                    .with_enable_depth_write(true),
            )
            .with_vertex_input_state(
                VertexInputState::new()
                    .with_vertex_buffer_descriptions(&[
                        VertexBufferDescription::new()
                            .with_slot(0)
                            .with_pitch(size_of::<Vertex>() as u32)
                            .with_input_rate(VertexInputRate::Vertex),
                        VertexBufferDescription::new()
                            .with_slot(1)
                            .with_pitch(size_of::<MiscData>() as u32)
                            .with_input_rate(VertexInputRate::Instance),
                    ])
                    .with_vertex_attributes(&[
                        // static vertex buffer
                        VertexAttribute::new()
                            .with_location(0)
                            .with_buffer_slot(0)
                            .with_format(VertexElementFormat::Float3)
                            .with_offset(0),
                        VertexAttribute::new()
                            .with_location(1)
                            .with_buffer_slot(0)
                            .with_format(VertexElementFormat::Float3)
                            .with_offset(offset_of!(Vertex, normal) as u32),
                        // misc instance buffer
                        VertexAttribute::new()
                            .with_location(2)
                            .with_buffer_slot(1)
                            .with_format(VertexElementFormat::Float3)
                            .with_offset(offset_of!(MiscData, transform.position) as u32),
                        VertexAttribute::new()
                            .with_location(3)
                            .with_buffer_slot(1)
                            .with_format(VertexElementFormat::Float3)
                            .with_offset(offset_of!(MiscData, transform.scale) as u32),
                    ]),
            )
            .with_target_info(
                GraphicsPipelineTargetInfo::new()
                    .with_color_target_descriptions(&[ColorTargetDescription::new()
                        .with_format(TextureFormat::B8g8r8a8Unorm)
                        .with_blend_state(
                            ColorTargetBlendState::new()
                                .with_src_color_blendfactor(BlendFactor::SrcAlpha)
                                .with_dst_color_blendfactor(BlendFactor::OneMinusSrcAlpha)
                                .with_color_blend_op(BlendOp::Add)
                                .with_src_alpha_blendfactor(BlendFactor::One)
                                .with_dst_alpha_blendfactor(BlendFactor::OneMinusSrcAlpha)
                                .with_alpha_blend_op(BlendOp::Add)
                                .with_enable_blend(true),
                        )])
                    .with_depth_stencil_format(TextureFormat::D32Float)
                    .with_has_depth_stencil_target(true),
            )
            .build()?;

        let misc_transfer_buffers = Box::new([
            gpu.create_transfer_buffer()
                .with_usage(TransferBufferUsage::UPLOAD)
                .with_size(MISC_BUFFER_SIZE)
                .build()?,
            gpu.create_transfer_buffer()
                .with_usage(TransferBufferUsage::UPLOAD)
                .with_size(MISC_BUFFER_SIZE)
                .build()?,
            gpu.create_transfer_buffer()
                .with_usage(TransferBufferUsage::UPLOAD)
                .with_size(MISC_BUFFER_SIZE)
                .build()?,
        ]);

        let (vertex_buffer, index_buffer, misc_buffer) = Video::create_buffers(&gpu)?;

        let depth_texture = gpu.create_texture(
            TextureCreateInfo::new()
                .with_type(TextureType::_2D)
                .with_format(TextureFormat::D32Float)
                .with_usage(TextureUsage::DEPTH_STENCIL_TARGET)
                .with_width(1280)
                .with_height(720)
                .with_layer_count_or_depth(1)
                .with_num_levels(1),
        )?;

        Ok(Video {
            camera: Camera {
                transform: Transform {
                    position: Vec3::ZERO,
                    scale: Vec3::ONE,
                },
                yaw: 0.0,
                pitch: 0.0,
                fov: 90.0,
            },
            draw_queue: Vec::new(),
            frame_index: 0,
            depth_texture,
            vertex_buffer,
            index_buffer,
            misc_buffer,
            misc_transfer_buffers,
            pipeline,
            gpu,
            window,
        })
    }

    fn create_buffers(gpu: &Device) -> Result<(Buffer, Buffer, Buffer), sdl3::Error> {
        let vertices = [
            // bottom face
            Vertex {
                position: vec3(-0.5, -0.5, -0.5),
                normal: vec3(-1.0, -1.0, -1.0).normalize(),
            },
            Vertex {
                position: vec3(0.5, -0.5, -0.5),
                normal: vec3(1.0, -1.0, -1.0).normalize(),
            },
            Vertex {
                position: vec3(-0.5, 0.5, -0.5),
                normal: vec3(-1.0, 1.0, -1.0).normalize(),
            },
            Vertex {
                position: vec3(0.5, 0.5, -0.5),
                normal: vec3(1.0, 1.0, -1.0).normalize(),
            },
            // top face
            Vertex {
                position: vec3(-0.5, -0.5, 0.5),
                normal: vec3(-1.0, -1.0, 1.0).normalize(),
            },
            Vertex {
                position: vec3(0.5, -0.5, 0.5),
                normal: vec3(1.0, -1.0, 1.0).normalize(),
            },
            Vertex {
                position: vec3(-0.5, 0.5, 0.5),
                normal: vec3(-1.0, 1.0, 1.0).normalize(),
            },
            Vertex {
                position: vec3(0.5, 0.5, 0.5),
                normal: vec3(1.0, 1.0, 1.0).normalize(),
            },
            // front face
            Vertex {
                position: vec3(-0.5, -0.5, -0.5),
                normal: vec3(-1.0, -1.0, -1.0).normalize(),
            },
            Vertex {
                position: vec3(0.5, -0.5, -0.5),
                normal: vec3(1.0, -1.0, -1.0).normalize(),
            },
            Vertex {
                position: vec3(-0.5, -0.5, 0.5),
                normal: vec3(-1.0, -1.0, 1.0).normalize(),
            },
            Vertex {
                position: vec3(0.5, -0.5, 0.5),
                normal: vec3(1.0, -1.0, 1.0).normalize(),
            },
            // back face
            Vertex {
                position: vec3(-0.5, 0.5, -0.5),
                normal: vec3(-1.0, 1.0, -1.0).normalize(),
            },
            Vertex {
                position: vec3(0.5, 0.5, -0.5),
                normal: vec3(1.0, 1.0, -1.0).normalize(),
            },
            Vertex {
                position: vec3(-0.5, 0.5, 0.5),
                normal: vec3(-1.0, 1.0, 1.0).normalize(),
            },
            Vertex {
                position: vec3(0.5, 0.5, 0.5),
                normal: vec3(1.0, 1.0, 1.0).normalize(),
            },
            // left face
            Vertex {
                position: vec3(-0.5, -0.5, -0.5),
                normal: vec3(-1.0, -1.0, -1.0).normalize(),
            },
            Vertex {
                position: vec3(-0.5, 0.5, -0.5),
                normal: vec3(-1.0, 1.0, -1.0).normalize(),
            },
            Vertex {
                position: vec3(-0.5, -0.5, 0.5),
                normal: vec3(-1.0, -1.0, 1.0).normalize(),
            },
            Vertex {
                position: vec3(-0.5, 0.5, 0.5),
                normal: vec3(-1.0, 1.0, 1.0).normalize(),
            },
            // right face
            Vertex {
                position: vec3(0.5, -0.5, -0.5),
                normal: vec3(1.0, -1.0, -1.0).normalize(),
            },
            Vertex {
                position: vec3(0.5, 0.5, -0.5),
                normal: vec3(1.0, 1.0, -1.0).normalize(),
            },
            Vertex {
                position: vec3(0.5, -0.5, 0.5),
                normal: vec3(1.0, -1.0, 1.0).normalize(),
            },
            Vertex {
                position: vec3(0.5, 0.5, 0.5),
                normal: vec3(1.0, 1.0, 1.0).normalize(),
            },
        ];

        let indices = [
            // bottom
            IndexTriangle { a: 0, b: 1, c: 2 },
            IndexTriangle { a: 1, b: 3, c: 2 },
            // top
            IndexTriangle { a: 4, b: 5, c: 6 },
            IndexTriangle { a: 5, b: 7, c: 6 },
            // front
            IndexTriangle { a: 8, b: 9, c: 10 },
            IndexTriangle { a: 9, b: 11, c: 10 },
            // back
            IndexTriangle {
                a: 12,
                b: 13,
                c: 14,
            },
            IndexTriangle {
                a: 13,
                b: 15,
                c: 14,
            },
            // left
            IndexTriangle {
                a: 16,
                b: 17,
                c: 18,
            },
            IndexTriangle {
                a: 17,
                b: 19,
                c: 18,
            },
            // right
            IndexTriangle {
                a: 20,
                b: 21,
                c: 22,
            },
            IndexTriangle {
                a: 21,
                b: 23,
                c: 22,
            },
        ];

        let vertex_size = size_of::<Vertex>() as u32 * vertices.len() as u32;
        let index_size = size_of::<IndexTriangle>() as u32 * indices.len() as u32;

        let vertex_buffer = gpu
            .create_buffer()
            .with_usage(BufferUsageFlags::VERTEX)
            .with_size(vertex_size)
            .build()?;

        let index_buffer = gpu
            .create_buffer()
            .with_usage(BufferUsageFlags::INDEX)
            .with_size(index_size)
            .build()?;

        let misc_buffer = gpu
            .create_buffer()
            .with_usage(BufferUsageFlags::VERTEX)
            .with_size(MISC_BUFFER_SIZE)
            .build()?;

        let vertex_transfer_buffer = gpu
            .create_transfer_buffer()
            .with_usage(TransferBufferUsage::UPLOAD)
            .with_size(vertex_size)
            .build()?;
        let index_transfer_buffer = gpu
            .create_transfer_buffer()
            .with_usage(TransferBufferUsage::UPLOAD)
            .with_size(index_size)
            .build()?;

        let mut map = vertex_transfer_buffer.map::<Vertex>(gpu, false);
        map.mem_mut()[..vertices.len()].copy_from_slice(&vertices);
        map.unmap();

        let mut map = index_transfer_buffer.map::<IndexTriangle>(gpu, false);
        map.mem_mut()[..indices.len()].copy_from_slice(&indices);
        map.unmap();

        let cmd = gpu.acquire_command_buffer()?;
        let cp = gpu.begin_copy_pass(&cmd)?;
        cp.upload_to_gpu_buffer(
            TransferBufferLocation::new().with_transfer_buffer(&vertex_transfer_buffer),
            BufferRegion::new()
                .with_buffer(&vertex_buffer)
                .with_size(vertex_size),
            false,
        );
        cp.upload_to_gpu_buffer(
            TransferBufferLocation::new().with_transfer_buffer(&index_transfer_buffer),
            BufferRegion::new()
                .with_buffer(&index_buffer)
                .with_size(index_size),
            false,
        );
        gpu.end_copy_pass(cp);
        cmd.submit()?;

        Ok((vertex_buffer, index_buffer, misc_buffer))
    }

    pub fn render(&mut self) -> Result<(), Box<dyn Error>> {
        let mut cmd = self.gpu.acquire_command_buffer()?;
        let i = self.frame_index % self.misc_transfer_buffers.len();
        let misc_transfer_buffer = &self.misc_transfer_buffers[i];

        let mut map = misc_transfer_buffer.map::<MiscData>(&self.gpu, false);
        let data = map.mem_mut();

        data[..self.draw_queue.len()].copy_from_slice(&self.draw_queue);

        map.unmap();

        let cp = self.gpu.begin_copy_pass(&cmd)?;
        cp.upload_to_gpu_buffer(
            TransferBufferLocation::new().with_transfer_buffer(misc_transfer_buffer),
            BufferRegion::new()
                .with_buffer(&self.misc_buffer)
                .with_size(size_of::<MiscData>() as u32 * self.draw_queue.len() as u32),
            false,
        );

        self.gpu.end_copy_pass(cp);

        let right = self.camera.right();
        let up = self.camera.up();
        let forward = self.camera.forward();

        // turns world space into view space
        // the convention I'm using is
        // -1 to 1
        // +x is right
        // +y is up
        // +z is forward
        let camera_matrix = Mat4 {
            x_axis: vec4(right.x, up.x, forward.x, 0.0),
            y_axis: vec4(right.y, up.y, forward.y, 0.0),
            z_axis: vec4(right.z, up.z, forward.z, 0.0),
            w_axis: vec4(
                -self.camera.transform.position.dot(right),
                -self.camera.transform.position.dot(up),
                -self.camera.transform.position.dot(forward),
                1.0,
            ),
        };

        let fov_multiplier = 1.0 / (self.camera.fov.to_radians() / 2.0).tan();
        let near = 0.1;
        // let far = 100.0;

        // let z_multiplier = far / (far - near);
        // let z_adder = -far * near / (far - near);
        let z_multiplier = 1.0;
        let z_adder = -near;

        // turns view space into clip space
        // account for aspect ratio here
        let perspective_matrix = Mat4 {
            x_axis: vec4(fov_multiplier * 9.0 / 16.0, 0.0, 0.0, 0.0),
            y_axis: vec4(0.0, fov_multiplier, 0.0, 0.0),
            z_axis: vec4(0.0, 0.0, z_multiplier, 1.0),
            w_axis: vec4(0.0, 0.0, z_adder, 0.0),
        };

        cmd.push_vertex_uniform_data(0, &(perspective_matrix * camera_matrix));
        cmd.push_fragment_uniform_data(0, &vec3(0.0, 0.0, -1.0).normalize());

        let swapchain = cmd.wait_and_acquire_swapchain_texture(&self.window)?;
        let color_targets = [ColorTargetInfo::default()
            .with_texture(&swapchain)
            .with_load_op(LoadOp::CLEAR)
            .with_store_op(StoreOp::STORE)
            .with_clear_color(sdl3::pixels::Color::BLACK)];

        let depth_stencil_target = DepthStencilTargetInfo::new()
            .with_texture(&mut self.depth_texture)
            .with_clear_depth(1.0)
            .with_load_op(LoadOp::CLEAR)
            .with_store_op(StoreOp::DONT_CARE);

        let render =
            self.gpu
                .begin_render_pass(&cmd, &color_targets, Some(&depth_stencil_target))?;

        render.bind_vertex_buffers(
            0,
            &[
                BufferBinding::new().with_buffer(&self.vertex_buffer),
                BufferBinding::new().with_buffer(&self.misc_buffer),
            ],
        );
        render.bind_index_buffer(
            &BufferBinding::new().with_buffer(&self.index_buffer),
            IndexElementSize::_32BIT,
        );
        render.bind_graphics_pipeline(&self.pipeline);
        render.draw_indexed_primitives(6 * 6, self.draw_queue.len() as u32, 0, 0, 0);

        self.gpu.end_render_pass(render);

        cmd.submit()?;

        let (width, height) = self.window.size();

        if width != self.depth_texture.width() || height != self.depth_texture.height() {
            self.depth_texture = self.gpu.create_texture(
                TextureCreateInfo::new()
                    .with_type(TextureType::_2D)
                    .with_format(TextureFormat::D32Float)
                    .with_usage(TextureUsage::DEPTH_STENCIL_TARGET)
                    .with_width(width)
                    .with_height(height)
                    .with_layer_count_or_depth(1)
                    .with_num_levels(1),
            )?;
        }

        self.frame_index += 1;
        self.draw_queue.clear();
        Ok(())
    }

    pub fn draw(&mut self, data: MiscData) {
        self.draw_queue.push(data);
    }

    pub fn get_window(&self) -> &Window {
        &self.window
    }
}

struct Shaders {
    vertex: Shader,
    fragment: Shader,
}

impl Shaders {
    fn load(gpu: &Device) -> Result<Self, sdl3::Error> {
        let vertex = gpu
            .create_shader()
            .with_code(
                ShaderFormat::SPIRV,
                include_bytes!("../shaders/vertex.vert.spv"),
                ShaderStage::Vertex,
            )
            .with_uniform_buffers(1)
            .build()?;

        let fragment = gpu
            .create_shader()
            .with_code(
                ShaderFormat::SPIRV,
                include_bytes!("../shaders/fragment.frag.spv"),
                ShaderStage::Fragment,
            )
            .with_uniform_buffers(1)
            .build()?;

        Ok(Shaders { vertex, fragment })
    }
}
