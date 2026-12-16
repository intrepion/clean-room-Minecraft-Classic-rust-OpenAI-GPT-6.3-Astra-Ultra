//! Windkiln's shared renderer. The embedding application owns its window and event loop.
mod geometry;
pub use geometry::{Face, append_peer, mesh_voxels};
pub use tiles::atlas;
mod tiles;
use bytemuck::{Pod, Zeroable};
use glam::{Mat4, Vec3, Vec4};
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};
pub use wgpu;
use wgpu::util::DeviceExt;
use windkiln_engine::{Game, WATER};

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct Camera {
    projection: [[f32; 4]; 4],
    inverse: [[f32; 4]; 4],
    eye_time: [f32; 4],
    screen: [f32; 4],
    picked: [f32; 4],
}

impl Camera {
    fn new(game: &Game, time: f32, preview: bool, viewport: &wgpu::SurfaceConfiguration) -> Self {
        let w = viewport.width as f32;
        let h = viewport.height as f32;
        let ratio = w / h;
        let (eye, dir, fov) = if preview {
            let offset = if ratio < 1. { 0. } else { ratio * 5.35 };
            let center = Vec3::new(40.5 - offset, 31.7, 27.5);
            let eye = Vec3::new(31.0 + 0.85 * (time * 0.064).sin(), 36.3, 56.);
            (eye, (center - eye).normalize(), 0.90)
        } else {
            (
                Vec3::from(game.eye()),
                Vec3::from(game.direction()).normalize(),
                1.18,
            )
        };
        // Right-handed projection with WebGPU's [0, 1] depth range.
        let focal = 1. / (fov * 0.5_f32).tan();
        let depth = 260. / (0.04 - 260.);
        let projection = Mat4::from_cols(
            Vec4::X * (focal / ratio),
            Vec4::Y * focal,
            Vec4::new(0., 0., depth, -1.),
            Vec4::Z * (depth * 0.04),
        );
        let right = dir.cross(Vec3::Y).normalize();
        let up = right.cross(dir);
        let view = Mat4::from_rows(
            right.extend(-right.dot(eye)),
            up.extend(-up.dot(eye)),
            (-dir).extend(dir.dot(eye)),
            Vec4::W,
        );
        let p = projection * view;
        let [x, y, z] = eye.floor().as_ivec3().to_array();
        let picked = if preview { None } else { game.target() }.map_or(Vec3::splat(-50.), |hit| {
            Vec3::from_array(hit.cell.map(|v| v as f32 + 0.5))
        });
        Self {
            projection: p.to_cols_array_2d(),
            inverse: p.inverse().to_cols_array_2d(),
            eye_time: eye.extend(time).to_array(),
            screen: [
                w,
                h,
                u8::from(viewport.format.has_srgb_suffix()).into(),
                u8::from(preview).into(),
            ],
            picked: picked
                .extend(u8::from(game.block(x, y, z) == WATER).into())
                .to_array(),
        }
    }
}

/// The host retains ownership of its event loop, input, and simulation clock.
/// Recreate this object on a newly attached native surface after surface loss.
pub struct Renderer<'a> {
    surface: wgpu::Surface<'a>,
    config: wgpu::SurfaceConfiguration,
    device: wgpu::Device,
    queue: wgpu::Queue,
    depth: wgpu::TextureView,
    camera: wgpu::Buffer,
    pipeline: wgpu::RenderPipeline,
    bindings: wgpu::BindGroup,
    atlas: wgpu::TextureView,
    overlay: wgpu::Texture,
    terrain: Option<(u64, wgpu::Buffer, u32)>,
    mills: Vec<Vec3>,
    moving: Vec<Face>,
    peers: Vec<[f32; 5]>,
    backend: String,
    lost: Arc<AtomicBool>,
}

fn texture(width: u32, height: u32, depth: bool) -> wgpu::TextureDescriptor<'static> {
    wgpu::TextureDescriptor {
        label: None,
        size: wgpu::Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: if depth {
            wgpu::TextureFormat::Depth24Plus
        } else {
            wgpu::TextureFormat::Rgba8Unorm
        },
        usage: if depth {
            wgpu::TextureUsages::RENDER_ATTACHMENT
        } else {
            wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST
        },
        view_formats: &[],
        texture_binding_view_dimension: None,
    }
}

/// A premultiplied sRGB RGBA8 buffer supplied by a native UI framework.
pub struct Bitmap<'a> {
    pub origin: [i32; 2],
    pub size: [u32; 2],
    pub pixels: &'a [u8],
}

