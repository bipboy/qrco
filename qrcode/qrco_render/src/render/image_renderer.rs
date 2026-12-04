use super::ImageRenderer;
use peniko::color::Srgb;
use vello::{
    RendererOptions, Scene,
    peniko::color::AlphaColor,
    util::{RenderContext, block_on_wgpu},
    wgpu::{
        self, Buffer, BufferDescriptor, BufferUsages, CommandEncoderDescriptor, Device, Extent3d,
        Queue, TexelCopyBufferInfo, TexelCopyBufferLayout, Texture, TextureDescriptor,
        TextureDimension, TextureFormat, TextureUsages, TextureView, TextureViewDescriptor,
    },
};

use super::DEFAULT_THREADS;

pub struct QrcoImageRenderer {
    size: Extent3d,
    device: Device,
    queue: Queue,
    renderer: vello::Renderer,
    scene: Scene,
    texture: Texture,
    texture_view: TextureView,
    background_color: Option<(u8, u8, u8, u8)>,
    gpu_buffers: [Buffer; 2],
    current_buffer: usize,
    mapped_buffers: [Option<Box<[u8]>>; 2],
}

impl ImageRenderer for QrcoImageRenderer {
    fn new(width: u32, height: u32, background_color: Option<(u8, u8, u8, u8)>) -> Self {
        let size = Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        };

        // Create render context
        let mut context = RenderContext::new();

        // Setup device
        let device_id =
            pollster::block_on(context.device(None)).expect("No compatible device found");
        let device_handle = context.devices.remove(device_id);
        let device = device_handle.device;
        let queue = device_handle.queue;

        // Create renderer
        let renderer = vello::Renderer::new(
            &device,
            RendererOptions {
                use_cpu: false,
                antialiasing_support: vello::AaSupport::all(),
                num_init_threads: DEFAULT_THREADS,
                ..Default::default()
            },
        )
        .expect("Got non-Send/Sync error from creating renderer");

        let texture = device.create_texture(&TextureDescriptor {
            label: Some("Target texture"),
            size,
            mip_level_count: 1,
            sample_count: 1,
            dimension: TextureDimension::D2,
            format: TextureFormat::Rgba8Unorm,
            usage: TextureUsages::STORAGE_BINDING | TextureUsages::COPY_SRC,
            view_formats: &[],
        });

        let texture_view = texture.create_view(&TextureViewDescriptor::default());

        // Align the buffer width to the device alignment.
        // For wgpu, this is 256 bytes * 4 (RGBA) = 1024 bytes.
        // TODO: Profile this optimization; its value is still uncertain.
        let align = device.limits().min_storage_buffer_offset_alignment as u32;
        let padded_byte_width = (width * 4).next_multiple_of(align);
        let buffer_size = padded_byte_width as u64 * height as u64;

        let gpu_buffers = [
            Self::create_buffer(&device, buffer_size, "gpu_buffer_0"),
            Self::create_buffer(&device, buffer_size, "gpu_buffer_1"),
        ];

        Self {
            size,
            device,
            queue,
            renderer,
            texture,
            texture_view,
            gpu_buffers,
            current_buffer: 0,
            mapped_buffers: [None, None],
            scene: Scene::new(),
            background_color,
        }
    }

    fn render<F: FnOnce(&mut Scene)>(&mut self, draw_fn: F, cpu_buffer: &mut Vec<u8>) {
        draw_fn(&mut self.scene);
        self.render_internal_scene(cpu_buffer);
    }
}

impl QrcoImageRenderer {
    fn create_buffer(device: &Device, size: u64, label: &str) -> Buffer {
        device.create_buffer(&BufferDescriptor {
            label: Some(label),
            size,
            usage: BufferUsages::MAP_READ | BufferUsages::COPY_DST,
            mapped_at_creation: false,
        })
    }

    fn render_internal_scene(&mut self, cpu_buffer: &mut Vec<u8>) {
        let (r, g, b, a) = self.background_color.unwrap_or((0, 0, 0, 0));
        let background_color: AlphaColor<Srgb> = AlphaColor::from_rgba8(r, g, b, a);
        let render_params = vello::RenderParams {
            base_color: background_color,
            width: self.size.width,
            height: self.size.height,
            antialiasing_method: vello::AaConfig::Area,
        };

        self.renderer
            .render_to_texture(
                &self.device,
                &self.queue,
                &self.scene,
                &self.texture_view,
                &render_params,
            )
            .expect("Got non-Send/Sync error from rendering");

        let mut encoder = self
            .device
            .create_command_encoder(&CommandEncoderDescriptor {
                label: Some("Copy out buffer"),
            });

        let padded_byte_width = (self.size.width * 4).next_multiple_of(256);

        let current_gpu_buffer = &self.gpu_buffers[self.current_buffer];

        // Unmap the current buffer before using it
        if self.mapped_buffers[self.current_buffer].is_some() {
            current_gpu_buffer.unmap();
            self.mapped_buffers[self.current_buffer] = None;
        }

        encoder.copy_texture_to_buffer(
            self.texture.as_image_copy(),
            TexelCopyBufferInfo {
                buffer: current_gpu_buffer,
                layout: TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(padded_byte_width),
                    rows_per_image: None,
                },
            },
            self.size,
        );

        self.queue.submit([encoder.finish()]);

        // Map the buffer for reading
        let slice = current_gpu_buffer.slice(..);
        let (sender, receiver) = futures_intrusive::channel::shared::oneshot_channel();

        slice.map_async(wgpu::MapMode::Read, move |result| {
            sender.send(result).unwrap();
        });

        self.device
            .poll(wgpu::PollType::Wait {
                submission_index: None,
                timeout: None,
            })
            .unwrap();

        if let Some(recv_result) = block_on_wgpu(&self.device, receiver.receive()) {
            recv_result.unwrap();
        } else {
            panic!("channel was closed");
        }

        let buffer_view = slice.get_mapped_range();
        let data = buffer_view
            .as_ref()
            .expect("Failed to get mapped range")
            .to_vec();

        drop(buffer_view); // Release the buffer view

        // Copy data to CPU buffer
        cpu_buffer.clear();
        cpu_buffer.reserve((self.size.width * self.size.height * 4) as usize);

        for row in 0..self.size.height {
            let start = (row * padded_byte_width) as usize;
            cpu_buffer.extend(&data[start..start + (self.size.width * 4) as usize]);
        }

        // Switch buffers
        self.current_buffer = (self.current_buffer + 1) % 2;

        // Empty the Vello scene (memory optimisation)
        self.scene.reset();
    }
}
