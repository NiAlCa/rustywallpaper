//! A single Shadertoy-style GLSL file (`mainImage`) as a wallpaper: one full-screen triangle per
//! monitor, after its helper shaders. This module is RustyWallpaper's own, not part of frame-rust.

use std::cell::{Cell, RefCell};
use std::path::{Path, PathBuf};

use frame_audio::AudioSpectrumSnapshot;

use crate::scene_renderer::{create_offscreen_target, read_back_rgba};
use crate::shader_source::{self, CHANNELS, Channel, Input};
use crate::{GpuContext, RenderError, Result};

const VERTEX: &str = "@vertex
fn main(@builtin(vertex_index) i: u32) -> @builtin(position) vec4<f32> {
    return vec4<f32>(select(-1.0, 3.0, i == 1u), select(-1.0, 3.0, i == 2u), 0.0, 1.0);
}";

/// Matches the `RwGlobals` block in `shader_source`: 9 rows of 4 values.
const GLOBALS_SIZE: usize = 144;

/// Shadertoy's sound texture: frequencies in the first row, the sound wave in the second.
const SOUND_SIZE: (u32, u32) = (512, 2);

/// What changes from frame to frame, the same for every monitor.
#[derive(Clone, Copy, Default)]
struct Clock {
    time: f64,
    delta: f32,
    /// Counts the frames of the wallpaper as a whole.
    tick: u64,
    /// Year, month (from 0), day, seconds since midnight.
    date: [f32; 4],
}

struct Pass {
    pipeline: wgpu::RenderPipeline,
    channels: [Option<Channel>; CHANNELS],
    samplers: [wgpu::Sampler; CHANNELS],
}

/// What a shader keeps for one monitor size. Monitors of the same size share it.
struct Canvas {
    size: (u32, u32),
    /// Two pictures per helper that take turns, so a helper can read its previous frame.
    pictures: Vec<[wgpu::TextureView; 2]>,
    /// Per pass: its inputs, and what it reads when the first or second picture is being drawn.
    passes: Vec<(wgpu::Buffer, [wgpu::BindGroup; 2])>,
    turn: Turn,
}

/// Which frame a canvas shows.
#[derive(Default)]
struct Turn {
    /// Frames drawn at this size, from 1. Helpers often set themselves up in their first frame.
    frame: i32,
    tick: u64,
}

impl Turn {
    /// Goes along to frame `tick` of the wallpaper. False when this size has drawn it already,
    /// for another monitor.
    fn step(&mut self, tick: u64) -> bool {
        let new = self.tick != tick;
        if new {
            self.tick = tick;
            self.frame = self.frame.wrapping_add(1);
        }
        new
    }

    /// The one of the two pictures of a helper that is drawn in this frame.
    const fn picture(&self) -> usize {
        (self.frame & 1) as usize
    }
}

/// A shader file, ready to paint.
pub struct ShaderWallpaper {
    /// In drawing order: the helpers, then the shader itself.
    passes: Vec<Pass>,
    layout: wgpu::BindGroupLayout,
    helper_format: wgpu::TextureFormat,
    sound: wgpu::Texture,
    canvases: RefCell<Vec<Canvas>>,
    uses_mouse: bool,
    uses_sound: bool,
    animated: bool,
    clock: Cell<Clock>,
    /// Normalized cursor position from the top left, kept while the cursor is elsewhere.
    mouse: Cell<Option<(f32, f32)>>,
    pressed: Cell<bool>,
}

impl ShaderWallpaper {
    /// The shader file and every helper file it names.
    #[must_use]
    pub fn files(path: &Path) -> Vec<PathBuf> {
        shader_source::files(path)
    }

