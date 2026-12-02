use crate::breche::{self, Forme};
use glam::{DVec3, Mat4};
use mod_render::render::{
    self as rendu, RenderNeeds, WorldDrawn, WorldView, WorldViewDrawn, WorldViews, wgpu,
};
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};

const ID: u64 = 0x4859_5354_4252_4543;
const SEGMENTS: usize = 64;
const BORD: f64 = 0.965;
const HALO: f64 = 1.5;
const SOMMETS_MAX: usize = 24_000;

struct Porte {
    ici: [f64; 3],
    force: f32,
    largeur: f64,
}

struct Image {
    vue: wgpu::TextureView,
    projection: Mat4,
}

struct Zone {
    base: [f64; 3],
    largeur: f64,
    hauteur: f64,
    force: f64,
}

struct Gpu {
    format: wgpu::TextureFormat,
    fenetre: wgpu::RenderPipeline,
    halo: wgpu::RenderPipeline,
    copie: Option<(wgpu::Texture, wgpu::TextureView, [u32; 2])>,
    disposition: wgpu::BindGroupLayout,
    echantillon: wgpu::Sampler,
    uniformes: wgpu::Buffer,
    sommets: wgpu::Buffer,
}

static TAILLE: Mutex<[u32; 2]> = Mutex::new([1280, 720]);
static PORTE: Mutex<Option<Porte>> = Mutex::new(None);
static IMAGE: Mutex<Option<Image>> = Mutex::new(None);
static GPU: Mutex<Option<Gpu>> = Mutex::new(None);
static ZONES: Mutex<Vec<Zone>> = Mutex::new(Vec::new());
static OUVERTE: Mutex<Option<[f64; 3]>> = Mutex::new(None);
static CHAUD: AtomicBool = AtomicBool::new(false);

pub fn installer() {
    rendu::listen(rendu::Listeners {
        render_needs: besoins,
        world_views: vues,
        world_view_drawn: vue_dessinee,
        world_drawn: monde_dessine,
    });
}

pub fn chaleur(base: [f64; 3], largeur: f64, hauteur: f64, force: f64) {
    let mut zones = ZONES.lock().unwrap();
    if zones.len() < 64 {
        zones.push(Zone {
            base,
            largeur,
            hauteur,
            force,
        });
    }
}

pub fn fenetre_sur(centre: [f64; 3]) -> bool {
    OUVERTE.lock().unwrap().is_some_and(|c| {
        (c[0] - centre[0]).abs() < 0.01
            && (c[1] - centre[1]).abs() < 0.01
            && (c[2] - centre[2]).abs() < 0.01
    })
}

fn besoins(besoins: &mut RenderNeeds) {
    if breche::faille().is_some() || CHAUD.load(Ordering::Relaxed) {
        besoins.world_depth = true;
    }
}

fn vues(vues: &mut WorldViews<'_>) {
    *PORTE.lock().unwrap() = None;
    let (Some(f), Some((camera, yaw, pitch, fov))) = (breche::faille(), vues.player_camera())
    else {
        return;
    };
    let cam = [camera.x, camera.y, camera.z];
    let distance = |c: [f64; 3]| {
        ((cam[0] - c[0]).powi(2) + (cam[1] - c[1] - 1.5).powi(2) + (cam[2] - c[2]).powi(2)).sqrt()
    };
    let (ici, la) = if distance(f.ici) <= distance(f.la) {
        (f.ici, f.la)
    } else {
        (f.la, f.ici)
    };
    if distance(ici) > 64.0 {
        return;
    }
    let Some(forme) = Forme::new(ici, cam, breche::temps(), f.force, f.largeur) else {
        return;
    };
    let (sy, cy) = (yaw as f64).to_radians().sin_cos();
    let (sp, cp) = (pitch as f64).to_radians().sin_cos();
    let devant = [-sy * cp, -sp, cy * cp];
    let vers = [
        forme.centre[0] - cam[0],
        forme.centre[1] - cam[1],
        forme.centre[2] - cam[2],
    ];
    if devant[0] * vers[0] + devant[1] * vers[1] + devant[2] * vers[2] < -2.0 {
        return;
    }
    let decalage = [la[0] - ici[0], la[1] - ici[1], la[2] - ici[2]];
    let n = forme.normale();
    let destination = [forme.centre[0] + decalage[0], forme.centre[2] + decalage[2]];
    let plan = [
        -n[0],
        0.0,
        -n[1],
        n[0] * destination[0] + n[1] * destination[1],
    ];
    let taille = *TAILLE.lock().unwrap();
    let taille = [(taille[0] * 3 / 4).max(64), (taille[1] * 3 / 4).max(64)];
    let vue = WorldView::new(
        ID,
        DVec3::new(
            cam[0] + decalage[0],
            cam[1] + decalage[1],
            cam[2] + decalage[2],
        ),
        yaw,
        pitch,
        (fov + 15.0).min(160.0),
        taille,
    )
    .with_clip_plane(plan);
    if vues.push(vue).is_ok() {
        *PORTE.lock().unwrap() = Some(Porte {
            ici,
            force: f.force,
            largeur: f.largeur,
        });
    }
}

