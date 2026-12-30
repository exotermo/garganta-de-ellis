//! Raster GPU fluid surface and procedural portal. The PBF solver stays in portal-render.
use portal_core::{Config, Snapshot, State, liquid_settings::LiquidView, math::Vec3};
use portal_render::{liquid::Fluid, optics::OpticalMap};

const HDR: wgpu::TextureFormat = wgpu::TextureFormat::Rgba16Float;
const DEPTH: wgpu::TextureFormat = wgpu::TextureFormat::Rgba32Float;
/// Open mouths drawn at once (`portal.max_open` is at most 8), 9 vectors each.
const MOUTHS: usize = 8;
const MOUTH_VECTORS: usize = 9;
const UNIFORM_VECTORS: usize = 29 + 64 + 2 + MOUTHS * MOUTH_VECTORS;

pub struct Effects {
    pub touch_controls: bool,
    pub camera: Option<portal_core::player::ViewPose>,
    uniform: wgpu::Buffer,
    particles: wgpu::Buffer,
    particle_group: wgpu::BindGroup,
    thickness_group: wgpu::BindGroup,
    depth_pipeline: wgpu::RenderPipeline,
    thickness_pipeline: wgpu::RenderPipeline,
    smooth_pipeline: wgpu::RenderPipeline,
    composite_pipeline: wgpu::RenderPipeline,
    bloom_pipeline: wgpu::RenderPipeline,
    post_pipeline: wgpu::RenderPipeline,
    depth: wgpu::TextureView,
    hardware_depth: wgpu::TextureView,
    thickness: wgpu::TextureView,
    smooth: [wgpu::TextureView; 2],
    smooth_groups: [wgpu::BindGroup; 3],
    composite_groups: [wgpu::BindGroup; 3],
    hdr: wgpu::TextureView,
    bloom: [wgpu::TextureView; 2],
    bloom_groups: [wgpu::BindGroup; 2],
    post_group: wgpu::BindGroup,
    device_screen: wgpu::Texture,
    device_screen_rgba: Vec<u8>,
    config: Config,
    count: u32,
    passes: usize,
    pub uploaded_particle_bytes: usize,
    /// Shots seen and the simulation time of the last one, for the CO2 discharge cloud.
    shots_seen: u64,
    last_shot_s: f64,
}