fn bindings(
    device: &wgpu::Device,
    pipeline: &wgpu::RenderPipeline,
    camera: &wgpu::Buffer,
    atlas: &wgpu::TextureView,
    overlay: &wgpu::Texture,
) -> wgpu::BindGroup {
    let image = overlay.create_view(&Default::default());
    device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: None,
        layout: &pipeline.get_bind_group_layout(0),
        entries: &[
            wgpu::BindGroupEntry {
                binding: 0,
                resource: camera.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 1,
                resource: wgpu::BindingResource::TextureView(atlas),
            },
            wgpu::BindGroupEntry {
                binding: 2,
                resource: wgpu::BindingResource::TextureView(&image),
            },
        ],
    })
}

impl<'a> Renderer<'a> {
    pub async fn new(
        instance: &wgpu::Instance,
        surface: wgpu::Surface<'a>,
        width: u32,
        height: u32,
    ) -> Result<Self, String> {
        let adapter = instance
            .request_adapter(&wgpu::RequestAdapterOptions {
                compatible_surface: Some(&surface),
                ..Default::default()
            })
            .await
            .map_err(|e| e.to_string())?;
        let backend = format!("{:?}", adapter.get_info().backend);
        let (device, queue) = adapter
            .request_device(&wgpu::DeviceDescriptor {
                required_limits: wgpu::Limits::downlevel_webgl2_defaults()
                    .using_resolution(adapter.limits()),
                ..Default::default()
            })
            .await
            .map_err(|e| e.to_string())?;
        let lost = Arc::new(AtomicBool::new(false));
        let on_loss = Arc::clone(&lost);
        device.set_device_lost_callback(move |_, _| on_loss.store(true, Ordering::Relaxed));
        let config = surface
            .get_default_config(&adapter, width.max(1), height.max(1))
            .ok_or("No compatible surface format")?;
        surface.configure(&device, &config);
        let depth = device
            .create_texture(&texture(config.width, config.height, true))
            .create_view(&Default::default());
        let camera = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("camera"),
            size: size_of::<Camera>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let shader = device.create_shader_module(wgpu::include_wgsl!("scene.wgsl"));
        let attributes = wgpu::vertex_attr_array![
            0 => Float32x4,
            1 => Float32x3,
            2 => Float32x3,
            3 => Float32x4
        ];
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("Windkiln"),
            layout: None,
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vertex"),
                compilation_options: Default::default(),
                buffers: &[Some(wgpu::VertexBufferLayout {
                    array_stride: size_of::<Face>() as u64,
                    step_mode: wgpu::VertexStepMode::Instance,
                    attributes: &attributes,
                })],
            },
            primitive: Default::default(),
            depth_stencil: Some(wgpu::DepthStencilState {
                format: wgpu::TextureFormat::Depth24Plus,
                depth_write_enabled: Some(true),
                depth_compare: Some(wgpu::CompareFunction::LessEqual),
                stencil: Default::default(),
                bias: Default::default(),
            }),
            multisample: Default::default(),
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fragment"),
                compilation_options: Default::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format: config.format,
                    blend: Some(wgpu::BlendState::ALPHA_BLENDING),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            multiview_mask: None,
            cache: None,
        });
        let atlas = device
            .create_texture_with_data(
                &queue,
                &texture(16, 16 * tiles::TILE_COUNT, false),
                wgpu::util::TextureDataOrder::LayerMajor,
                &tiles::atlas(),
            )
            .create_view(&Default::default());
        let overlay = device.create_texture(&texture(1, 1, false));
        let bindings = bindings(&device, &pipeline, &camera, &atlas, &overlay);
        Ok(Self {
            surface,
            device,
            config,
            depth,
            queue,
            camera,
            pipeline,
            atlas,
            overlay,
            bindings,
            terrain: None,
            mills: Vec::new(),
            moving: Vec::new(),
            peers: Vec::new(),
            backend,
            lost,
        })
    }

    pub fn lost(&self) -> bool {
        self.lost.load(Ordering::Relaxed)
    }
    pub fn backend(&self) -> &str {
        &self.backend
    }

    pub fn resize(&mut self, w: u32, h: u32) {
        if w == 0 || h == 0 || (self.config.width, self.config.height) == (w, h) {
            return;
        }
        self.config.width = w;
        self.config.height = h;
        self.surface.configure(&self.device, &self.config);
        self.depth = self
            .device
            .create_texture(&texture(w, h, true))
            .create_view(&Default::default());
    }

    /// Call when replacing a game with a different save at the same revision.
    pub fn invalidate(&mut self) {
        self.terrain = None;
    }

    /// Replace remote couriers. Each pose is feet XYZ, yaw and pitch in radians.
    /// Passing an empty slice clears the session on disconnect.
    pub fn set_peers(&mut self, peers: &[[f32; 5]]) {
        self.peers.clear();
        self.peers.extend(peers.iter().take(16));
    }

    pub fn draw(
        &mut self,
        game: &Game,
        time: f32,
        preview: bool,
        hud: &[Face],
    ) -> Result<(), String> {
        self.draw_composited(game, time, preview, hud, None)
    }

    pub fn draw_composited(
        &mut self,
        game: &Game,
        time: f32,
        preview: bool,
        hud: &[Face],
        bitmap: Option<Bitmap<'_>>,
    ) -> Result<(), String> {
        use wgpu::CurrentSurfaceTexture as Frame;
        let frame = match self.surface.get_current_texture() {
            Frame::Success(f) | Frame::Suboptimal(f) => f,
            Frame::Timeout | Frame::Occluded => return Ok(()),
            Frame::Outdated => {
                self.surface.configure(&self.device, &self.config);
                return Ok(());
            }
            Frame::Validation | Frame::Lost => return Err("Rendering surface lost".into()),
        };
        let view = frame.texture.create_view(&Default::default());
        let camera = Camera::new(game, time, preview, &self.config);
        self.queue
            .write_buffer(&self.camera, 0, bytemuck::bytes_of(&camera));
        let upload = |faces: &[Face]| {
            let buffer = self.device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("quad data"),
                size: std::mem::size_of_val(faces) as u64,
                usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            });
            self.queue
                .write_buffer(&buffer, 0, bytemuck::cast_slice(faces));
            buffer
        };
        if self
            .terrain
            .as_ref()
            .is_none_or(|(rev, _, _)| *rev != game.revision())
        {
            let (mut faces, mills) = geometry::scenery(game);
            self.mills = mills;
            faces.push(Face::zeroed()); // full-screen sky drawn at far depth
            self.terrain = Some((game.revision(), upload(&faces), faces.len() as u32));
        }
        self.moving.clear();
        geometry::rotors(&mut self.moving, &self.mills, time);
        if !preview {
            for &pose in &self.peers {
                append_peer(&mut self.moving, pose, time, game.eye());
            }
        }
        self.moving.extend_from_slice(hud);
        if let Some(Bitmap {
            origin: [x, y],
            size: [width, height],
            pixels,
        }) = bitmap
        {
            if pixels.len() as u64 != u64::from(width) * u64::from(height) * 4
                || width == 0
                || height == 0
            {
                return Err("Invalid RGBA overlay dimensions".into());
            }
            if (width, height) != (self.overlay.width(), self.overlay.height()) {
                self.overlay = self.device.create_texture(&texture(width, height, false));
                self.bindings = bindings(
                    &self.device,
                    &self.pipeline,
                    &self.camera,
                    &self.atlas,
                    &self.overlay,
                );
            }
            self.queue.write_texture(
                self.overlay.as_image_copy(),
                pixels,
                wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(width * 4),
                    rows_per_image: None,
                },
                self.overlay.size(),
            );
            let mut image = Face::rect([x as f32, y as f32, width as f32, height as f32], [255; 4]);
            image.material = -100.;
            self.moving.push(image);
        }
        let mut encoder = self.device.create_command_encoder(&Default::default());
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &self.depth,
                    depth_ops: Some(wgpu::Operations {
                        load: wgpu::LoadOp::Clear(1.),
                        store: wgpu::StoreOp::Discard,
                    }),
                    stencil_ops: None,
                }),
                ..Default::default()
            });
            pass.set_pipeline(&self.pipeline);
            pass.set_bind_group(0, &self.bindings, &[]);
            if let Some((_, buffer, n)) = &self.terrain {
                pass.set_vertex_buffer(0, buffer.slice(..));
                pass.draw(0..6, 0..*n);
            }
            if !self.moving.is_empty() {
                let sprites = upload(&self.moving);
                pass.set_vertex_buffer(0, sprites.slice(..));
                pass.draw(0..6, 0..self.moving.len() as u32);
            }
        }
        self.queue.submit([encoder.finish()]);
        self.queue.present(frame);
        Ok(())
    }
}