fn vue_dessinee(vue: &mut WorldViewDrawn<'_>) {
    if vue.id != ID {
        return;
    }
    *IMAGE.lock().unwrap() = Some(Image {
        vue: vue
            .color
            .create_view(&wgpu::TextureViewDescriptor::default()),
        projection: vue.view_proj,
    });
}

const SHADER: &str = r#"
struct U {
    monde: mat4x4<f32>,
    vue: mat4x4<f32>,
    taille: vec2<f32>,
    profondeur: vec2<f32>,
    reglages: vec4<f32>,
};
@group(0) @binding(0) var<uniform> u: U;
@group(0) @binding(1) var image: texture_2d<f32>;
@group(0) @binding(2) var echantillon: sampler;
@group(0) @binding(3) var fond: texture_depth_2d;
@group(0) @binding(4) var copie: texture_2d<f32>;

struct S {
    @builtin(position) position: vec4<f32>,
    @location(0) relatif: vec3<f32>,
    @location(1) k: f32,
};

@vertex
fn vs(@location(0) relatif: vec3<f32>, @location(1) k: f32) -> S {
    var s: S;
    s.position = u.monde * vec4<f32>(relatif, 1.0);
    s.relatif = relatif;
    s.k = k;
    return s;
}

fn cache(e: S) -> bool {
    let p = vec2<i32>(e.position.xy * u.profondeur / u.taille);
    let d = textureLoad(fond, clamp(p, vec2<i32>(0), vec2<i32>(u.profondeur) - 1), 0);
    return d > e.position.z;
}

fn ondule(uv: vec2<f32>) -> vec2<f32> {
    let t = u.reglages.y;
    return vec2<f32>(sin(uv.y * 70.0 + t * 2.8) + sin(uv.y * 29.0 - t * 1.5), cos(uv.x * 64.0 + t * 2.3) + sin(uv.x * 33.0 + t * 1.1));
}

@fragment
fn fs(e: S) -> @location(0) vec4<f32> {
    if (cache(e)) {
        discard;
    }
    let ecran = e.position.xy / u.taille;
    let c = u.vue * vec4<f32>(e.relatif, 1.0);
    let ndc = c.xy / c.w;
    let uv = vec2<f32>(ndc.x * 0.5 + 0.5, 0.5 - ndc.y * 0.5);
    let bord = smoothstep(0.55, 1.0, e.k);
    let au_dela = textureSampleLevel(image, echantillon, uv + ondule(uv) * 0.0035 * bord, 0.0).rgb;
    let ici = textureSampleLevel(copie, echantillon, ecran + ondule(ecran) * 0.0045, 0.0).rgb;
    let melange = smoothstep(0.72, 1.0, e.k);
    return vec4<f32>(mix(au_dela * mix(vec3<f32>(1.0), vec3<f32>(1.0, 0.8, 0.65), bord * 0.5), ici, melange), 1.0);
}

@fragment
fn fs_halo(e: S) -> @location(0) vec4<f32> {
    if (cache(e)) {
        discard;
    }
    let force = 1.0 - smoothstep(1.0, 1.5, e.k);
    let uv = e.position.xy / u.taille;
    let couleur = textureSampleLevel(copie, echantillon, uv + ondule(uv) * 0.0045 * force, 0.0).rgb;
    return vec4<f32>(couleur, 1.0);
}
"#;