fn target(
    device: &wgpu::Device,
    width: u32,
    height: u32,
    format: wgpu::TextureFormat,
    label: &str,
) -> wgpu::TextureView {
    device
        .create_texture(&wgpu::TextureDescriptor {
            label: Some(label),
            size: wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::RENDER_ATTACHMENT,
            view_formats: &[],
        })
        .create_view(&Default::default())
}
fn shader(device: &wgpu::Device, source: String, label: &str) -> wgpu::ShaderModule {
    device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some(label),
        source: wgpu::ShaderSource::Wgsl(source.into()),
    })
}
#[allow(clippy::too_many_arguments)] // Mirrors a render pipeline's vertex/fragment/target/depth state.
fn pipeline(
    device: &wgpu::Device,
    shader: &wgpu::ShaderModule,
    vertex: &str,
    fragment: &str,
    format: wgpu::TextureFormat,
    blend: Option<wgpu::BlendState>,
    particles: bool,
    depth: bool,
    layout: Option<&wgpu::PipelineLayout>,
) -> wgpu::RenderPipeline {
    let attributes = wgpu::vertex_attr_array![0 => Float32x4, 1 => Float32x4];
    let buffers = [Some(wgpu::VertexBufferLayout {
        array_stride: 32,
        step_mode: wgpu::VertexStepMode::Instance,
        attributes: &attributes,
    })];
    device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some(fragment),
        layout,
        vertex: wgpu::VertexState {
            module: shader,
            entry_point: Some(vertex),
            compilation_options: Default::default(),
            buffers: if particles { &buffers } else { &[] },
        },
        fragment: Some(wgpu::FragmentState {
            module: shader,
            entry_point: Some(fragment),
            compilation_options: Default::default(),
            targets: &[Some(wgpu::ColorTargetState {
                format,
                blend,
                write_mask: wgpu::ColorWrites::ALL,
            })],
        }),
        primitive: Default::default(),
        depth_stencil: depth.then_some(wgpu::DepthStencilState {
            format: wgpu::TextureFormat::Depth32Float,
            depth_write_enabled: Some(true),
            depth_compare: Some(wgpu::CompareFunction::Less),
            stencil: Default::default(),
            bias: Default::default(),
        }),
        multisample: Default::default(),
        multiview_mask: None,
        cache: None,
    })
}
fn depth_layout(device: &wgpu::Device, composite: bool) -> wgpu::PipelineLayout {
    let mut entries = vec![wgpu::BindGroupLayoutEntry {
        binding: 0,
        visibility: wgpu::ShaderStages::FRAGMENT,
        ty: wgpu::BindingType::Buffer {
            ty: wgpu::BufferBindingType::Uniform,
            has_dynamic_offset: false,
            min_binding_size: None,
        },
        count: None,
    }];
    // Composite: depth, thickness, sky atlas and device screen; then the sampler.
    for i in 1..=if composite { 4 } else { 1 } {
        entries.push(wgpu::BindGroupLayoutEntry {
            binding: i,
            visibility: wgpu::ShaderStages::FRAGMENT,
            ty: wgpu::BindingType::Texture {
                sample_type: wgpu::TextureSampleType::Float { filterable: i != 1 },
                view_dimension: wgpu::TextureViewDimension::D2,
                multisampled: false,
            },
            count: None,
        });
    }
    if composite {
        entries.push(wgpu::BindGroupLayoutEntry {
            binding: 5,
            visibility: wgpu::ShaderStages::FRAGMENT,
            ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
            count: None,
        });
    }
    let bind = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("unfiltered f32 depth layout"),
        entries: &entries,
    });
    device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some("f32 depth pipeline layout"),
        bind_group_layouts: &[Some(&bind)],
        immediate_size: 0,
    })
}
fn group(
    device: &wgpu::Device,
    pipeline: &wgpu::RenderPipeline,
    uniform: &wgpu::Buffer,
    textures: &[&wgpu::TextureView],
    sampler: Option<&wgpu::Sampler>,
) -> wgpu::BindGroup {
    let mut entries = vec![wgpu::BindGroupEntry {
        binding: 0,
        resource: uniform.as_entire_binding(),
    }];
    for (i, view) in textures.iter().enumerate() {
        entries.push(wgpu::BindGroupEntry {
            binding: i as u32 + 1,
            resource: wgpu::BindingResource::TextureView(view),
        });
    }
    if let Some(s) = sampler {
        entries.push(wgpu::BindGroupEntry {
            binding: textures.len() as u32 + 1,
            resource: wgpu::BindingResource::Sampler(s),
        });
    }
    device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("effects resources"),
        layout: &pipeline.get_bind_group_layout(0),
        entries: &entries,
    })
}
/// Three-quarter view from behind the device's left and above, that frames the
/// whole model (top screen, grip, charge cell and barrel). Visual only.
pub fn inspection_camera(s: &Snapshot) -> portal_core::player::ViewPose {
    let forward = s.launch_direction.normalized().unwrap_or(Vec3::Z);
    let right = Vec3::Y
        .cross(forward)
        .normalized()
        .unwrap_or(Vec3::new(1.0, 0.0, 0.0));
    let center = s.device.emitter_m - forward * 0.2 - Vec3::Y * 0.03;
    let position = center - right * 0.42 + Vec3::Y * 0.2 - forward * 0.3;
    portal_core::player::ViewPose {
        position_m: position,
        forward: (center - position).normalized().unwrap(),
        up: Vec3::Y,
    }
}
fn bytes(values: impl IntoIterator<Item = f32>) -> Vec<u8> {
    values.into_iter().flat_map(f32::to_le_bytes).collect()
}
/// CO2 discharge cloud: age since the dose left the nozzle (s) and initial radius (m).
/// The gas of one shot, expanded to ambient, occupies `V = m R T / p` (R = 188.9 J/(kg K)
/// for CO2); the cloud starts as a sphere of that volume. A radius of 0 disables it.
fn co2_cloud(c: &Config, s: &portal_core::Snapshot, last_shot_s: f64) -> (f64, f64) {
    let Some(plan) = &s.shot_plan else {
        return (1000.0, 0.0);
    };
    if plan.kind != portal_core::propulsion::PropulsionKind::Co2 || !last_shot_s.is_finite() {
        return (1000.0, 0.0);
    }
    let e = &s.environment;
    let volume = plan.gas_used_kg * 188.9 * (e.temperature_c + 273.15) / e.pressure_pa;
    let radius = (3.0 * volume / (4.0 * std::f64::consts::PI)).cbrt();
    (s.time_s - last_shot_s - c.render.liquid.discharge_s, radius)
}
fn v(p: Vec3, w: f64) -> [f32; 4] {
    [p.x as f32, p.y as f32, p.z as f32, w as f32]
}

