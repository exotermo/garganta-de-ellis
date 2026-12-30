use portal_core::{Config, Snapshot, liquid_settings::LiquidView};
use portal_render::Frame;
use portal_render::{liquid::Fluid, optics::OpticalMap};
use serde_json::{Value, json};
use std::{error::Error, sync::Arc, time::Duration};
use winit::{event_loop::OwnedDisplayHandle, window::Window};

type Result<T> = std::result::Result<T, Box<dyn Error>>;
pub struct Gpu {
    instance: wgpu::Instance,
    adapter: wgpu::Adapter,
    device: wgpu::Device,
    queue: wgpu::Queue,
    surface: Option<wgpu::Surface<'static>>,
    surface_config: Option<wgpu::SurfaceConfiguration>,
    texture: wgpu::Texture,
    bind_group: wgpu::BindGroup,
    pipeline: wgpu::RenderPipeline,
    effects: Option<crate::effects::Effects>,
    format: wgpu::TextureFormat,
    source_width: u32,
    source_height: u32,
    pub report: Value,
}

pub fn instance(backends: wgpu::Backends, display: Option<OwnedDisplayHandle>) -> wgpu::Instance {
    let mut descriptor = if let Some(display) = display {
        wgpu::InstanceDescriptor::new_with_display_handle(Box::new(display))
    } else {
        wgpu::InstanceDescriptor::new_without_display_handle()
    };
    descriptor.backends = backends;
    wgpu::Instance::new(descriptor)
}
pub fn adapter_report(adapter: &wgpu::Adapter) -> Value {
    let info = adapter.get_info();
    json!({"name":info.name,"vendor":info.vendor,"device":info.device,"device_type":format!("{:?}",info.device_type),"backend":format!("{:?}",info.backend),"driver":info.driver,"driver_info":info.driver_info,"available_features":format!("{:?}",adapter.features()),"limits":format!("{:?}",adapter.limits()),"downlevel":format!("{:?}",adapter.get_downlevel_capabilities())})
}
impl Gpu {
    pub async fn new(
        window: Option<Arc<Window>>,
        display: Option<OwnedDisplayHandle>,
        backends: wgpu::Backends,
        fallback: bool,
        width: u32,
        height: u32,
    ) -> Result<Self> {
        let instance = instance(backends, display);
        let surface = window
            .as_ref()
            .map(|w| instance.create_surface(w.clone()))
            .transpose()?;
        let adapter = instance
            .request_adapter(&wgpu::RequestAdapterOptions {
                power_preference: wgpu::PowerPreference::LowPower,
                force_fallback_adapter: fallback,
                compatible_surface: surface.as_ref(),
                ..Default::default()
            })
            .await?;
        let mut report = adapter_report(&adapter);
        let limits = wgpu::Limits::downlevel_webgl2_defaults().using_resolution(adapter.limits());
        if width > limits.max_texture_dimension_2d || height > limits.max_texture_dimension_2d {
            return Err("framebuffer exceeds adapter texture limits".into());
        }
        let (device, queue) = adapter
            .request_device(&wgpu::DeviceDescriptor {
                label: Some("portal-sim device"),
                required_features: wgpu::Features::empty(),
                required_limits: limits,
                memory_hints: wgpu::MemoryHints::MemoryUsage,
                ..Default::default()
            })
            .await?;
        let mut surface_config = None;
        let format = if let (Some(surface), Some(window)) = (&surface, &window) {
            let size = window.inner_size();
            let caps = surface.get_capabilities(&adapter);
            let mut c = surface
                .get_default_config(&adapter, size.width.max(1), size.height.max(1))
                .ok_or("adapter cannot present to this surface")?;
            c.format = caps
                .formats
                .iter()
                .copied()
                .find(wgpu::TextureFormat::is_srgb)
                .unwrap_or(c.format);
            c.present_mode = wgpu::PresentMode::Fifo;
            c.desired_maximum_frame_latency = 2;
            report["surface_formats"] = json!(
                caps.formats
                    .iter()
                    .map(|f| format!("{f:?}"))
                    .collect::<Vec<_>>()
            );
            report["selected_surface_format"] = json!(format!("{:?}", c.format));
            let format = c.format;
            surface.configure(&device, &c);
            surface_config = Some(c);
            format
        } else {
            wgpu::TextureFormat::Rgba8UnormSrgb
        };
        report["requested_features"] =
            json!("empty; no compute, storage textures or hardware ray tracing required");
        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("HUD framebuffer"),
            size: wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8UnormSrgb,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("framebuffer presentation"),
            source: wgpu::ShaderSource::Wgsl(include_str!("present.wgsl").into()),
        });
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("HUD presentation pipeline"),
            layout: None,
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vertex"),
                compilation_options: Default::default(),
                buffers: &[],
            },
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fragment"),
                compilation_options: Default::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format,
                    blend: None,
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            primitive: Default::default(),
            depth_stencil: None,
            multisample: Default::default(),
            multiview_mask: None,
            cache: None,
        });
        let view = texture.create_view(&Default::default());
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("nearest pixel sampler"),
            mag_filter: wgpu::FilterMode::Nearest,
            min_filter: wgpu::FilterMode::Nearest,
            ..Default::default()
        });
        let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("HUD image"),
            layout: &pipeline.get_bind_group_layout(0),
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(&view),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::Sampler(&sampler),
                },
            ],
        });
        Ok(Self {
            instance,
            adapter,
            device,
            queue,
            surface,
            surface_config,
            texture,
            bind_group,
            pipeline,
            effects: None,
            format,
            source_width: width,
            source_height: height,
            report,
        })
    }
    pub fn enable_effects(&mut self, config: &Config, optics: Option<&OpticalMap>) -> Result<()> {
        if config.render.width != self.source_width || config.render.height != self.source_height {
            return Err("effects dimensions must match the source framebuffer".into());
        }
        let capabilities = self
            .adapter
            .get_texture_format_features(wgpu::TextureFormat::Rgba16Float);
        if !capabilities
            .allowed_usages
            .contains(wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING)
            || !capabilities.flags.contains(
                wgpu::TextureFormatFeatureFlags::BLENDABLE
                    | wgpu::TextureFormatFeatureFlags::FILTERABLE,
            )
        {
            return Err(
                "GPU effects require renderable, filterable and blendable RGBA16Float".into(),
            );
        }
        // Post-processing works in linear space and relies on the target's sRGB encode.
        if !self.format.is_srgb() {
            return Err("GPU effects require an sRGB presentation format".into());
        }
        if !self
            .adapter
            .get_texture_format_features(wgpu::TextureFormat::Rgba32Float)
            .allowed_usages
            .contains(wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING)
        {
            return Err(
                "GPU effects require renderable RGBA32Float for precise particle depth; try --backend vulkan, or --cpu-renderer for the reference presenter".into(),
            );
        }
        self.effects = Some(crate::effects::Effects::new(
            &self.device,
            &self.queue,
            self.format,
            config,
            &self.texture.create_view(&Default::default()),
            optics,
        ));
        self.report["render_path"] = json!(
            "GPU sphere depth + additive thickness + bilateral surface + dielectric/portal HDR + half-resolution bloom + tone map/HUD"
        );
        self.report["rift_model"] = json!(
            "compact regularized phase screen + slit opening; artistic, not a dynamical Einstein solution"
        );
        self.report["particle_solver"] =
            json!("CPU PBF; particle instances uploaded, no scene framebuffer upload");
        self.report["effects_format"] =
            json!("depth Rgba32Float; HDR/thickness/bloom Rgba16Float; z-test Depth32Float");
        Ok(())
    }
    pub fn set_touch_controls(&mut self, enabled: bool) {
        if let Some(effects) = &mut self.effects {
            effects.touch_controls = enabled;
        }
    }
    pub fn set_camera(&mut self, camera: Option<portal_core::player::ViewPose>) {
        if let Some(effects) = &mut self.effects {
            effects.camera = camera;
        }
    }
    pub fn update_effects(&mut self, snapshot: &Snapshot, fluid: &Fluid, view: LiquidView) {
        if let Some(effects) = &mut self.effects {
            effects.update(&self.queue, snapshot, fluid, view);
        }
    }
    /// Handheld display drawn on the device's top screen (GPU effects only).
    pub fn update_device_screen(&mut self, frame: &Frame) {
        if let Some(effects) = &mut self.effects {
            effects.set_device_screen(&self.queue, frame);
        }
    }
    pub fn resize(&mut self, width: u32, height: u32) {
        if width == 0 || height == 0 {
            return;
        }
        if let (Some(surface), Some(c)) = (&self.surface, &mut self.surface_config) {
            let limit = self.device.limits().max_texture_dimension_2d;
            if width > limit || height > limit {
                return;
            }
            c.width = width;
            c.height = height;
            surface.configure(&self.device, c);
        }
    }
    fn upload(&self, frame: &Frame) {
        self.queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture: &self.texture,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            &frame.rgba,
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(self.source_width * 4),
                rows_per_image: Some(self.source_height),
            },
            wgpu::Extent3d {
                width: self.source_width,
                height: self.source_height,
                depth_or_array_layers: 1,
            },
        );
    }
    fn encode(
        &self,
        encoder: &mut wgpu::CommandEncoder,
        view: &wgpu::TextureView,
        width: u32,
        height: u32,
    ) {
        if let Some(effects) = &self.effects {
            let scale = (width as f32 / self.source_width as f32)
                .min(height as f32 / self.source_height as f32);
            let w = self.source_width as f32 * scale;
            let h = self.source_height as f32 * scale;
            effects.encode(
                encoder,
                view,
                ((width as f32 - w) * 0.5, (height as f32 - h) * 0.5, w, h),
            );
            return;
        }
        let attachments = [Some(wgpu::RenderPassColorAttachment {
            view,
            resolve_target: None,
            depth_slice: None,
            ops: wgpu::Operations {
                load: wgpu::LoadOp::Clear(wgpu::Color {
                    r: 0.005,
                    g: 0.01,
                    b: 0.02,
                    a: 1.0,
                }),
                store: wgpu::StoreOp::Store,
            },
        })];
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("present HUD"),
            color_attachments: &attachments,
            ..Default::default()
        });
        let scale = (width as f32 / self.source_width as f32)
            .min(height as f32 / self.source_height as f32);
        let w = self.source_width as f32 * scale;
        let h = self.source_height as f32 * scale;
        pass.set_viewport(
            (width as f32 - w) * 0.5,
            (height as f32 - h) * 0.5,
            w,
            h,
            0.0,
            1.0,
        );
        pass.set_pipeline(&self.pipeline);
        pass.set_bind_group(0, &self.bind_group, &[]);
        pass.draw(0..3, 0..1);
    }
    pub fn present(&mut self, frame: &Frame, window: &Arc<Window>) -> Result<()> {
        if window.inner_size().width == 0 || window.inner_size().height == 0 {
            return Ok(());
        }
        let Some(surface) = &self.surface else {
            return Err("no window surface".into());
        };
        let (texture, suboptimal) = match surface.get_current_texture() {
            wgpu::CurrentSurfaceTexture::Success(t) => (t, false),
            wgpu::CurrentSurfaceTexture::Suboptimal(t) => (t, true),
            wgpu::CurrentSurfaceTexture::Timeout | wgpu::CurrentSurfaceTexture::Occluded => {
                return Ok(());
            }
            wgpu::CurrentSurfaceTexture::Outdated => {
                let size = window.inner_size();
                self.resize(size.width, size.height);
                return Ok(());
            }
            wgpu::CurrentSurfaceTexture::Lost => {
                let new_surface = self.instance.create_surface(window.clone())?;
                let c = self
                    .surface_config
                    .as_ref()
                    .ok_or("missing surface configuration")?;
                if !new_surface
                    .get_capabilities(&self.adapter)
                    .formats
                    .contains(&c.format)
                {
                    return Err("recreated surface changed format; restart desktop".into());
                }
                new_surface.configure(&self.device, c);
                self.surface = Some(new_surface);
                return Ok(());
            }
            wgpu::CurrentSurfaceTexture::Validation => {
                return Err("surface validation failed".into());
            }
        };
        self.upload(frame);
        let view = texture.texture.create_view(&Default::default());
        let mut encoder = self.device.create_command_encoder(&Default::default());
        let c = self.surface_config.as_ref().unwrap();
        self.encode(&mut encoder, &view, c.width, c.height);
        self.queue.submit([encoder.finish()]);
        window.pre_present_notify();
        self.queue.present(texture);
        if suboptimal {
            let size = window.inner_size();
            self.resize(size.width, size.height);
        }
        Ok(())
    }
    /// Offscreen render/readback is a diagnostic, never part of the regular presentation loop.
    pub fn offscreen(&self, frame: &Frame) -> Result<Frame> {
        self.upload(frame);
        let size = wgpu::Extent3d {
            width: self.source_width,
            height: self.source_height,
            depth_or_array_layers: 1,
        };
        let target = self.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("offscreen probe"),
            size,
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: self.format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
        });
        let stride = (self.source_width * 4).div_ceil(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT)
            * wgpu::COPY_BYTES_PER_ROW_ALIGNMENT;
        let buffer = self.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("probe readback"),
            size: u64::from(stride) * u64::from(self.source_height),
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        let mut encoder = self.device.create_command_encoder(&Default::default());
        self.encode(
            &mut encoder,
            &target.create_view(&Default::default()),
            self.source_width,
            self.source_height,
        );
        encoder.copy_texture_to_buffer(
            wgpu::TexelCopyTextureInfo {
                texture: &target,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            wgpu::TexelCopyBufferInfo {
                buffer: &buffer,
                layout: wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(stride),
                    rows_per_image: Some(self.source_height),
                },
            },
            size,
        );
        self.queue.submit([encoder.finish()]);
        let (tx, rx) = std::sync::mpsc::channel();
        buffer
            .slice(..)
            .map_async(wgpu::MapMode::Read, move |result| {
                let _ = tx.send(result);
            });
        self.device.poll(wgpu::PollType::Wait {
            submission_index: None,
            // Generous for Vulkan in software (lavapipe), where the first frame also
            // compiles the composite shader.
            timeout: Some(Duration::from_secs(120)),
        })?;
        rx.recv_timeout(Duration::from_secs(120))??;
        let bytes = buffer.slice(..).get_mapped_range()?;
        let mut output = Frame::new(self.source_width, self.source_height);
        for y in 0..self.source_height as usize {
            output.rgba
                [y * self.source_width as usize * 4..(y + 1) * self.source_width as usize * 4]
                .copy_from_slice(
                    &bytes
                        [y * stride as usize..y * stride as usize + self.source_width as usize * 4],
                );
        }
        drop(bytes);
        buffer.unmap();
        if self.format == wgpu::TextureFormat::Bgra8UnormSrgb {
            for pixel in output.rgba.as_chunks_mut::<4>().0.iter_mut() {
                pixel.swap(0, 2);
            }
        }
        Ok(output)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use portal_core::{Simulation, State, math::Vec3};

    // Mesa llvmpipe crashed when two tests compiled these pipelines concurrently.
    // Keep driver contexts isolated; the production app already owns a single device.
    static GPU_TEST_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
    #[test]
    #[ignore = "requires a Vulkan fallback adapter; run explicitly with --ignored"]
    fn human_camera_crosses_and_sees_the_entry_again_from_the_exit() {
        use portal_core::player::{MovementInput, Player};
        let _guard = GPU_TEST_LOCK.lock().unwrap();
        let mut c =
            Config::from_toml(include_str!("../../../config/network/traversal.toml")).unwrap();
        c.render.width = 320;
        c.render.height = 240;
        let mut sim = Simulation::new(c.clone()).unwrap();
        for tick in 0..1200 {
            sim.step(if tick == 0 {
                &[portal_core::Command::Fire]
            } else {
                &[]
            });
        }
        let s = sim.snapshot();
        assert_eq!(s.state, State::Stable);
        let mut gpu =
            pollster::block_on(Gpu::new(None, None, wgpu::Backends::VULKAN, true, 320, 240))
                .unwrap();
        gpu.enable_effects(&c, None).unwrap();
        let fluid = Fluid::new(c.render.liquid.clone(), 1e-6).unwrap();
        let overlay = Frame {
            width: 320,
            height: 240,
            rgba: vec![0; 320 * 240 * 4],
        };
        let render = |gpu: &mut Gpu, player: &Player| {
            gpu.set_camera(Some(player.camera(&c)));
            gpu.update_effects(&s, &fluid, LiquidView::Surface);
            gpu.offscreen(&overlay).unwrap()
        };
        let mut player = Player::new(&c).unwrap();
        player.feet_m.z = 2.5;
        let before = render(&mut gpu, &player);
        for _ in 0..360 {
            player
                .step(
                    &c,
                    &s,
                    MovementInput {
                        forward: 1.0,
                        ..Default::default()
                    },
                    c.simulation.step_s,
                )
                .unwrap();
        }
        assert_eq!(player.traversals, 1);
        let arrival = render(&mut gpu, &player);
        assert!(changed_pixels(&before, &arrival) > 1000);
        player.look(std::f64::consts::PI, 0.0);
        let back = render(&mut gpu, &player);
        assert!(changed_pixels(&arrival, &back) > 1000);
        assert_eq!(back.rgba, render(&mut gpu, &player).rgba);
        for _ in 0..360 {
            player
                .step(
                    &c,
                    &s,
                    MovementInput {
                        forward: 1.0,
                        ..Default::default()
                    },
                    c.simulation.step_s,
                )
                .unwrap();
        }
        assert_eq!(player.traversals, 2);
        assert!(player.feet_m.z < 4.0);
        let returned = render(&mut gpu, &player);
        assert!(changed_pixels(&back, &returned) > 1000);
    }
    #[test]
    #[ignore = "requires a Vulkan fallback adapter; run explicitly with --ignored"]
    fn paired_exit_changes_the_view_and_respects_exit_orientation() {
        let _guard = GPU_TEST_LOCK.lock().unwrap();
        let mut c = Config::from_toml(include_str!("../../../config/network/demo.toml")).unwrap();
        c.render.width = 320;
        c.render.height = 240;
        let mut sim = Simulation::new(c.clone()).unwrap();
        for tick in 0..1200 {
            sim.step(if tick == 0 {
                &[portal_core::Command::Fire]
            } else {
                &[]
            });
        }
        let mut s = sim.snapshot();
        assert!(s.portal_pair.is_some());
        let mut gpu =
            pollster::block_on(Gpu::new(None, None, wgpu::Backends::VULKAN, true, 320, 240))
                .unwrap();
        gpu.enable_effects(&c, None).unwrap();
        let fluid = Fluid::new(c.render.liquid.clone(), 1e-6).unwrap();
        let overlay = Frame {
            width: 320,
            height: 240,
            rgba: vec![0; 320 * 240 * 4],
        };
        gpu.update_effects(&s, &fluid, LiquidView::Surface);
        let linked = gpu.offscreen(&overlay).unwrap();
        assert_eq!(linked.rgba, gpu.offscreen(&overlay).unwrap().rgba);
        let pair = s.portal_pair.take().unwrap();
        gpu.update_effects(&s, &fluid, LiquidView::Surface);
        let unlinked = gpu.offscreen(&overlay).unwrap();
        assert!(changed_pixels(&linked, &unlinked) > 100);
        let mut rotated = pair;
        rotated.exit = portal_core::network::Mouth::new(
            rotated.exit.center_m,
            Vec3::new(1.0, 0.0, 0.0),
            Vec3::Y,
        );
        s.portal_pair = Some(rotated);
        gpu.update_effects(&s, &fluid, LiquidView::Surface);
        assert!(changed_pixels(&linked, &gpu.offscreen(&overlay).unwrap()) > 25);
    }

    #[test]
    #[ignore = "requires a Vulkan fallback adapter; run explicitly with --ignored"]
    fn a_floor_portal_is_drawn_in_the_ground_along_the_mouth_basis() {
        use portal_core::player::ViewPose;
        let _guard = GPU_TEST_LOCK.lock().unwrap();
        let mut c =
            Config::from_toml(include_str!("../../../config/network/traversal.toml")).unwrap();
        c.render.width = 320;
        c.render.height = 240;
        let target = Vec3::new(0.0, 0.0, 1.6);
        c.world.aim = (target - c.world.emitter_m).normalized().unwrap();
        let mut sim = Simulation::new(c.clone()).unwrap();
        for tick in 0..1200 {
            sim.step(if tick == 0 {
                &[portal_core::Command::Fire]
            } else {
                &[]
            });
        }
        let s = sim.snapshot();
        assert_eq!(s.state, State::Stable);
        let entry = s.portal_pair.as_ref().unwrap().entry;
        assert!(entry.normal.y > 0.999);
        let mut gpu =
            pollster::block_on(Gpu::new(None, None, wgpu::Backends::VULKAN, true, 320, 240))
                .unwrap();
        gpu.enable_effects(&c, None).unwrap();
        let fluid = Fluid::new(c.render.liquid.clone(), 1e-6).unwrap();
        let overlay = Frame {
            width: 320,
            height: 240,
            rgba: vec![0; 320 * 240 * 4],
        };
        // Look straight down onto the mouth from 2.5 m.
        let eye = entry.center_m + Vec3::Y * 2.5 - entry.up * 0.01;
        gpu.set_camera(Some(ViewPose {
            position_m: eye,
            forward: (entry.center_m - eye).normalized().unwrap(),
            up: Vec3::Y,
        }));
        let mut render = |s: &portal_core::Snapshot| {
            gpu.update_effects(s, &fluid, LiquidView::Surface);
            gpu.offscreen(&overlay).unwrap()
        };
        let open = render(&s);
        let mut closed = s.clone();
        closed.aperture = 0.0;
        closed.portal_pair = None;
        closed.portals.clear();
        let floor = render(&closed);
        let center = |f: &Frame| {
            let mut changed = 0;
            for y in 100..140 {
                for x in 140..180 {
                    let i = (y * 320 + x) * 4;
                    let (a, b) = (&f.rgba[i..i + 3], &floor.rgba[i..i + 3]);
                    changed += usize::from(a.iter().zip(b).any(|(a, b)| a.abs_diff(*b) > 3));
                }
            }
            changed
        };
        // The middle of the view is the mouth, not the checkered floor.
        assert!(center(&open) > 1400, "{}", center(&open));
        assert!(changed_pixels(&floor, &open) > 8000);
        assert_eq!(open.rgba, render(&s).rgba);
    }
    fn changed_pixels(a: &Frame, b: &Frame) -> usize {
        a.rgba
            .as_chunks::<4>()
            .0
            .iter()
            .zip(b.rgba.as_chunks::<4>().0.iter())
            .filter(|(a, b)| a.iter().zip(*b).take(3).any(|(a, b)| a.abs_diff(*b) > 3))
            .count()
    }
    #[test]
    #[ignore = "requires a Vulkan fallback adapter; run explicitly with --ignored"]
    fn handheld_device_is_drawn_in_the_lower_right_of_the_first_person_view() {
        use portal_core::{handheld, player::Player};
        let _guard = GPU_TEST_LOCK.lock().unwrap();
        let mut c = Config::from_toml(include_str!("../../../config/handheld/co2.toml")).unwrap();
        c.render.width = 320;
        c.render.height = 240;
        let player = Player::new(&c).unwrap();
        let eye = player.camera(&c);
        let pose = handheld::grip_pose(&c, eye.position_m, eye.forward, eye.up).unwrap();
        let mut gpu =
            pollster::block_on(Gpu::new(None, None, wgpu::Backends::VULKAN, true, 320, 240))
                .unwrap();
        gpu.enable_effects(&c, None).unwrap();
        let fluid = Fluid::new(c.render.liquid.clone(), 1e-6).unwrap();
        let overlay = Frame {
            width: 320,
            height: 240,
            rgba: vec![0; 320 * 240 * 4],
        };
        let inspect = {
            let mut sim = Simulation::new(c.clone()).unwrap();
            sim.step(&[portal_core::Command::Aim {
                emitter_m: pose.emitter_m,
                sight: pose.sight,
            }]);
            crate::effects::inspection_camera(&sim.snapshot())
        };
        let mut render = |aim: Option<handheld::DevicePose>, screen: bool, camera| {
            gpu.set_camera(Some(camera));
            let mut sim = Simulation::new(c.clone()).unwrap();
            if let Some(pose) = aim {
                sim.step(&[portal_core::Command::Aim {
                    emitter_m: pose.emitter_m,
                    sight: pose.sight,
                }]);
            }
            let s = sim.snapshot();
            if screen {
                gpu.update_device_screen(&portal_render::device_display::draw(sim.config(), &s));
            }
            gpu.update_effects(&s, &fluid, LiquidView::Surface);
            gpu.offscreen(&overlay).unwrap()
        };
        // The configured emitter sits ahead of the spawn; the hand pose is near the eyes.
        let fixed = render(None, false, eye);
        let dark = render(Some(pose), false, eye);
        let hand = render(Some(pose), true, eye);
        // Orbit view of the whole model, against the same view with the device elsewhere.
        let inspected = render(Some(pose), true, inspect);
        let empty = render(None, true, inspect);
        // Optional visual evidence: PORTAL_TEST_PNG=<dir> saves both frames.
        if let Ok(dir) = std::env::var("PORTAL_TEST_PNG") {
            let dir = std::path::Path::new(&dir);
            fixed
                .save_png(&dir.join("device-fixed.png"), "configured emitter")
                .unwrap();
            hand.save_png(&dir.join("device-hand.png"), "handheld grip pose")
                .unwrap();
            dark.save_png(
                &dir.join("device-hand-dark.png"),
                "top screen without display",
            )
            .unwrap();
            inspected
                .save_png(&dir.join("device-inspect.png"), "inspection camera")
                .unwrap();
        }
        let model = changed_pixels(&empty, &inspected);
        assert!(
            model > 320 * 240 / 8,
            "device model too small in inspection: {model}"
        );
        // The top screen carries the display: lit pixels appear only after the upload.
        let screen = changed_pixels(&dark, &hand);
        assert!(screen > 150, "top screen not showing the display: {screen}");
        let (mut lower_right, mut upper_left) = (0, 0);
        for y in 0..240 {
            for x in 0..320 {
                let i = (y * 320 + x) * 4;
                if fixed.rgba[i..i + 3]
                    .iter()
                    .zip(&hand.rgba[i..i + 3])
                    .any(|(a, b)| a.abs_diff(*b) > 3)
                {
                    if x >= 160 && y >= 120 {
                        lower_right += 1;
                    } else if x < 160 && y < 120 {
                        upper_left += 1;
                    }
                }
            }
        }
        assert!(
            lower_right > 500,
            "device not visible in hand: {lower_right}"
        );
        assert!(
            lower_right > 4 * upper_left,
            "{lower_right} vs {upper_left}"
        );
    }
    #[test]
    #[ignore = "requires a Vulkan fallback adapter; run explicitly with --ignored"]
    fn connected_fronts_preserve_perspective_and_back_faces_stay_opaque() {
        use portal_core::player::ViewPose;
        let _guard = GPU_TEST_LOCK.lock().unwrap();
        let mut c =
            Config::from_toml(include_str!("../../../config/network/traversal.toml")).unwrap();
        c.render.width = 320;
        c.render.height = 240;
        // BETA's 90-degree exit makes the two mouths use different world axes.
        c.network.destinations[0] = c.network.destinations[1].clone();
        c.network.destinations[0].name = c.portal.destinations[0].clone();
        let mut sim = Simulation::new(c.clone()).unwrap();
        for tick in 0..1200 {
            sim.step(if tick == 0 {
                &[portal_core::Command::Fire]
            } else {
                &[]
            });
        }
        let s = sim.snapshot();
        assert_eq!(s.state, State::Stable);
        let pair = s.portal_pair.as_ref().unwrap();
        let mut gpu =
            pollster::block_on(Gpu::new(None, None, wgpu::Backends::VULKAN, true, 320, 240))
                .unwrap();
        let fluid = Fluid::new(c.render.liquid.clone(), 1e-6).unwrap();
        let overlay = Frame {
            width: 320,
            height: 240,
            rgba: vec![0; 320 * 240 * 4],
        };
        for mouth in [pair.entry, pair.exit] {
            for side in [-1.0, 1.0] {
                let position_m = mouth.center_m + mouth.normal * (side * 3.0);
                let camera = ViewPose {
                    position_m,
                    forward: -mouth.normal * side,
                    up: Vec3::Y,
                };
                let mut render = |enabled, state, aperture| {
                    c.render.rift.enabled = enabled;
                    gpu.enable_effects(&c, None).unwrap();
                    gpu.set_camera(Some(camera));
                    let mut snapshot = s.clone();
                    snapshot.state = state;
                    snapshot.aperture = aperture;
                    snapshot.portal_pair.as_mut().unwrap().aperture = aperture;
                    for view in &mut snapshot.portals {
                        view.stage = state;
                        view.aperture = aperture;
                        if let Some(p) = view.pair.as_mut() {
                            p.aperture = aperture;
                        }
                    }
                    gpu.update_effects(&snapshot, &fluid, LiquidView::Surface);
                    gpu.offscreen(&overlay).unwrap()
                };
                let reference = render(false, State::Stable, 1.0);
                let actual = render(true, State::Stable, 1.0);
                // A central patch well inside the opening and away from bloom:
                // enabling the exterior lens must not fold or mirror its floor.
                let mut differences = 0;
                for y in 100..140 {
                    for x in 150..170 {
                        let offset = ((y * 320 + x) * 4) as usize;
                        differences += usize::from(
                            actual.rgba[offset..offset + 3]
                                .iter()
                                .zip(&reference.rgba[offset..offset + 3])
                                .any(|(a, b)| a.abs_diff(*b) > 1),
                        );
                    }
                }
                assert_eq!(
                    differences, 0,
                    "interior perspective changed at {:?}, side {side}",
                    mouth.center_m
                );
                if side > 0.0 {
                    // Retain the exterior lens on each active front face.
                    let changed = changed_pixels(&reference, &actual);
                    assert!(
                        changed > 25,
                        "exterior lens changed {changed} pixels at {:?}",
                        mouth.center_m
                    );
                } else {
                    assert!(reference.rgba == actual.rgba, "back face was warped");
                    let closed = render(true, State::Stable, 0.0);
                    for (state, aperture) in [
                        (State::Opening, 0.25),
                        (State::Stable, 1.0),
                        (State::Collapsing, 0.25),
                    ] {
                        let back = render(true, state, aperture);
                        // The central wall patch must be the same as a closed
                        // wall, including while the front opens or collapses.
                        for y in 80..160 {
                            for x in 130..190 {
                                let offset = ((y * 320 + x) * 4) as usize;
                                assert_eq!(
                                    &closed.rgba[offset..offset + 4],
                                    &back.rgba[offset..offset + 4],
                                    "destination leaked through back at {x},{y}, {state:?}"
                                );
                            }
                        }
                    }
                }
            }
        }
    }
    #[test]
    #[ignore = "requires a Vulkan fallback adapter; run explicitly with --ignored"]
    fn rift_bends_background_outside_aperture_without_moving_foreground_or_distant_pixels() {
        let _driver_guard = GPU_TEST_LOCK.lock().unwrap();
        let mut c = Config::default();
        c.render.width = 320;
        c.render.height = 240;
        c.render.liquid.camera_position_m = Vec3::new(0., 1.5, 0.);
        c.render.liquid.camera_target_m = Vec3::new(0., 1.5, 4.);
        // The phase screen of family 40; the Ellis lens has its own test.
        c.render.rift.lens = portal_core::rift_settings::RiftLens::Artistic;
        c.render.rift.strength = 0.4;
        c.render.rift.twist = 0.;
        c.render.rift.ripple = 0.;
        c.world.obstacles.push(portal_core::scene::SolidBox {
            id: "foreground".into(),
            min_m: Vec3::new(-0.16, 1.34, 1.8),
            max_m: Vec3::new(0.16, 1.66, 2.),
        });
        let mut gpu =
            pollster::block_on(Gpu::new(None, None, wgpu::Backends::VULKAN, true, 320, 240))
                .unwrap();
        let fluid = Fluid::new(c.render.liquid.clone(), 1e-6).unwrap();
        let mut s = Simulation::new(c.clone()).unwrap().snapshot();
        s.state = State::Stable;
        s.aperture = 1.;
        s.time_s = 3.25;
        let overlay = Frame {
            width: 320,
            height: 240,
            rgba: vec![0; 320 * 240 * 4],
        };
        let render = |gpu: &mut Gpu, c: &Config, s: &Snapshot| {
            gpu.enable_effects(c, None).unwrap();
            gpu.update_effects(s, &fluid, LiquidView::Surface);
            gpu.offscreen(&overlay).unwrap()
        };
        c.render.rift.enabled = false;
        let plain = render(&mut gpu, &c, &s);
        c.render.rift.enabled = true;
        let warped = render(&mut gpu, &c, &s);
        let focal = 120. / (c.render.liquid.fov_y_degrees.to_radians() * 0.5).tan();
        let mut annulus_changes = 0;
        for y in 0..240 {
            for x in 0..320 {
                let qx = (f64::from(x) + 0.5 - 160.) / focal * 4. / 0.45;
                let qy = (120. - f64::from(y) - 0.5) / focal * 4. / 0.95;
                let radius = qx.hypot(qy);
                let offset = ((y * 320 + x) * 4) as usize;
                let difference = plain.rgba[offset..offset + 3]
                    .iter()
                    .zip(&warped.rgba[offset..offset + 3])
                    .any(|(a, b)| a.abs_diff(*b) > 3);
                if radius > 1.2 && radius < 2.15 && difference {
                    annulus_changes += 1;
                }
                if (156..164).contains(&x) && (116..124).contains(&y) {
                    assert_eq!(
                        &plain.rgba[offset..offset + 4],
                        &warped.rgba[offset..offset + 4],
                        "foreground at {x},{y}"
                    );
                }
                if radius > 3.2 {
                    assert!(!difference, "outside support at {x},{y}");
                }
            }
        }
        assert!(
            annulus_changes > 20,
            "wall must bend outside the opening; changed {annulus_changes} pixels"
        );
        assert_eq!(
            warped.rgba,
            gpu.offscreen(&overlay).unwrap().rgba,
            "rift pause must be deterministic"
        );
        s.aperture = 0.;
        let closed = render(&mut gpu, &c, &s);
        c.render.rift.enabled = false;
        assert_eq!(
            closed.rgba,
            render(&mut gpu, &c, &s).rgba,
            "closed field must be exact identity"
        );
    }
    #[test]
    #[ignore = "requires a Vulkan fallback adapter; run explicitly with --ignored"]
    fn gpu_render_graph_handles_growth_charge_occlusion_pause_and_bgra_readback() {
        let _driver_guard = GPU_TEST_LOCK.lock().unwrap();
        let mut c = Config::default();
        c.render.width = 240;
        c.render.height = 180;
        c.render.liquid.camera_position_m = Vec3::new(0.5, 1.5, -0.7);
        c.render.liquid.camera_target_m = Vec3::new(0., 1.3, 3.);
        let mut gpu =
            pollster::block_on(Gpu::new(None, None, wgpu::Backends::VULKAN, true, 240, 180))
                .unwrap();
        // Exercise the common desktop BGRA sRGB target, including screenshot swizzling.
        gpu.format = wgpu::TextureFormat::Bgra8UnormSrgb;
        gpu.enable_effects(&c, None).unwrap();
        let overlay = Frame {
            width: 240,
            height: 180,
            rgba: vec![0; 240 * 180 * 4],
        };
        // A large isolated test sphere gives a stable multi-pixel occlusion assertion.
        // The actual shot volume remains governed by the production config.
        let mut fluid = Fluid::new(c.render.liquid.clone(), 0.001).unwrap();
        let mut s = Simulation::new(c).unwrap().snapshot();
        let render = |gpu: &mut Gpu, s: &Snapshot, f: &Fluid| {
            gpu.update_effects(s, f, LiquidView::Surface);
            gpu.offscreen(&overlay).unwrap()
        };
        let idle = render(&mut gpu, &s, &fluid);
        s.state = State::Charging;
        s.time_s = 1.;
        s.charge_fraction = 0.5;
        let charge = render(&mut gpu, &s, &fluid);
        assert!(
            changed_pixels(&idle, &charge) > 20,
            "charge must animate the chamber"
        );
        assert_eq!(
            charge.rgba,
            render(&mut gpu, &s, &fluid).rgba,
            "pause must freeze every effect"
        );
        s.time_s = 1.5;
        s.charge_fraction = 0.75;
        assert!(changed_pixels(&charge, &render(&mut gpu, &s, &fluid)) > 20);
        s.state = State::Stable;
        s.aperture = 0.2;
        let small = render(&mut gpu, &s, &fluid);
        s.aperture = 1.;
        let large = render(&mut gpu, &s, &fluid);
        assert!(
            changed_pixels(&idle, &large) > changed_pixels(&idle, &small) + 200,
            "portal footprint must grow"
        );
        s.aperture = 0.;
        s.state = State::Idle;
        let baseline = render(&mut gpu, &s, &fluid);
        fluid.add(Vec3::new(0., 1.3, 4.2), Vec3::ZERO, 0.).unwrap();
        assert_eq!(
            baseline.rgba,
            render(&mut gpu, &s, &fluid).rgba,
            "wall must occlude fluid behind it, including bloom"
        );
        fluid.particles[0].position = Vec3::new(0., 1.3, 3.5);
        let front = render(&mut gpu, &s, &fluid);
        assert!(
            changed_pixels(&baseline, &front) > 5,
            "visible fluid must shade on GPU"
        );
        assert!(front.rgba.as_chunks::<4>().0.iter().all(|p| p[3] == 255));
        // The GPU overlay's cyan marker must survive the BGRA readback as RGBA.
        let mut marker = Frame {
            width: overlay.width,
            height: overlay.height,
            rgba: overlay.rgba.clone(),
        };
        marker.pixel(0, 0, [20, 220, 100]);
        assert_eq!(
            &gpu.offscreen(&marker).unwrap().rgba[..4],
            &[20, 220, 100, 255]
        );
    }
    #[test]
    #[ignore = "requires a Vulkan fallback adapter; run explicitly with --ignored"]
    fn a_molded_mark_wets_the_crate_and_several_mouths_are_drawn_at_once() {
        use portal_core::player::ViewPose;
        let _guard = GPU_TEST_LOCK.lock().unwrap();
        let mut c = Config::from_toml(include_str!("../../../config/handheld/co2.toml")).unwrap();
        c.handheld.enabled = false;
        c.player.enabled = false;
        c.render.width = 320;
        c.render.height = 240;
        // Toward the top front edge of the test crate.
        c.world.aim = Vec3::new(-0.6097, -0.2395, 0.7556).normalized().unwrap();
        let mut sim = Simulation::new(c.clone()).unwrap();
        sim.step(&[portal_core::Command::Fire]);
        for _ in 0..6000 {
            let s = sim.snapshot();
            if s.state == State::Stable && s.aperture >= 1.0 - 1e-6 {
                break;
            }
            sim.step(&[]);
        }
        let s = sim.snapshot();
        assert_eq!(s.state, State::Stable);
        assert_eq!(s.portals.len(), 1);
        let drape = s.portals[0].impact.drape.expect("co2 molds the mark");
        // The mark covers the top and the front face of the crate.
        let top = Vec3::new(-1.4, 0.8, 1.9);
        let front = Vec3::new(-1.4, 0.6, 1.7);
        assert!(drape.covers(&c, top, Vec3::Y, 1.0));
        assert!(drape.covers(&c, front, -Vec3::Z, 1.0));
        let mut gpu =
            pollster::block_on(Gpu::new(None, None, wgpu::Backends::VULKAN, true, 320, 240))
                .unwrap();
        gpu.enable_effects(&c, None).unwrap();
        let fluid = Fluid::new(c.render.liquid.clone(), 1e-6).unwrap();
        let overlay = Frame {
            width: 320,
            height: 240,
            rgba: vec![0; 320 * 240 * 4],
        };
        let eye = Vec3::new(0.9, 1.7, 0.1);
        gpu.set_camera(Some(ViewPose {
            position_m: eye,
            forward: (Vec3::new(-1.4, 0.5, 2.05) - eye).normalized().unwrap(),
            up: Vec3::Y,
        }));
        let mut render = |s: &portal_core::Snapshot| {
            gpu.update_effects(s, &fluid, LiquidView::Surface);
            gpu.offscreen(&overlay).unwrap()
        };
        let open = render(&s);
        let mut closed = s.clone();
        closed.aperture = 0.0;
        closed.portal_pair = None;
        closed.portals.clear();
        let dry = render(&closed);
        // The crate sits in the middle of the frame; its wet faces show the film.
        let mut crate_changes = 0;
        for y in 80..150 {
            for x in 125..195 {
                let i = (y * 320 + x) * 4;
                crate_changes += usize::from(
                    open.rgba[i..i + 3]
                        .iter()
                        .zip(&dry.rgba[i..i + 3])
                        .any(|(a, b)| a.abs_diff(*b) > 3),
                );
            }
        }
        assert!(crate_changes > 1500, "crate changed {crate_changes} pixels");
        // Two more marks on the floor, beside the first: every open mouth is drawn.
        let mut three = s.clone();
        for shift in [Vec3::new(1.6, 0.0, 0.6), Vec3::new(2.2, 0.0, 2.4)] {
            let mut view = s.portals[0];
            view.id += 100;
            view.pair = None;
            let mut d = drape;
            d.center_m += shift;
            view.impact.drape = Some(d);
            three.portals.insert(0, view);
        }
        let many = render(&three);
        let changed = changed_pixels(&open, &many);
        assert!(changed > 400, "two extra mouths changed {changed} pixels");
    }
    /// Development diagnostic, not appliance homologation: wall time of `offscreen` (render
    /// plus readback) with 0, 1 and 8 open mouths on the first physical adapter. Frames per
    /// case from `PORTAL_PERF_FRAMES` (default 3, so software Vulkan in CI stays quick).
    #[test]
    #[ignore = "requires a Vulkan adapter; run explicitly with --ignored --nocapture"]
    fn frame_time_with_eight_mouths() {
        use portal_core::player::ViewPose;
        use std::time::Instant;
        let _guard = GPU_TEST_LOCK.lock().unwrap();
        let frames: usize = std::env::var("PORTAL_PERF_FRAMES")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(3);
        let mut c = Config::from_toml(include_str!("../../../config/handheld/co2.toml")).unwrap();
        c.handheld.enabled = false;
        c.player.enabled = false;
        c.world.aim = Vec3::new(-0.6097, -0.2395, 0.7556).normalized().unwrap();
        let (w, h) = (c.render.width, c.render.height);
        let mut sim = Simulation::new(c.clone()).unwrap();
        sim.step(&[portal_core::Command::Fire]);
        for _ in 0..6000 {
            let s = sim.snapshot();
            if s.state == State::Stable && s.aperture >= 1.0 - 1e-6 {
                break;
            }
            sim.step(&[]);
        }
        let one = sim.snapshot();
        let mut eight = one.clone();
        let drape = one.portals[0].impact.drape.unwrap();
        for k in 1..8 {
            let mut view = one.portals[0];
            view.id += 100 + k;
            view.pair = None;
            let mut d = drape;
            let angle = k as f64 * std::f64::consts::TAU / 7.0;
            d.center_m += Vec3::new(2.5 * angle.cos(), 0.0, 2.5 * angle.sin() + 1.0);
            view.impact.drape = Some(d);
            eight.portals.insert(0, view);
        }
        let mut none = one.clone();
        none.aperture = 0.0;
        none.portal_pair = None;
        none.portals.clear();
        // A physical adapter when there is one; software Vulkan otherwise (CI).
        let mut gpu = pollster::block_on(Gpu::new(None, None, wgpu::Backends::VULKAN, false, w, h))
            .or_else(|_| {
                pollster::block_on(Gpu::new(None, None, wgpu::Backends::VULKAN, true, w, h))
            })
            .unwrap();
        gpu.enable_effects(&c, None).unwrap();
        let fluid = Fluid::new(c.render.liquid.clone(), 1e-6).unwrap();
        let overlay = Frame {
            width: w,
            height: h,
            rgba: vec![0; (w * h * 4) as usize],
        };
        let eye = Vec3::new(0.9, 1.7, 0.1);
        gpu.set_camera(Some(ViewPose {
            position_m: eye,
            forward: (Vec3::new(-1.4, 0.5, 2.05) - eye).normalized().unwrap(),
            up: Vec3::Y,
        }));
        println!(
            "adapter: {} ({})",
            gpu.report["name"], gpu.report["driver_info"]
        );
        for (name, s) in [("0 bocas", &none), ("1 boca", &one), ("8 bocas", &eight)] {
            gpu.update_effects(s, &fluid, LiquidView::Surface);
            gpu.offscreen(&overlay).unwrap(); // warm-up
            let mut times = Vec::new();
            for _ in 0..frames {
                let t = Instant::now();
                gpu.update_effects(s, &fluid, LiquidView::Surface);
                gpu.offscreen(&overlay).unwrap();
                times.push(t.elapsed().as_secs_f64() * 1e3);
            }
            let mean = times.iter().sum::<f64>() / times.len() as f64;
            let worst = times.iter().cloned().fold(0.0, f64::max);
            println!("{name}: {w}x{h}, quadros={frames} medio={mean:.2} ms pior={worst:.2} ms");
        }
    }
}
