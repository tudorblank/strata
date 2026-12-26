use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use bytemuck::{Pod, Zeroable};

use crate::fonts::Sheet;

// the graphics card. It gets a list of shapes, and draws all of them at once, in that order

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, Debug, PartialEq)]
pub struct Shape {
    pub a: [f32; 4], // where: left, top, width, height. A line: from, to
    pub b: [f32; 4], // a letter: where it is on the sheet. A line: which way it goes at its two ends. A head: its third corner
    pub clip: [f32; 4], // left, top, right, bottom
    pub color: [u8; 4],
    pub kind: u32,
    pub more: [f32; 2], // how round, how thick
}
pub const BOX: u32 = 0;
pub const BORDER: u32 = 1;
pub const LETTER: u32 = 2;
pub const LINE: u32 = 3;
pub const HEAD: u32 = 4;
pub const SHADOW: u32 = 5;
pub const GRID: u32 = 6;

const LAYOUT: [wgpu::VertexAttribute; 6] = wgpu::vertex_attr_array![0 => Float32x4, 1 => Float32x4, 2 => Float32x4, 3 => Unorm8x4, 4 => Uint32, 5 => Float32x2];

pub struct Gpu {
    device: wgpu::Device,
    queue: wgpu::Queue,
    pipeline: wgpu::RenderPipeline,
    screen: wgpu::Buffer,
    shapes: wgpu::Buffer,
    letters: wgpu::Texture,
    group: wgpu::BindGroup,
    linear: bool,
    pub most: u32, // pixels: the biggest picture it can make
    pub lost: Arc<AtomicBool>, // the driver gave up. Everything has to be made again
}

impl Gpu {
    pub fn new(instance: &wgpu::Instance, surface: Option<&wgpu::Surface>) -> Result<(Self, wgpu::Adapter), String> {
        let wish = |fallback| wgpu::RequestAdapterOptions { compatible_surface: surface, force_fallback_adapter: fallback, ..Default::default() };
        let adapter = pollster::block_on(instance.request_adapter(&wish(false))).or_else(|_| pollster::block_on(instance.request_adapter(&wish(true))))
            .map_err(|e| format!("no graphics card or driver that can draw this: {e}"))?;
        let limits = wgpu::Limits::downlevel_defaults().using_resolution(adapter.limits());
        let (device, queue) = pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor { required_limits: limits.clone(), ..Default::default() }))
            .map_err(|e| format!("the graphics card said no: {e}"))?;
        // without this, a mistake here would end the program
        device.on_uncaptured_error(Arc::new(|error: wgpu::Error| eprintln!("graphics card: {error}")));
        let lost = Arc::new(AtomicBool::new(false));
        let flag = lost.clone();
        device.set_device_lost_callback(move |why, _| if why != wgpu::DeviceLostReason::Destroyed { flag.store(true, Ordering::Relaxed); });

        let format = match surface { Some(surface) => pick(&surface.get_capabilities(&adapter).formats).ok_or("this screen can't show anything we can draw")?, None => PICTURE };
        let shader = device.create_shader_module(wgpu::include_wgsl!("shapes.wgsl"));
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor { label: None, entries: &[
            wgpu::BindGroupLayoutEntry { binding: 0, visibility: wgpu::ShaderStages::VERTEX_FRAGMENT, ty: wgpu::BindingType::Buffer { ty: wgpu::BufferBindingType::Uniform, has_dynamic_offset: false, min_binding_size: None }, count: None },
            wgpu::BindGroupLayoutEntry { binding: 1, visibility: wgpu::ShaderStages::FRAGMENT, ty: wgpu::BindingType::Texture { sample_type: wgpu::TextureSampleType::Float { filterable: false }, view_dimension: wgpu::TextureViewDimension::D2, multisampled: false }, count: None },
        ] });
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: None,
            layout: Some(&device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor { label: None, bind_group_layouts: &[Some(&layout)], immediate_size: 0 })),
            vertex: wgpu::VertexState { module: &shader, entry_point: Some("corner"), compilation_options: Default::default(), buffers: &[Some(wgpu::VertexBufferLayout {
                array_stride: size_of::<Shape>() as u64, step_mode: wgpu::VertexStepMode::Instance, attributes: &LAYOUT,
            })] },
            primitive: wgpu::PrimitiveState { topology: wgpu::PrimitiveTopology::TriangleStrip, ..Default::default() },
            depth_stencil: None,
            multisample: Default::default(),
            fragment: Some(wgpu::FragmentState { module: &shader, entry_point: Some("paint"), compilation_options: Default::default(), targets: &[Some(wgpu::ColorTargetState {
                format, blend: Some(wgpu::BlendState::ALPHA_BLENDING), write_mask: wgpu::ColorWrites::COLOR,
            })] }),
            multiview_mask: None,
            cache: None,
        });
        let screen = device.create_buffer(&wgpu::BufferDescriptor { label: None, size: 16, usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false });
        let letters = sheet(&device, 1);
        let group = group(&device, &pipeline, &screen, &letters);
        let shapes = room(&device, 1024);
        Ok((Self { device, queue, pipeline, screen, shapes, letters, group, linear: format.has_srgb_suffix(), most: limits.max_texture_dimension_2d, lost }, adapter))
    }

    // `sheet`: every letter we have so far. Only what's new goes to the card
    fn draw(&mut self, view: &wgpu::TextureView, size: [u32; 2], shapes: &[Shape], sheet_: &mut Sheet) {
        if self.letters.width() != sheet_.size as u32 {
            self.letters = sheet(&self.device, sheet_.size as u32);
            self.group = group(&self.device, &self.pipeline, &self.screen, &self.letters);
            sheet_.all_new();
        }
        if let Some((top, bottom)) = sheet_.take_new() {
            let (wide, high) = (sheet_.size as u32, (bottom - top) as u32);
            self.queue.write_texture(
                wgpu::TexelCopyTextureInfo { texture: &self.letters, mip_level: 0, origin: wgpu::Origin3d { x: 0, y: top as u32, z: 0 }, aspect: wgpu::TextureAspect::All },
                &sheet_.dots[top * sheet_.size..bottom * sheet_.size],
                wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(wide), rows_per_image: None },
                wgpu::Extent3d { width: wide, height: high, depth_or_array_layers: 1 },
            );
        }
        let bytes: &[u8] = bytemuck::cast_slice(shapes);
        if self.shapes.size() < bytes.len() as u64 { self.shapes = room(&self.device, shapes.len().next_power_of_two()); }
        self.queue.write_buffer(&self.shapes, 0, bytes);
        self.queue.write_buffer(&self.screen, 0, bytemuck::cast_slice(&[size[0] as f32, size[1] as f32, f32::from_bits(u32::from(self.linear)), 0.0]));
        let mut work = self.device.create_command_encoder(&Default::default());
        {
            let mut pass = work.begin_render_pass(&wgpu::RenderPassDescriptor {
                color_attachments: &[Some(wgpu::RenderPassColorAttachment { view, depth_slice: None, resolve_target: None, ops: wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color::BLACK), store: wgpu::StoreOp::Store } })],
                ..Default::default()
            });
            pass.set_pipeline(&self.pipeline);
            pass.set_bind_group(0, &self.group, &[]);
            pass.set_vertex_buffer(0, self.shapes.slice(..));
            pass.draw(0..4, 0..shapes.len() as u32);
        }
        self.queue.submit([work.finish()]);
    }
}