    pub fn load(gpu: &GpuContext, path: &Path, format: wgpu::TextureFormat) -> Result<Self> {
        let sources = shader_source::load(path)?;
        let device = gpu.device();
        // Helpers store positions and heights, not only colors, so they need the precision.
        let helper_format = if device.features().contains(wgpu::Features::FLOAT32_FILTERABLE) {
            wgpu::TextureFormat::Rgba32Float
        } else {
            wgpu::TextureFormat::Rgba16Float
        };
        let module = |label, text: String| {
            device.create_shader_module(wgpu::ShaderModuleDescriptor {
                label: Some(label),
                source: wgpu::ShaderSource::Wgsl(text.into()),
            })
        };
        let vertex = module("shader-wallpaper-vertex", VERTEX.into());
        let entry = |binding: usize, ty| wgpu::BindGroupLayoutEntry {
            binding: binding as u32,
            visibility: wgpu::ShaderStages::FRAGMENT,
            ty,
            count: None,
        };
        let mut entries = vec![entry(
            0,
            wgpu::BindingType::Buffer {
                ty: wgpu::BufferBindingType::Uniform,
                has_dynamic_offset: false,
                min_binding_size: None,
            },
        )];
        for slot in 0..CHANNELS {
            let picture = wgpu::BindingType::Texture {
                sample_type: wgpu::TextureSampleType::Float { filterable: true },
                view_dimension: wgpu::TextureViewDimension::D2,
                multisampled: false,
            };
            let sampler = wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering);
            entries.push(entry(1 + slot, picture));
            entries.push(entry(1 + CHANNELS + slot, sampler));
        }
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("shader-wallpaper-bindings"),
            entries: &entries,
        });
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("shader-wallpaper-layout"),
            bind_group_layouts: &[Some(&layout)],
            immediate_size: 0,
        });
        let last = sources.len() - 1;
        let uses = |input: &str| sources.iter().any(|pass| pass.code.contains(input));
        let uses_mouse = uses("iMouse");
        let uses_sound = sources
            .iter()
            .flat_map(|pass| pass.channels.iter().flatten())
            .any(|channel| channel.input == Input::Sound);
        let animated = uses_sound
            || last > 0
            || uses_mouse
            || ["iTime", "iFrame", "iDate", "iChannelTime"].into_iter().any(uses);
        let build = |(place, source): (usize, shader_source::Pass)| {
            let fragment = module("shader-wallpaper-fragment", source.wgsl);
            let target = if place == last { format } else { helper_format };
            let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some("shader-wallpaper-pipeline"),
                layout: Some(&pipeline_layout),
                vertex: wgpu::VertexState {
                    module: &vertex,
                    entry_point: Some("main"),
                    buffers: &[],
                    compilation_options: wgpu::PipelineCompilationOptions::default(),
                },
                primitive: wgpu::PrimitiveState::default(),
                depth_stencil: None,
                multisample: wgpu::MultisampleState::default(),
                fragment: Some(wgpu::FragmentState {
                    module: &fragment,
                    entry_point: Some("main"),
                    targets: &[Some(target.into())],
                    compilation_options: wgpu::PipelineCompilationOptions::default(),
                }),
                multiview_mask: None,
                cache: None,
            });
            let samplers = source.channels.map(|channel| sampler(device, channel));
            Pass { pipeline, channels: source.channels, samplers }
        };
        let passes = guarded(device, || sources.into_iter().enumerate().map(build).collect())?;
        let sound = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("shader-wallpaper-sound"),
            size: extent(SOUND_SIZE),
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::R8Unorm,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
            texture_binding_view_dimension: None,
        });
        let shader = Self {
            passes,
            layout,
            helper_format,
            sound,
            canvases: RefCell::default(),
            uses_mouse,
            uses_sound,
            animated,
            clock: Cell::default(),
            mouse: Cell::default(),
            pressed: Cell::default(),
        };
        shader.set_sound(gpu, &AudioSpectrumSnapshot::SILENT);
        Ok(shader)
    }

    #[must_use]
    pub const fn uses_mouse(&self) -> bool {
        self.uses_mouse
    }

    #[must_use]
    pub const fn uses_sound(&self) -> bool {
        self.uses_sound
    }

    /// Shows the same picture forever, so one frame is enough.
    #[must_use]
    pub const fn is_static(&self) -> bool {
        !self.animated
    }

    pub fn set_pressed(&self, pressed: bool) {
        self.pressed.set(pressed);
    }

    /// Hands the shader what the computer is playing now.
    pub fn set_sound(&self, gpu: &GpuContext, spectrum: &AudioSpectrumSnapshot) {
        gpu.queue().write_texture(
            self.sound.as_image_copy(),
            &sound_rows(spectrum),
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(SOUND_SIZE.0),
                rows_per_image: None,
            },
            extent(SOUND_SIZE),
        );
    }

    /// Moves on to the next frame. `date` is year, month (from 0), day, seconds since midnight.
    pub fn advance(&self, time: f64, date: [f32; 4]) {
        let before = self.clock.get();
        self.clock.set(Clock {
            time,
            delta: (time - before.time).max(0.0) as f32,
            tick: before.tick + 1,
            date,
        });
    }

    /// Makes what the helpers need for a monitor of this size. Done before the first frame, so
    /// that too little graphics memory is an error and not a crash.
    pub fn prepare(&self, gpu: &GpuContext, width: u32, height: u32) -> Result<()> {
        let size = (width, height);
        if self.canvases.borrow().iter().all(|canvas| canvas.size != size) {
            let canvas = guarded(gpu.device(), || self.canvas(gpu, size))?;
            self.canvases.borrow_mut().push(canvas);
        }
        Ok(())
    }

    /// Paints the current frame. `cursor` is its normalized position from the top left.
    pub fn render_to_view(
        &self,
        gpu: &GpuContext,
        view: &wgpu::TextureView,
        width: u32,
        height: u32,
        cursor: Option<(f32, f32)>,
    ) {
        if cursor.is_some() {
            self.mouse.set(cursor);
        }
        if let Err(error) = self.prepare(gpu, width, height) {
            tracing::error!(%error, "shader wallpaper");
            return;
        }
        let mut canvases = self.canvases.borrow_mut();
        let Some(canvas) = canvases.iter_mut().find(|canvas| canvas.size == (width, height)) else {
            return;
        };
        let clock = self.clock.get();
        let last = self.passes.len() - 1;
        let first = if canvas.turn.step(clock.tick) { 0 } else { last };
        let turn = canvas.turn.picture();
        let mut encoder = gpu
            .device()
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("shader-wallpaper-encoder"),
            });
        for place in first..=last {
            let pass = &self.passes[place];
            let (uniforms, bindings) = &canvas.passes[place];
            let globals = globals(
                clock,
                canvas.turn.frame,
                (width as f32, height as f32),
                self.mouse.get(),
                self.pressed.get(),
                pass.channels,
            );
            gpu.queue().write_buffer(uniforms, 0, &globals);
            let target = canvas.pictures.get(place).map_or(view, |pair| &pair[turn]);
            let mut painter = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("shader-wallpaper-pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: target,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            painter.set_pipeline(&pass.pipeline);
            painter.set_bind_group(0, &bindings[turn], &[]);
            painter.draw(0..3, 0..1);
        }
        gpu.queue().submit(Some(encoder.finish()));
    }

    /// Makes the pictures and bindings for one monitor size.
    fn canvas(&self, gpu: &GpuContext, size: (u32, u32)) -> Canvas {
        let device = gpu.device();
        let picture = || {
            device
                .create_texture(&wgpu::TextureDescriptor {
                    label: Some("shader-wallpaper-helper"),
                    size: extent(size),
                    mip_level_count: 1,
                    sample_count: 1,
                    dimension: wgpu::TextureDimension::D2,
                    format: self.helper_format,
                    usage: wgpu::TextureUsages::TEXTURE_BINDING
                        | wgpu::TextureUsages::RENDER_ATTACHMENT,
                    view_formats: &[],
                    texture_binding_view_dimension: None,
                })
                .create_view(&wgpu::TextureViewDescriptor::default())
        };
        let helpers = self.passes.len() - 1;
        let pictures: Vec<_> = (0..helpers).map(|_| [picture(), picture()]).collect();
        let sound = self.sound.create_view(&wgpu::TextureViewDescriptor::default());
        let bind = |place: usize, uniforms: &wgpu::Buffer, turn: usize| {
            let pass = &self.passes[place];
            let mut entries =
                vec![wgpu::BindGroupEntry { binding: 0, resource: uniforms.as_entire_binding() }];
            for (slot, channel) in pass.channels.iter().enumerate() {
                let view = match channel.map(|channel| channel.input) {
                    // Drawn earlier in this frame, or else still showing the previous one.
                    Some(Input::Pass(read)) if read < place => &pictures[read][turn],
                    Some(Input::Pass(read)) => &pictures[read][1 - turn],
                    // A channel that is not named is not read either, but has to hold something.
                    Some(Input::Sound) | None => &sound,
                };
                entries.push(wgpu::BindGroupEntry {
                    binding: (1 + slot) as u32,
                    resource: wgpu::BindingResource::TextureView(view),
                });
                entries.push(wgpu::BindGroupEntry {
                    binding: (1 + CHANNELS + slot) as u32,
                    resource: wgpu::BindingResource::Sampler(&pass.samplers[slot]),
                });
            }
            device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("shader-wallpaper-bindings"),
                layout: &self.layout,
                entries: &entries,
            })
        };
        let passes = (0..self.passes.len())
            .map(|place| {
                let uniforms = device.create_buffer(&wgpu::BufferDescriptor {
                    label: Some("shader-wallpaper-uniforms"),
                    size: GLOBALS_SIZE as u64,
                    usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
                    mapped_at_creation: false,
                });
                let bindings = [bind(place, &uniforms, 0), bind(place, &uniforms, 1)];
                (uniforms, bindings)
            })
            .collect();
        Canvas { size, pictures, passes, turn: Turn::default() }
    }

    /// Draws the shader at `path` on a small picture and saves that as `png`, `time` seconds in.
    /// Without `png` it only finds out whether the shader works.
    pub fn save_preview(path: &Path, png: Option<&Path>, size: (u32, u32), time: f64) -> Result<()> {
        let config = crate::GpuContextConfig::default();
        let gpu = GpuContext::new(GpuContext::create_instance(config), None, config)?;
        let shader = Self::load(&gpu, path, wgpu::TextureFormat::Rgba8Unorm)?;
        shader.set_sound(&gpu, &example_sound());
        let usage = wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC;
        let target = create_offscreen_target(&gpu, size.0, size.1, usage);
        let view = target.create_view(&wgpu::TextureViewDescriptor::default());
        // Helpers build on their previous frames, so they have to run up to the moment itself. For
        // a check, two frames use both pictures of every helper.
        let frames = match png {
            Some(_) if shader.passes.len() > 1 => (time * 30.0) as u32,
            Some(_) => 1,
            None => 2,
        };
        for frame in 1..=frames {
            let time = time * f64::from(frame) / f64::from(frames);
            shader.advance(time, [2026.0, 0.0, 1.0, 43_200.0]);
            shader.render_to_view(&gpu, &view, size.0, size.1, None);
        }
        let rgba = read_back_rgba(&gpu, &target)?;
        if gpu.is_device_lost() {
            return Err(RenderError::ShaderCompile("the graphics card stopped drawing it".into()));
        }
        let Some(png) = png else { return Ok(()) };
        let problem = |e: String| RenderError::Io(format!("save `{}`: {e}", png.display()));
        // Written under another name first: the studio may be reading the old picture.
        let part = png.with_extension("part");
        image::RgbaImage::from_raw(size.0, size.1, rgba)
            .ok_or_else(|| problem("size mismatch".into()))?
            .save_with_format(&part, image::ImageFormat::Png)
            .map_err(|e| problem(e.to_string()))?;
        std::fs::rename(&part, png).map_err(|e| problem(e.to_string()))
    }
}