fn preparer(device: &wgpu::Device, format: wgpu::TextureFormat) -> Gpu {
    let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("hystoria chaleur"),
        source: wgpu::ShaderSource::Wgsl(SHADER.into()),
    });
    let texture = |binding: u32, sample_type| wgpu::BindGroupLayoutEntry {
        binding,
        visibility: wgpu::ShaderStages::FRAGMENT,
        ty: wgpu::BindingType::Texture {
            sample_type,
            view_dimension: wgpu::TextureViewDimension::D2,
            multisampled: false,
        },
        count: None,
    };
    let disposition = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("hystoria chaleur"),
        entries: &[
            wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            },
            texture(1, wgpu::TextureSampleType::Float { filterable: true }),
            wgpu::BindGroupLayoutEntry {
                binding: 2,
                visibility: wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                count: None,
            },
            texture(3, wgpu::TextureSampleType::Depth),
            texture(4, wgpu::TextureSampleType::Float { filterable: true }),
        ],
    });
    let agencement = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some("hystoria chaleur"),
        bind_group_layouts: &[Some(&disposition)],
        ..Default::default()
    });
    let creer = |entree: &str| {
        device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("hystoria chaleur"),
            layout: Some(&agencement),
            vertex: wgpu::VertexState {
                module: &module,
                entry_point: Some("vs"),
                compilation_options: Default::default(),
                buffers: &[Some(wgpu::VertexBufferLayout {
                    array_stride: 16,
                    step_mode: wgpu::VertexStepMode::Vertex,
                    attributes: &wgpu::vertex_attr_array![0 => Float32x3, 1 => Float32],
                })],
            },
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: None,
            multisample: Default::default(),
            fragment: Some(wgpu::FragmentState {
                module: &module,
                entry_point: Some(entree),
                compilation_options: Default::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format,
                    blend: None,
                    write_mask: wgpu::ColorWrites::COLOR,
                })],
            }),
            multiview_mask: None,
            cache: None,
        })
    };
    let fenetre = creer("fs");
    let halo = creer("fs_halo");
    let echantillon = device.create_sampler(&wgpu::SamplerDescriptor {
        label: Some("hystoria chaleur"),
        mag_filter: wgpu::FilterMode::Linear,
        min_filter: wgpu::FilterMode::Linear,
        address_mode_u: wgpu::AddressMode::ClampToEdge,
        address_mode_v: wgpu::AddressMode::ClampToEdge,
        ..Default::default()
    });
    let uniformes = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("hystoria chaleur"),
        size: 160,
        usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    let sommets = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("hystoria chaleur"),
        size: (SOMMETS_MAX * 16) as u64,
        usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    Gpu {
        format,
        fenetre,
        halo,
        copie: None,
        disposition,
        echantillon,
        uniformes,
        sommets,
    }
}

struct Maillage {
    octets: Vec<u8>,
    camera: [f64; 3],
}

impl Maillage {
    fn sommet(&mut self, p: [f64; 3], k: f64) {
        for v in [
            (p[0] - self.camera[0]) as f32,
            (p[1] - self.camera[1]) as f32,
            (p[2] - self.camera[2]) as f32,
            k as f32,
        ] {
            self.octets.extend_from_slice(&v.to_le_bytes());
        }
    }

    fn compte(&self) -> u32 {
        (self.octets.len() / 16) as u32
    }

    fn anneau(&mut self, point: &dyn Fn(f64, f64) -> [f64; 3], k0: f64, k1: f64, v0: f64, v1: f64) {
        for i in 0..SEGMENTS {
            let a0 = i as f64 / SEGMENTS as f64 * std::f64::consts::TAU;
            let a1 = (i + 1) as f64 / SEGMENTS as f64 * std::f64::consts::TAU;
            let (i0, i1, o0, o1) = (point(a0, k0), point(a1, k0), point(a0, k1), point(a1, k1));
            self.sommet(i0, v0);
            self.sommet(i1, v0);
            self.sommet(o1, v1);
            self.sommet(i0, v0);
            self.sommet(o1, v1);
            self.sommet(o0, v1);
        }
    }

    fn eventail(
        &mut self,
        centre: [f64; 3],
        point: &dyn Fn(f64, f64) -> [f64; 3],
        k: f64,
        v0: f64,
        v1: f64,
    ) {
        for i in 0..SEGMENTS {
            let a0 = i as f64 / SEGMENTS as f64 * std::f64::consts::TAU;
            let a1 = (i + 1) as f64 / SEGMENTS as f64 * std::f64::consts::TAU;
            self.sommet(centre, v0);
            self.sommet(point(a0, k), v1);
            self.sommet(point(a1, k), v1);
        }
    }
}