const PICTURE: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;

// plain numbers if we can: then colors mix the way everybody is used to
fn pick(formats: &[wgpu::TextureFormat]) -> Option<wgpu::TextureFormat> {
    use wgpu::TextureFormat::{Bgra8Unorm, Bgra8UnormSrgb, Rgba8Unorm, Rgba8UnormSrgb};
    [Bgra8Unorm, Rgba8Unorm, Bgra8UnormSrgb, Rgba8UnormSrgb].into_iter().find(|f| formats.contains(f))
}

fn sheet(device: &wgpu::Device, size: u32) -> wgpu::Texture {
    device.create_texture(&wgpu::TextureDescriptor {
        label: None, size: wgpu::Extent3d { width: size, height: size, depth_or_array_layers: 1 }, mip_level_count: 1, sample_count: 1,
        dimension: wgpu::TextureDimension::D2, format: wgpu::TextureFormat::R8Unorm, usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST, view_formats: &[], texture_binding_view_dimension: None,
    })
}

fn group(device: &wgpu::Device, pipeline: &wgpu::RenderPipeline, screen: &wgpu::Buffer, letters: &wgpu::Texture) -> wgpu::BindGroup {
    device.create_bind_group(&wgpu::BindGroupDescriptor { label: None, layout: &pipeline.get_bind_group_layout(0), entries: &[
        wgpu::BindGroupEntry { binding: 0, resource: screen.as_entire_binding() },
        wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::TextureView(&letters.create_view(&Default::default())) },
    ] })
}

fn room(device: &wgpu::Device, shapes: usize) -> wgpu::Buffer {
    device.create_buffer(&wgpu::BufferDescriptor { label: None, size: (shapes * size_of::<Shape>()) as u64, usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false })
}

// --- a window to draw in

pub struct Screen {
    instance: wgpu::Instance,
    window: Arc<winit::window::Window>,
    surface: wgpu::Surface<'static>,
    how: wgpu::SurfaceConfiguration,
    gpu: Gpu,
}