/// Makes something on the graphics card. A driver may refuse a shader that is valid, or run out of
/// memory; without this wgpu ends the whole program then.
fn guarded<T>(device: &wgpu::Device, make: impl FnOnce() -> T) -> Result<T> {
    use wgpu::ErrorFilter::{Internal, OutOfMemory, Validation};
    let scopes = [Validation, OutOfMemory, Internal].map(|kind| device.push_error_scope(kind));
    let made = make();
    let errors = scopes.into_iter().rev().filter_map(|scope| pollster::block_on(scope.pop()));
    match errors.collect::<Vec<_>>().into_iter().next() {
        None => Ok(made),
        Some(wgpu::Error::OutOfMemory { .. }) => {
            Err(RenderError::ShaderCompile("there is not enough graphics memory for it".into()))
        }
        Some(error) => Err(RenderError::ShaderCompile(format!(
            "the graphics driver refuses it: {}",
            driver_words(&error.to_string())
        ))),
    }
}

/// The driver's own reason out of a long report: `...(12,3): error X3570: gradient ...`.
fn driver_words(report: &str) -> &str {
    let line = report.lines().find(|line| line.contains("error X"));
    let reason = line.and_then(|line| line.split_once("error X")?.1.split_once(": "));
    reason.map_or_else(|| report.lines().last().unwrap_or(report).trim(), |(_, reason)| reason.trim())
}