impl Effects {
    pub fn new(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        format: wgpu::TextureFormat,
        config: &Config,
        overlay: &wgpu::TextureView,
        optics: Option<&OpticalMap>,
    ) -> Self {
        let (w, h) = (config.render.width, config.render.height);
        let uniform = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("visual state (f32, 16 byte alignment)"),
            size: (UNIFORM_VECTORS * 16) as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let particles = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("particle instances"),
            size: config.render.liquid.max_particles as u64 * 32,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let common = include_str!("scene.wgsl");
        let fluid_shader = shader(
            device,
            format!("{common}\n{}", include_str!("fluid.wgsl")),
            "GPU sphere splats",
        );
        let smooth_shader = shader(
            device,
            format!("{common}\n{}", include_str!("smooth.wgsl")),
            "bilateral depth",
        );
        let composite_shader = shader(
            device,
            format!(
                "{common}\n{}\n{}\n{}",
                include_str!("rift.wgsl"),
                include_str!("mouth.wgsl"),
                include_str!("composite.wgsl")
            ),
            "liquid and portal HDR",
        );
        let bloom_shader = shader(
            device,
            format!("{common}\n{}", include_str!("bloom.wgsl")),
            "bloom",
        );
        let post_shader = shader(
            device,
            format!("{common}\n{}", include_str!("post.wgsl")),
            "tone map and overlay",
        );
        let depth_pipeline = pipeline(
            device,
            &fluid_shader,
            "particle_vertex",
            "particle_depth",
            DEPTH,
            None,
            true,
            true,
            None,
        );
        let add = wgpu::BlendComponent {
            src_factor: wgpu::BlendFactor::One,
            dst_factor: wgpu::BlendFactor::One,
            operation: wgpu::BlendOperation::Add,
        };
        let thickness_pipeline = pipeline(
            device,
            &fluid_shader,
            "particle_vertex",
            "particle_thickness",
            HDR,
            Some(wgpu::BlendState {
                color: add,
                alpha: add,
            }),
            true,
            false,
            None,
        );
        let smooth_layout = depth_layout(device, false);
        let composite_layout = depth_layout(device, true);
        let smooth_pipeline = pipeline(
            device,
            &smooth_shader,
            "fullscreen",
            "smooth_depth",
            DEPTH,
            None,
            false,
            false,
            Some(&smooth_layout),
        );
        let composite_pipeline = pipeline(
            device,
            &composite_shader,
            "fullscreen",
            "composite",
            HDR,
            None,
            false,
            false,
            Some(&composite_layout),
        );
        let bloom_pipeline = pipeline(
            device,
            &bloom_shader,
            "fullscreen",
            "bloom",
            HDR,
            None,
            false,
            false,
            None,
        );
        let post_pipeline = pipeline(
            device,
            &post_shader,
            "fullscreen",
            "post",
            format,
            None,
            false,
            false,
            None,
        );
        let depth = target(device, w, h, DEPTH, "front depth");
        let hardware_depth = target(
            device,
            w,
            h,
            wgpu::TextureFormat::Depth32Float,
            "sphere depth test",
        );
        let thickness = target(device, w, h, HDR, "additive optical thickness");
        let smooth = [
            target(device, w, h, DEPTH, "depth ping"),
            target(device, w, h, DEPTH, "depth pong"),
        ];
        let hdr = target(device, w, h, HDR, "linear HDR scene");
        let bloom = [
            target(device, w.div_ceil(2), h.div_ceil(2), HDR, "bloom seed"),
            target(device, w.div_ceil(2), h.div_ceil(2), HDR, "bloom spread"),
        ];
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("linear effects sampler"),
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });
        let (ow, oh) = optics.map_or((1, 1), |o| (o.width, o.height));
        let atlas = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("cached Ellis sky atlas"),
            size: wgpu::Extent3d {
                width: ow * 3,
                height: oh,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8UnormSrgb,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        let mut atlas_bytes = Vec::with_capacity((ow * oh * 12) as usize);
        for y in 0..oh {
            for x in 0..ow * 3 {
                let color = optics.map_or([12, 75, 95], |o| o.color(x % ow, y, (x / ow) as usize));
                atlas_bytes.extend_from_slice(&[color[0], color[1], color[2], 255]);
            }
        }
        queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture: &atlas,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            &atlas_bytes,
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(ow * 12),
                rows_per_image: Some(oh),
            },
            wgpu::Extent3d {
                width: ow * 3,
                height: oh,
                depth_or_array_layers: 1,
            },
        );
        let atlas_view = atlas.create_view(&Default::default());
        let screen_px = config.handheld.display_px.max(1);
        let device_screen = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("handheld top screen"),
            size: wgpu::Extent3d {
                width: screen_px,
                height: screen_px,
                depth_or_array_layers: 1,
            },
            mip_level_count: screen_px.ilog2() + 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8UnormSrgb,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        let screen_view = device_screen.create_view(&Default::default());
        let particle_group = group(device, &depth_pipeline, &uniform, &[], None);
        let thickness_group = group(device, &thickness_pipeline, &uniform, &[], None);
        let smooth_groups = [&depth, &smooth[0], &smooth[1]]
            .map(|d| group(device, &smooth_pipeline, &uniform, &[d], None));
        let composite_groups = [&depth, &smooth[0], &smooth[1]].map(|d| {
            group(
                device,
                &composite_pipeline,
                &uniform,
                &[d, &thickness, &atlas_view, &screen_view],
                Some(&sampler),
            )
        });
        let bloom_groups = [&hdr, &bloom[0]]
            .map(|t| group(device, &bloom_pipeline, &uniform, &[t], Some(&sampler)));
        let post_group = group(
            device,
            &post_pipeline,
            &uniform,
            &[&hdr, &bloom[1], overlay],
            Some(&sampler),
        );
        Self {
            camera: None,
            touch_controls: false,
            uniform,
            particles,
            particle_group,
            thickness_group,
            depth_pipeline,
            thickness_pipeline,
            smooth_pipeline,
            composite_pipeline,
            bloom_pipeline,
            post_pipeline,
            depth,
            hardware_depth,
            thickness,
            smooth,
            smooth_groups,
            composite_groups,
            hdr,
            bloom,
            bloom_groups,
            post_group,
            device_screen,
            device_screen_rgba: Vec::new(),
            config: config.clone(),
            count: 0,
            passes: 0,
            uploaded_particle_bytes: 0,
            shots_seen: 0,
            last_shot_s: f64::NEG_INFINITY,
        }
    }
    pub fn update(&mut self, queue: &wgpu::Queue, s: &Snapshot, fluid: &Fluid, view: LiquidView) {
        let c = &self.config;
        let l = &c.render.liquid;
        let scene_fraction = if self.touch_controls {
            portal_render::touch::SCENE_FRACTION
        } else {
            1.0
        };
        let camera = self.camera.unwrap_or(portal_core::player::ViewPose {
            position_m: l.camera_position_m,
            forward: (l.camera_target_m - l.camera_position_m)
                .normalized()
                .unwrap(),
            up: Vec3::Y,
        });
        let forward = camera.forward;
        let right = camera.up.cross(forward).normalized().unwrap();
        let up = forward.cross(right);
        let wall = portal_core::physics::ballistics::Wall::from_config(c);
        let (normal, wr, wu) = (wall.normal, wall.right, wall.up);
        let field_gain = if c.network.enabled {
            (s.field_ledger.stored_j
                / (c.fluid.shot_ml
                    * 1e-6
                    * c.fluid.density_kg_m3
                    * c.network.energy.reference_specific_field_j_per_kg))
                .clamp(0.0, 1.0)
        } else {
            1.0
        };
        let center = s
            .last_impact
            .map_or(c.world.wall_center_m, |i| i.opening_center_m);
        // Impact timestamp is not in Snapshot; entering Opening is its exact timestamp.
        // Stable entered after opening_s, Collapsing may start early. Effects use aperture;
        // the short impact pulse is restricted to Opening and measured from its entry.
        let impact_age = if s.state == State::Opening {
            s.time_s - s.state_entered_s
        } else {
            1000.0
        };
        if s.shots_fired < self.shots_seen {
            self.last_shot_s = f64::NEG_INFINITY;
        } else if s.shots_fired > self.shots_seen {
            self.last_shot_s = s.time_s;
        }
        self.shots_seen = s.shots_fired;
        let (cloud_age, cloud_radius) = co2_cloud(c, s, self.last_shot_s);
        let state = match s.state {
            State::Idle => 0.,
            State::Charging => 1.,
            State::Firing => 2.,
            State::InFlight => 3.,
            State::Opening => 4.,
            State::Stable => 5.,
            State::Collapsing => 6.,
        };
        let mut uniforms = vec![
            v(camera.position_m, s.time_s.rem_euclid(4096.0)),
            v(right, 1.0 / (l.fov_y_degrees.to_radians() * 0.5).tan()),
            v(
                up,
                c.render.width as f64 / (c.render.height as f64 * scene_fraction),
            ),
            v(forward, s.charge_fraction),
            [
                c.render.width as f32,
                c.render.height as f32,
                1. / c.render.width as f32,
                1. / c.render.height as f32,
            ],
            v(c.world.wall_center_m, c.world.wall_width_m * 0.5),
            v(normal, c.world.wall_height_m * 0.5),
            v(wr, f64::from(c.world.wall_solid)),
            v(wu, c.world.ground_y_m),
            v(center, impact_age),
            [
                c.portal.width_m as f32 * 0.5,
                c.portal.height_m as f32 * 0.5,
                s.aperture as f32,
                state,
            ],
            // The device follows the snapshot pose (handheld) or the configured emitter.
            v(s.device.emitter_m, f64::from(s.state == State::Charging)),
            v(
                s.launch_direction.normalized().unwrap(),
                (s.fluid_ml / c.fluid.capsule_ml).clamp(0., 1.),
            ),
            [
                l.index_of_refraction as f32,
                l.roughness as f32,
                fluid.spacing_m as f32,
                f32::from(view == LiquidView::Particles),
            ],
            v(l.absorption_m_inv, f64::from(l.enabled)),
            [
                s.environment.visibility_m as f32,
                (s.destination % 3) as f32,
                c.world.obstacles.len() as f32,
                cloud_age as f32,
            ],
            [
                s.energy_j as f32,
                s.remaining_s as f32,
                scene_fraction as f32,
                cloud_radius as f32,
            ],
            [
                f32::from(c.render.rift.enabled),
                (c.render.rift.strength * field_gain) as f32,
                c.render.rift.core_radius as f32,
                c.render.rift.falloff_radius as f32,
            ],
            [
                c.render.rift.twist as f32,
                c.render.rift.ripple as f32,
                c.render.rift.slit_width_ratio as f32,
                c.render.rift.depth as f32,
            ],
        ];
        let policy = &c.network.energy;
        uniforms.push([
            f32::from(s.portal_pair.is_some()),
            if c.network.enabled {
                policy.positive_phase_fraction as f32
            } else {
                0.5
            },
            if c.network.enabled {
                policy.phase_error_rad as f32
            } else {
                0.0
            },
            field_gain as f32,
        ]);
        if let Some(exit) = s
            .portal_pair
            .as_ref()
            .map(|p| p.exit)
            .or_else(|| s.energy_plan.as_ref().map(|p| p.exit))
        {
            uniforms.push(v(exit.right, 0.0));
            uniforms.push(v(exit.up, 0.0));
            uniforms.push(v(exit.normal, 0.0));
            uniforms.push(v(exit.center_m, 1.0));
            let d = &c.network.destinations[s.destination];
            uniforms.push([
                d.clearance_width_m as f32 * 0.5,
                d.clearance_height_m as f32 * 0.5,
                0.0,
                0.0,
            ]);
        } else {
            uniforms.extend([[0.0; 4]; 5]);
        }
        let screen = self.device_screen.size().width;
        uniforms.push([
            f32::from(!self.device_screen_rgba.is_empty()),
            screen as f32,
            (self.device_screen.mip_level_count() - 1) as f32,
            0.0,
        ]);
        // Entry mouth basis: the wall, the ground or a box face. `right` keeps the wall
        // convention (normal × vertical), opposite to `Mouth::right`.
        let entry = s
            .portal_pair
            .as_ref()
            .map(|p| p.entry)
            .or(s.last_impact.map(|i| i.mouth()));
        let (en, eu, er) = entry.map_or((normal, wu, wr), |m| (m.normal, m.up, -m.right));
        uniforms.push(v(er, 0.0));
        uniforms.push(v(eu, 0.0));
        uniforms.push(v(en, f64::from(entry.is_some() || c.world.wall_solid)));
        for i in 0..32 {
            if let Some(b) = c.world.obstacles.get(i) {
                uniforms.push(v(b.min_m, 0.));
                uniforms.push(v(b.max_m, 0.));
            } else {
                uniforms.push([0.; 4]);
                uniforms.push([0.; 4]);
            }
        }
        uniforms.extend(mouth_uniforms(c, s));
        debug_assert_eq!(uniforms.len(), UNIFORM_VECTORS);
        queue.write_buffer(&self.uniform, 0, &bytes(uniforms.into_iter().flatten()));
        self.count = if l.enabled {
            fluid.particles.len().min(l.max_particles) as u32
        } else {
            0
        };
        // A wetting parcel is drawn as a sessile cap; a negative age marks it for the shader.
        let data = bytes(
            fluid
                .particles
                .iter()
                .take(self.count as usize)
                .flat_map(|p| {
                    let (center, radius, cap) = fluid.splat(p);
                    let age = if cap { -1.0 - p.age_s } else { p.age_s };
                    [v(center, radius), v(p.velocity, age)]
                        .into_iter()
                        .flatten()
                }),
        );
        self.uploaded_particle_bytes = data.len();
        if !data.is_empty() {
            queue.write_buffer(&self.particles, 0, &data);
        }
        self.passes = if view == LiquidView::Particles {
            0
        } else {
            l.smoothing_passes as usize
        };
    }
    /// Upload the handheld display shown on the top screen, with a box-filtered mip chain.
    /// Frames of another size are ignored; unchanged frames are not uploaded again.
    pub fn set_device_screen(&mut self, queue: &wgpu::Queue, frame: &portal_render::Frame) {
        let size = self.device_screen.size().width;
        if frame.width != size || frame.height != size || frame.rgba == self.device_screen_rgba {
            return;
        }
        self.device_screen_rgba.clone_from(&frame.rgba);
        let (mut level, mut edge) = (frame.rgba.clone(), size);
        for mip in 0..self.device_screen.mip_level_count() {
            queue.write_texture(
                wgpu::TexelCopyTextureInfo {
                    texture: &self.device_screen,
                    mip_level: mip,
                    origin: wgpu::Origin3d::ZERO,
                    aspect: wgpu::TextureAspect::All,
                },
                &level,
                wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(edge * 4),
                    rows_per_image: Some(edge),
                },
                wgpu::Extent3d {
                    width: edge,
                    height: edge,
                    depth_or_array_layers: 1,
                },
            );
            let next = (edge / 2).max(1);
            let mut half = vec![0; (next * next * 4) as usize];
            for y in 0..next {
                for x in 0..next {
                    for channel in 0..4 {
                        let mut sum = 0u32;
                        for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                            let sx = (2 * x + dx).min(edge - 1);
                            let sy = (2 * y + dy).min(edge - 1);
                            sum += u32::from(level[((sy * edge + sx) * 4 + channel) as usize]);
                        }
                        half[((y * next + x) * 4 + channel) as usize] = (sum / 4) as u8;
                    }
                }
            }
            (level, edge) = (half, next);
        }
    }
    pub fn encode(
        &self,
        encoder: &mut wgpu::CommandEncoder,
        output: &wgpu::TextureView,
        viewport: (f32, f32, f32, f32),
    ) {
        for thickness in [false, true] {
            let attachments = [Some(wgpu::RenderPassColorAttachment {
                view: if thickness {
                    &self.thickness
                } else {
                    &self.depth
                },
                resolve_target: None,
                depth_slice: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(if thickness {
                        wgpu::Color::TRANSPARENT
                    } else {
                        wgpu::Color {
                            r: 1000.,
                            g: 0.,
                            b: 0.,
                            a: 0.,
                        }
                    }),
                    store: wgpu::StoreOp::Store,
                },
            })];
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some(if thickness {
                    "fluid thickness"
                } else {
                    "fluid front depth"
                }),
                color_attachments: &attachments,
                depth_stencil_attachment: (!thickness).then_some(
                    wgpu::RenderPassDepthStencilAttachment {
                        view: &self.hardware_depth,
                        depth_ops: Some(wgpu::Operations {
                            load: wgpu::LoadOp::Clear(1.),
                            store: wgpu::StoreOp::Discard,
                        }),
                        stencil_ops: None,
                    },
                ),
                ..Default::default()
            });
            pass.set_pipeline(if thickness {
                &self.thickness_pipeline
            } else {
                &self.depth_pipeline
            });
            pass.set_bind_group(
                0,
                if thickness {
                    &self.thickness_group
                } else {
                    &self.particle_group
                },
                &[],
            );
            pass.set_vertex_buffer(0, self.particles.slice(..));
            pass.draw(0..6, 0..self.count);
        }
        let mut source = 0;
        for i in 0..self.passes {
            let dest = i % 2;
            fullpass(
                encoder,
                &self.smooth[dest],
                &self.smooth_pipeline,
                &self.smooth_groups[source],
                None,
            );
            source = dest + 1;
        }
        fullpass(
            encoder,
            &self.hdr,
            &self.composite_pipeline,
            &self.composite_groups[source],
            None,
        );
        fullpass(
            encoder,
            &self.bloom[0],
            &self.bloom_pipeline,
            &self.bloom_groups[0],
            None,
        );
        fullpass(
            encoder,
            &self.bloom[1],
            &self.bloom_pipeline,
            &self.bloom_groups[1],
            None,
        );
        fullpass(
            encoder,
            output,
            &self.post_pipeline,
            &self.post_group,
            Some(viewport),
        );
    }
}
fn fullpass(
    encoder: &mut wgpu::CommandEncoder,
    view: &wgpu::TextureView,
    pipeline: &wgpu::RenderPipeline,
    group: &wgpu::BindGroup,
    viewport: Option<(f32, f32, f32, f32)>,
) {
    let attachments = [Some(wgpu::RenderPassColorAttachment {
        view,
        resolve_target: None,
        depth_slice: None,
        ops: wgpu::Operations {
            load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
            store: wgpu::StoreOp::Store,
        },
    })];
    let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
        label: Some("GPU fullscreen effect"),
        color_attachments: &attachments,
        ..Default::default()
    });
    if let Some((x, y, w, h)) = viewport {
        pass.set_viewport(x, y, w, h, 0., 1.);
    }
    pass.set_pipeline(pipeline);
    pass.set_bind_group(0, group, &[]);
    pass.draw(0..3, 0..1);
}