fn monde_dessine(monde: &mut WorldDrawn<'_>) {
    *TAILLE.lock().unwrap() = monde.size;
    let image = IMAGE.lock().unwrap().take();
    let porte = PORTE.lock().unwrap().take();
    let zones = std::mem::take(&mut *ZONES.lock().unwrap());
    CHAUD.store(!zones.is_empty(), Ordering::Relaxed);
    let camera = [monde.camera.x, monde.camera.y, monde.camera.z];
    let mut halo = Maillage {
        octets: Vec::new(),
        camera,
    };
    for z in &zones {
        let (dx, dz) = (camera[0] - z.base[0], camera[2] - z.base[2]);
        let n = dx.hypot(dz);
        if !(0.05..96.0).contains(&n) {
            continue;
        }
        let droite = [-dz / n, dx / n];
        let centre = [z.base[0], z.base[1] + z.hauteur * 0.5, z.base[2]];
        let (a, b) = (z.largeur * 0.5, z.hauteur * 0.5);
        let point = |angle: f64, k: f64| {
            let (s, c) = angle.sin_cos();
            [
                centre[0] + droite[0] * c * a * k,
                centre[1] + s * b * k,
                centre[2] + droite[1] * c * a * k,
            ]
        };
        halo.eventail(centre, &point, 1.0, 1.5 - 0.5 * z.force, 1.5);
    }
    let mut fenetre = Maillage {
        octets: Vec::new(),
        camera,
    };
    let mut ouverte = None;
    if let (Some(_), Some(porte)) = (image.as_ref(), porte.as_ref())
        && let Some(forme) = Forme::new(
            porte.ici,
            camera,
            breche::temps(),
            porte.force,
            porte.largeur,
        )
    {
        let point = |angle: f64, k: f64| forme.point(angle, k);
        fenetre.eventail(forme.centre, &point, BORD, 0.0, 1.0);
        halo.anneau(&point, BORD, HALO, BORD, HALO);
        ouverte = Some(porte.ici);
    }
    *OUVERTE.lock().unwrap() = ouverte;
    if halo.octets.is_empty() && fenetre.octets.is_empty() {
        return;
    }
    if (halo.compte() + fenetre.compte()) as usize > SOMMETS_MAX {
        return;
    }
    let mut gpu = GPU.lock().unwrap();
    if gpu.as_ref().is_none_or(|g| g.format != monde.color_format) {
        *gpu = Some(preparer(monde.device, monde.color_format));
    }
    let Some(g) = gpu.as_mut() else {
        return;
    };
    if g.copie.as_ref().is_none_or(|c| c.2 != monde.size) {
        let texture = monde.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("hystoria chaleur"),
            size: wgpu::Extent3d {
                width: monde.size[0],
                height: monde.size[1],
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: monde.color_format,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        let vue = texture.create_view(&wgpu::TextureViewDescriptor::default());
        g.copie = Some((texture, vue, monde.size));
    }
    let Some((copie, copie_vue, _)) = g.copie.as_ref() else {
        return;
    };
    monde.encoder.copy_texture_to_texture(
        monde.color.as_image_copy(),
        copie.as_image_copy(),
        wgpu::Extent3d {
            width: monde.size[0],
            height: monde.size[1],
            depth_or_array_layers: 1,
        },
    );
    let projection = image.as_ref().map_or(Mat4::IDENTITY, |i| i.projection);
    let mut uniformes = Vec::with_capacity(160);
    for v in monde
        .jittered
        .to_cols_array()
        .into_iter()
        .chain(projection.to_cols_array())
        .chain([
            monde.size[0] as f32,
            monde.size[1] as f32,
            monde.depth_size[0] as f32,
            monde.depth_size[1] as f32,
            0.3,
            breche::temps() as f32,
            0.0,
            0.0,
        ])
    {
        uniformes.extend_from_slice(&v.to_le_bytes());
    }
    monde.queue.write_buffer(&g.uniformes, 0, &uniformes);
    let n_halo = halo.compte();
    let mut octets = halo.octets;
    octets.extend_from_slice(&fenetre.octets);
    monde.queue.write_buffer(&g.sommets, 0, &octets);
    let vue_image = image.as_ref().map_or(copie_vue, |i| &i.vue);
    let groupe = monde.device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("hystoria chaleur"),
        layout: &g.disposition,
        entries: &[
            wgpu::BindGroupEntry {
                binding: 0,
                resource: g.uniformes.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 1,
                resource: wgpu::BindingResource::TextureView(vue_image),
            },
            wgpu::BindGroupEntry {
                binding: 2,
                resource: wgpu::BindingResource::Sampler(&g.echantillon),
            },
            wgpu::BindGroupEntry {
                binding: 3,
                resource: wgpu::BindingResource::TextureView(monde.depth),
            },
            wgpu::BindGroupEntry {
                binding: 4,
                resource: wgpu::BindingResource::TextureView(copie_vue),
            },
        ],
    });
    let mut passe = monde
        .encoder
        .begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("hystoria chaleur"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: monde.color_view,
                resolve_target: None,
                depth_slice: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Load,
                    store: wgpu::StoreOp::Store,
                },
            })],
            ..Default::default()
        });
    passe.set_bind_group(0, &groupe, &[]);
    passe.set_vertex_buffer(0, g.sommets.slice(..));
    if n_halo > 0 {
        passe.set_pipeline(&g.halo);
        passe.draw(0..n_halo, 0..1);
    }
    if !fenetre.octets.is_empty() {
        passe.set_pipeline(&g.fenetre);
        passe.draw(n_halo..n_halo + fenetre.compte(), 0..1);
    }
}