const fn extent((width, height): (u32, u32)) -> wgpu::Extent3d {
    wgpu::Extent3d { width, height, depth_or_array_layers: 1 }
}

fn sampler(device: &wgpu::Device, channel: Option<Channel>) -> wgpu::Sampler {
    let edge = if channel.is_some_and(|channel| channel.repeat) {
        wgpu::AddressMode::Repeat
    } else {
        wgpu::AddressMode::ClampToEdge
    };
    let filter = if channel.is_some_and(|channel| channel.sharp) {
        wgpu::FilterMode::Nearest
    } else {
        wgpu::FilterMode::Linear
    };
    device.create_sampler(&wgpu::SamplerDescriptor {
        label: Some("shader-wallpaper-sampler"),
        address_mode_u: edge,
        address_mode_v: edge,
        mag_filter: filter,
        min_filter: filter,
        ..Default::default()
    })
}

/// Lays the 64 bands out the way Shadertoy does: 512 evenly spaced frequencies up to 12 kHz.
/// The capture only gives frequencies, so the row for the sound wave stays flat.
fn sound_rows(spectrum: &AudioSpectrumSnapshot) -> [u8; 1024] {
    let mut rows = [128; 1024];
    let bands = spectrum.left_64.len();
    // `SpectrumAnalyzer` divides 25 Hz to 16 kHz evenly by pitch.
    let (lowest, highest) = (25.0_f32, 16_000.0_f32);
    for (index, value) in rows[..512].iter_mut().enumerate() {
        let hertz = (index as f32 + 0.5) / 512.0 * 12_000.0;
        let pitch = (hertz / lowest).ln() / (highest / lowest).ln();
        let place = (pitch * bands as f32 - 0.5).clamp(0.0, (bands - 1) as f32);
        let (band, part) = (place as usize, place.fract());
        let level = |band: usize| {
            let band = band.min(bands - 1);
            f32::midpoint(spectrum.left_64[band], spectrum.right_64[band])
        };
        let loudness = level(band) * (1.0 - part) + level(band + 1) * part;
        *value = (loudness.clamp(0.0, 1.0) * 255.0).round() as u8;
    }
    rows
}