/// Open mouths for `mouth.wgsl`: a header pair and `MOUTH_VECTORS` vectors per mouth,
/// the newest last. A flat opening is a mark whose cross-section is its own face.
fn mouth_uniforms(c: &portal_core::Config, s: &Snapshot) -> Vec<[f32; 4]> {
    use portal_render::mouth_optics as optics;
    let views: Vec<_> = s
        .portals
        .iter()
        .skip(s.portals.len().saturating_sub(MOUTHS))
        .collect();
    let film = optics::mouth_film_thickness(c);
    let speed = optics::film_wave_speed(c.fluid.surface_tension_n_m, c.fluid.density_kg_m3, film);
    let damp = |l: f64| optics::film_wave_damping(c, speed, std::f64::consts::TAU / l) as f32;
    // Capillary length: how far the meniscus climbs the face.
    let capillary =
        (c.fluid.surface_tension_n_m / (c.fluid.density_kg_m3 * c.earth.gravity_m_s2)).sqrt();
    let mut out = vec![
        [
            views.len() as f32,
            film as f32,
            speed as f32,
            // 0 selects the artistic phase screen; otherwise the Ellis throat ratio.
            if c.render.rift.lens == portal_core::rift_settings::RiftLens::Ellis {
                c.render.rift.throat_ratio as f32
            } else {
                0.0
            },
        ],
        [damp(0.30), damp(0.17), damp(0.11), capillary as f32],
    ];
    for view in &views {
        let impact = view.impact;
        let (center, dir, right, up, a, b, depth) = match impact.drape {
            Some(d) => (
                d.center_m,
                d.direction,
                d.right,
                d.up,
                d.semi_axes_m[0],
                d.semi_axes_m[1],
                d.depth_m,
            ),
            None => {
                let m = impact.mouth();
                (
                    m.center_m,
                    -m.normal,
                    m.right,
                    m.up,
                    c.portal.width_m * 0.5,
                    c.portal.height_m * 0.5,
                    0.003,
                )
            }
        };
        let stage = match view.stage {
            State::Opening => 4.0,
            State::Stable => 5.0,
            State::Collapsing => 6.0,
            _ => 0.0,
        };
        out.push(v(center, view.aperture));
        out.push(v(dir, depth));
        out.push(v(right, a));
        out.push(v(up, b));
        out.push([
            (s.time_s - view.opened_s) as f32,
            f32::from(impact.drape.is_some()),
            f32::from(view.pair.is_some()),
            stage,
        ]);
        match view.pair {
            Some(p) => {
                out.push(v(p.exit.center_m, 0.0));
                out.push(v(p.exit.right, 0.0));
                out.push(v(p.exit.up, 0.0));
                out.push(v(p.exit.normal, 0.0));
            }
            None => out.extend([[0.0; 4]; 4]),
        }
    }
    out.resize(2 + MOUTHS * MOUTH_VECTORS, [0.0; 4]);
    out
}