impl Screen {
    pub fn new(window: Arc<winit::window::Window>, display: winit::event_loop::OwnedDisplayHandle) -> Result<Self, String> {
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_with_display_handle_from_env(Box::new(display)));
        Self::on(instance, window)
    }

    fn on(instance: wgpu::Instance, window: Arc<winit::window::Window>) -> Result<Self, String> {
        let surface = instance.create_surface(window.clone()).map_err(|e| format!("can't draw in a window: {e}"))?;
        let (gpu, adapter) = Gpu::new(&instance, Some(&surface))?;
        let size = window.inner_size();
        let mut how = surface.get_default_config(&adapter, size.width.clamp(1, gpu.most), size.height.clamp(1, gpu.most)).ok_or("this graphics card can't draw in a window")?;
        how.format = pick(&surface.get_capabilities(&adapter).formats).unwrap_or(how.format);
        how.present_mode = wgpu::PresentMode::AutoVsync;
        surface.configure(&gpu.device, &how);
        Ok(Self { instance, window, surface, how, gpu })
    }

    // false: not this time. Ask again
    pub fn show(&mut self, shapes: &[Shape], sheet: &mut Sheet) -> Result<bool, String> {
        if self.gpu.lost.load(Ordering::Relaxed) {
            *self = Self::on(self.instance.clone(), self.window.clone())?;
            sheet.all_new();
        }
        let size = self.window.inner_size();
        if size.width == 0 || size.height == 0 { return Ok(true) }
        let want = (size.width.min(self.gpu.most), size.height.min(self.gpu.most));
        if want != (self.how.width, self.how.height) {
            (self.how.width, self.how.height) = want;
            self.surface.configure(&self.gpu.device, &self.how);
        }
        use wgpu::CurrentSurfaceTexture as Got;
        let (picture, again) = match self.surface.get_current_texture() {
            Got::Success(picture) => (picture, false),
            Got::Suboptimal(picture) => (picture, true),
            Got::Occluded => return Ok(true), // nobody sees it
            Got::Timeout => return Ok(false),
            Got::Outdated => { self.surface.configure(&self.gpu.device, &self.how); return Ok(false) }
            Got::Lost => {
                self.surface = self.instance.create_surface(self.window.clone()).map_err(|e| format!("can't draw in this window anymore: {e}"))?;
                self.surface.configure(&self.gpu.device, &self.how);
                return Ok(false);
            }
            Got::Validation => return Err("the graphics card can't draw in this window".into()),
        };
        self.gpu.draw(&picture.texture.create_view(&Default::default()), [self.how.width, self.how.height], shapes, sheet);
        self.window.pre_present_notify();
        self.gpu.queue.present(picture);
        if again { self.surface.configure(&self.gpu.device, &self.how); }
        Ok(true)
    }
}

// --- the same without a window, for the checks

#[cfg(feature = "check")]
pub struct Paper { gpu: Gpu }

#[cfg(feature = "check")]
impl Paper {
    pub fn new() -> Result<Self, String> {
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle_from_env());
        Ok(Self { gpu: Gpu::new(&instance, None)?.0 })
    }

    // red, green, blue and alpha of every pixel
    pub fn draw(&mut self, size: [u32; 2], shapes: &[Shape], sheet: &mut Sheet) -> Result<Vec<u8>, String> {
        let [width, height] = size;
        let texture = self.gpu.device.create_texture(&wgpu::TextureDescriptor {
            label: None, size: wgpu::Extent3d { width, height, depth_or_array_layers: 1 }, mip_level_count: 1, sample_count: 1,
            dimension: wgpu::TextureDimension::D2, format: PICTURE, usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC, view_formats: &[], texture_binding_view_dimension: None,
        });
        self.gpu.draw(&texture.create_view(&Default::default()), size, shapes, sheet);
        let row = (width * 4).next_multiple_of(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT);
        let copy = self.gpu.device.create_buffer(&wgpu::BufferDescriptor { label: None, size: u64::from(row * height), usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ, mapped_at_creation: false });
        let mut work = self.gpu.device.create_command_encoder(&Default::default());
        work.copy_texture_to_buffer(texture.as_image_copy(), wgpu::TexelCopyBufferInfo { buffer: &copy, layout: wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(row), rows_per_image: None } }, texture.size());
        self.gpu.queue.submit([work.finish()]);
        copy.map_async(wgpu::MapMode::Read, .., |_| {});
        self.gpu.device.poll(wgpu::PollType::wait_indefinitely()).map_err(|e| e.to_string())?;
        let bytes = copy.get_mapped_range(..).map_err(|e| e.to_string())?;
        Ok(bytes.chunks(row as usize).flat_map(|line| &line[..width as usize * 4]).copied().enumerate().map(|(i, b)| if i % 4 == 3 { 255 } else { b }).collect())
    }
}