/// Music for previews: loud low notes, and a few peaks above them.
fn example_sound() -> AudioSpectrumSnapshot {
    let mut spectrum = AudioSpectrumSnapshot::SILENT;
    for (band, level) in spectrum.left_64.iter_mut().enumerate() {
        let place = band as f32;
        *level = 0.85 - place * 0.009 + 0.2 * (place * 1.7).sin() * (place * 0.6).cos();
    }
    spectrum.right_64 = spectrum.left_64;
    spectrum
}

fn globals(
    clock: Clock,
    frame: i32,
    (width, height): (f32, f32),
    mouse: Option<(f32, f32)>,
    pressed: bool,
    channels: [Option<Channel>; CHANNELS],
) -> [u8; GLOBALS_SIZE] {
    // Untouched is all zeros on Shadertoy; many shaders then move by themselves.
    let [x, y] = mouse.map_or([0.0; 2], |(x, y)| [x * width, (1.0 - y) * height]);
    let [click_x, click_y] = if pressed { [x, y] } else { [0.0; 2] };
    let rate = if clock.delta > 0.0 { 1.0 / clock.delta } else { 0.0 };
    let [year, month, day, seconds] = clock.date;
    let rows = [
        width, height, 1.0, clock.time as f32,
        x, y, click_x, click_y,
        year, month, day, seconds,
        clock.delta, rate, f32::from_bits((frame - 1).max(0) as u32), 0.0,
    ];
    let resolutions = channels.map(|channel| match channel.map(|channel| channel.input) {
        Some(Input::Sound) => [SOUND_SIZE.0 as f32, SOUND_SIZE.1 as f32, 1.0, 0.0],
        Some(Input::Pass(_)) => [width, height, 1.0, 0.0],
        None => [0.0; 4],
    });
    let times = [clock.time as f32; CHANNELS];
    let values = rows.into_iter().chain(resolutions.into_iter().flatten()).chain(times);
    let mut bytes = [0; GLOBALS_SIZE];
    for (place, value) in bytes.chunks_exact_mut(4).zip(values) {
        place.copy_from_slice(&value.to_bits().to_le_bytes());
    }
    bytes
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inputs_land_where_the_shader_reads_them() {
        let clock = Clock { time: 2.0, delta: 0.5, tick: 1, date: [2026.0, 0.0, 1.0, 9.0] };
        let sound = Channel { input: Input::Sound, sharp: false, repeat: false };
        let channels = [None, Some(sound), None, None];
        let bytes = globals(clock, 1, (200.0, 100.0), Some((0.25, 0.25)), false, channels);
        let value = |i: usize| f32::from_le_bytes(bytes[i * 4..i * 4 + 4].try_into().unwrap());
        let values: Vec<f32> = (0..14).map(value).collect();
        assert_eq!(
            values,
            [
                200.0, 100.0, 1.0, 2.0, // iResolution, iTime
                50.0, 75.0, 0.0, 0.0, // iMouse counts from the bottom
                2026.0, 0.0, 1.0, 9.0, // iDate
                0.5, 2.0, // iTimeDelta, iFrameRate
            ]
        );
        assert_eq!(&bytes[56..60], &0_i32.to_le_bytes(), "iFrame starts at 0");
        assert_eq!([value(20), value(21), value(22)], [512.0, 2.0, 1.0], "iChannelResolution[1]");
        assert_eq!(value(32), 2.0, "iChannelTime");
    }

    #[test]
    fn monitors_of_one_size_share_a_frame() {
        let mut turn = Turn::default();
        assert!(turn.step(7), "the first monitor draws the helpers");
        let drawn = turn.picture();
        assert!(!turn.step(7), "the second one shows them");
        assert_eq!((turn.frame, turn.picture()), (1, drawn));
        assert!(turn.step(9), "a frame may be skipped while the monitor is covered");
        assert_eq!((turn.frame, turn.picture()), (2, 1 - drawn));
    }

    #[test]
    fn a_driver_report_is_cut_down_to_its_reason() {
        let report = "Validation Error\n\nCaused by:\n  Shader(9,13-40): error X3570: gradient \
                      instruction used in a loop with varying iteration\n more";
        assert_eq!(
            driver_words(report),
            "gradient instruction used in a loop with varying iteration"
        );
        assert_eq!(driver_words("Internal Error\n  out of luck"), "out of luck");
    }

    #[test]
    fn a_tone_lands_at_its_own_frequency() {
        let mut spectrum = AudioSpectrumSnapshot::SILENT;
        assert_eq!(sound_rows(&spectrum)[..512], [0; 512], "silence is black");
        // The middle of band 32 is about 655 Hz.
        spectrum.left_64[32] = 1.0;
        spectrum.right_64[32] = 1.0;
        let rows = sound_rows(&spectrum);
        let loudest = (0..512).max_by_key(|index| rows[*index]).unwrap();
        assert!((26..=29).contains(&loudest), "{loudest}");
        assert_eq!(rows[200], 0);
    }
}
