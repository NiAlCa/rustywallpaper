//! A single Shadertoy-style GLSL file (`mainImage`) as a wallpaper: one full-screen triangle per
//! monitor. This module is RustyWallpaper's own, not part of frame-rust.

use std::cell::Cell;
use std::fmt::Write as _;
use std::path::Path;

use naga::back::wgsl;
use naga::front::glsl;
use naga::valid::{Capabilities, ValidationFlags, Validator};

use crate::scene_renderer::{create_offscreen_target, read_back_rgba};
use crate::{GpuContext, RenderError, Result};

const PRELUDE: &str = "#version 450 core
layout(location = 0) out vec4 rw_color;
layout(set = 0, binding = 0) uniform RwGlobals {
    vec3 iResolution;
    float iTime;
    vec4 iMouse;
    vec4 iDate;
    float iTimeDelta;
    float iFrameRate;
    int iFrame;
    int rw_zero;
};
float rw_exact_x(float v) { return intBitsToFloat(floatBitsToInt(v) ^ rw_zero); }
vec2 rw_exact_xy(vec2 v) { return intBitsToFloat(floatBitsToInt(v) ^ ivec2(rw_zero)); }
vec3 rw_exact_xyz(vec3 v) { return intBitsToFloat(floatBitsToInt(v) ^ ivec3(rw_zero)); }
vec4 rw_exact_xyzw(vec4 v) { return intBitsToFloat(floatBitsToInt(v) ^ ivec4(rw_zero)); }
";

/// Shadertoy counts rows from the bottom, screens from the top.
const MAIN: &str = "
void main() {
    vec4 color = vec4(0.0);
    mainImage(color, vec2(gl_FragCoord.x, iResolution.y - gl_FragCoord.y));
    rw_color = vec4(color.rgb, 1.0);
}
";

const VERTEX: &str = "@vertex
fn main(@builtin(vertex_index) i: u32) -> @builtin(position) vec4<f32> {
    return vec4<f32>(select(-1.0, 3.0, i == 1u), select(-1.0, 3.0, i == 2u), 0.0, 1.0);
}";

/// Matches the `RwGlobals` block in `PRELUDE`: 4 rows of 4 values.
const GLOBALS_SIZE: usize = 64;

/// What changes from frame to frame, the same for every monitor.
#[derive(Clone, Copy, Default)]
struct Clock {
    time: f32,
    delta: f32,
    frame: i32,
    /// Year, month (from 0), day, seconds since midnight.
    date: [f32; 4],
}

/// A shader file, ready to paint.
pub struct ShaderWallpaper {
    pipeline: wgpu::RenderPipeline,
    uniforms: wgpu::Buffer,
    bind_group: wgpu::BindGroup,
    uses_mouse: bool,
    animated: bool,
    clock: Cell<Clock>,
    /// Normalized cursor position from the top left, kept while the cursor is elsewhere.
    mouse: Cell<Option<(f32, f32)>>,
    pressed: Cell<bool>,
}

impl ShaderWallpaper {
    /// Says whether the file can be shown, and if not, why and on which line.
    pub fn check(path: &Path) -> Result<()> {
        translate(&read(path)?).map(drop)
    }

    pub fn load(gpu: &GpuContext, path: &Path, format: wgpu::TextureFormat) -> Result<Self> {
        let source = read(path)?;
        let fragment = translate(&source)?;
        let code = without_comments(&source);
        let device = gpu.device();
        let errors = device.push_error_scope(wgpu::ErrorFilter::Validation);
        let module = |label, text: String| {
            device.create_shader_module(wgpu::ShaderModuleDescriptor {
                label: Some(label),
                source: wgpu::ShaderSource::Wgsl(text.into()),
            })
        };
        let vertex = module("shader-wallpaper-vertex", VERTEX.into());
        let fragment = module("shader-wallpaper-fragment", fragment);
        let uniforms = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("shader-wallpaper-uniforms"),
            size: GLOBALS_SIZE as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("shader-wallpaper-bindings"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            }],
        });
        let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("shader-wallpaper-bindings"),
            layout: &layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: uniforms.as_entire_binding(),
            }],
        });
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("shader-wallpaper-layout"),
            bind_group_layouts: &[Some(&layout)],
            immediate_size: 0,
        });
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
                targets: &[Some(format.into())],
                compilation_options: wgpu::PipelineCompilationOptions::default(),
            }),
            multiview_mask: None,
            cache: None,
        });
        if let Some(error) = pollster::block_on(errors.pop()) {
            return Err(RenderError::ShaderCompile(error.to_string()));
        }
        Ok(Self {
            pipeline,
            uniforms,
            bind_group,
            uses_mouse: code.contains("iMouse"),
            animated: ["iTime", "iFrame", "iDate", "iMouse"]
                .iter()
                .any(|input| code.contains(input)),
            clock: Cell::default(),
            mouse: Cell::default(),
            pressed: Cell::default(),
        })
    }

    #[must_use]
    pub const fn uses_mouse(&self) -> bool {
        self.uses_mouse
    }

    /// Shows the same picture forever, so one frame is enough.
    #[must_use]
    pub const fn is_static(&self) -> bool {
        !self.animated
    }

    pub fn set_pressed(&self, pressed: bool) {
        self.pressed.set(pressed);
    }

    /// Moves on to the next frame. `date` is year, month (from 0), day, seconds since midnight.
    pub fn advance(&self, time: f32, date: [f32; 4]) {
        let before = self.clock.get();
        self.clock.set(Clock {
            time,
            delta: (time - before.time).max(0.0),
            frame: before.frame.wrapping_add(1),
            date,
        });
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
        let globals = globals(
            self.clock.get(),
            (width as f32, height as f32),
            self.mouse.get(),
            self.pressed.get(),
        );
        gpu.queue().write_buffer(&self.uniforms, 0, &globals);
        let mut encoder = gpu
            .device()
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("shader-wallpaper-encoder"),
            });
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("shader-wallpaper-pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view,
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
            pass.set_pipeline(&self.pipeline);
            pass.set_bind_group(0, &self.bind_group, &[]);
            pass.draw(0..3, 0..1);
        }
        gpu.queue().submit(Some(encoder.finish()));
    }

    /// Saves one frame of the shader at `path` as a PNG, `time` seconds in.
    pub fn save_preview(path: &Path, png: &Path, size: (u32, u32), time: f32) -> Result<()> {
        let config = crate::GpuContextConfig::default();
        let gpu = GpuContext::new(GpuContext::create_instance(config), None, config)?;
        let shader = Self::load(&gpu, path, wgpu::TextureFormat::Rgba8Unorm)?;
        shader.advance(time, [2026.0, 0.0, 1.0, 43_200.0]);
        let usage = wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC;
        let target = create_offscreen_target(&gpu, size.0, size.1, usage);
        let view = target.create_view(&wgpu::TextureViewDescriptor::default());
        shader.render_to_view(&gpu, &view, size.0, size.1, None);
        let rgba = read_back_rgba(&gpu, &target)?;
        image::RgbaImage::from_raw(size.0, size.1, rgba)
            .ok_or_else(|| RenderError::Io("preview size mismatch".into()))?
            .save(png)
            .map_err(|e| RenderError::Io(format!("save `{}`: {e}", png.display())))
    }
}

fn read(path: &Path) -> Result<String> {
    let bytes = std::fs::read(path)
        .map_err(|e| RenderError::Io(format!("read `{}`: {e}", path.display())))?;
    let text = String::from_utf8_lossy(&bytes);
    Ok(text.trim_start_matches('\u{feff}').to_string())
}

fn globals(
    clock: Clock,
    (width, height): (f32, f32),
    mouse: Option<(f32, f32)>,
    pressed: bool,
) -> [u8; GLOBALS_SIZE] {
    // Untouched is all zeros on Shadertoy; many shaders then move by themselves.
    let [x, y] = mouse.map_or([0.0; 2], |(x, y)| [x * width, (1.0 - y) * height]);
    let [click_x, click_y] = if pressed { [x, y] } else { [0.0; 2] };
    let rate = if clock.delta > 0.0 { 1.0 / clock.delta } else { 0.0 };
    let [year, month, day, seconds] = clock.date;
    let rows = [
        width, height, 1.0, clock.time,
        x, y, click_x, click_y,
        year, month, day, seconds,
        clock.delta, rate, f32::from_bits((clock.frame - 1).max(0) as u32), 0.0,
    ];
    let mut bytes = [0; GLOBALS_SIZE];
    for (place, value) in bytes.chunks_exact_mut(4).zip(rows) {
        place.copy_from_slice(&value.to_bits().to_le_bytes());
    }
    bytes
}

/// The source without its comments, for looking up which inputs it uses.
fn without_comments(source: &str) -> String {
    let (mut code, mut rest) = (String::new(), source);
    while let Some(start) = rest.find("//").into_iter().chain(rest.find("/*")).min() {
        code.push_str(&rest[..start]);
        let end = if rest[start..].starts_with("//") { "\n" } else { "*/" };
        let length = rest[start + 2..].find(end).map(|found| start + 2 + found + end.len());
        rest = &rest[length.unwrap_or(rest.len())..];
        code.push('\n');
    }
    code + rest
}

/// VS Code's Shader Toy extension and some wallpaper apps define a slider with
/// `#iUniform float speed = 0.5 in { 0.0, 1.0 }`. There are no sliders here, so such a value
/// always keeps its default. Lines stay in place, for the line numbers in messages.
fn fixed_sliders(source: &str) -> String {
    let mut code = String::with_capacity(source.len());
    for line in source.lines() {
        let slider = line.trim_start().strip_prefix("#iUniform").and_then(|rest| {
            let (kind_and_name, rest) = rest.split_once('=')?;
            let value = [" in ", " in{", " step ", "//"]
                .iter()
                .fold(rest, |value, end| value.split(end).next().unwrap_or(value));
            Some(format!("const {} = {};", kind_and_name.trim(), value.trim()))
        });
        code.push_str(&slider.map_or(line.into(), |line| line.replace("color3", "vec3")));
        code.push('\n');
    }
    code
}

/// Pins the values given to the shader's functions. Shaders often make noise with a function such
/// as `hash(cell + vec2(1.0, 0.0))` that blows up the smallest rounding difference. Graphics
/// drivers fold that addition into the function, so two neighbouring cells get different values
/// for the corner they share, and a seam shows. They cannot see through an xor with an input
/// that happens to be zero.
fn exact_arguments(wgsl: &str) -> String {
    let mut code = String::with_capacity(wgsl.len() * 2);
    let mut arguments: Vec<(&str, &str)> = Vec::new();
    for line in wgsl.lines() {
        if let Some(function) = line.strip_prefix("fn ") {
            arguments.clear();
            if let Some((name, rest)) = function.split_once('(')
                && !name.starts_with("rw_exact")
            {
                let list = rest.split_once(')').map_or("", |(list, _)| list);
                arguments.extend(list.split(", ").filter_map(|one| one.split_once(": ")));
            }
        }
        // naga copies every argument into a variable first: `p_1 = p;`
        let pinned = line.trim().strip_suffix(';').and_then(|copy| {
            let (variable, value) = copy.split_once(" = ")?;
            let (_, kind) = arguments.iter().find(|(name, _)| *name == value)?;
            let exact = match *kind {
                "f32" => "rw_exact_x",
                "vec2<f32>" => "rw_exact_xy",
                "vec3<f32>" => "rw_exact_xyz",
                "vec4<f32>" => "rw_exact_xyzw",
                _ => return None,
            };
            Some(format!("    {variable} = {exact}({value});"))
        });
        code.push_str(pinned.as_deref().unwrap_or(line));
        code.push('\n');
    }
    code
}

/// Turns the GLSL file into WGSL, or says what is wrong with it.
fn translate(source: &str) -> Result<String> {
    let code = without_comments(source);
    if !code.contains("mainImage") {
        return Err(RenderError::ShaderCompile(
            "this is not a Shadertoy-style shader: it has no mainImage function".into(),
        ));
    }
    if code.contains("iChannel") {
        return Err(RenderError::ShaderCompile(
            "this shader needs a texture, sound or extra pass (iChannel), which is not supported yet"
                .into(),
        ));
    }
    let full = format!("{PRELUDE}{}\n{MAIN}", fixed_sliders(source));
    // Describes a mistake by its place in the user's file.
    let mistake = |message: String, line: Option<u32>| {
        let mut text = String::new();
        let line = line.and_then(|line| line.checked_sub(PRELUDE.lines().count() as u32));
        if let Some(line) = line.filter(|l| (1..=source.lines().count() as u32).contains(l)) {
            let _ = write!(text, "line {line}: ");
        }
        RenderError::ShaderCompile(text + &message)
    };
    let module = glsl::Frontend::default()
        .parse(&glsl::Options::from(naga::ShaderStage::Fragment), &full)
        .map_err(|problems| match problems.errors.first() {
            Some(first) => {
                let line = first.location(&full).map(|place| place.line_number);
                mistake(first.kind.to_string(), line)
            }
            None => mistake("the shader could not be read".into(), None),
        })?;
    let info = Validator::new(ValidationFlags::all(), Capabilities::empty())
        .validate(&module)
        .map_err(|problem| {
            let line = problem.location(&full).map(|place| place.line_number);
            let problem = problem.into_inner();
            // The outer error only says "entry point is invalid"; the innermost one says why.
            let mut cause: &dyn std::error::Error = &problem;
            while let Some(inner) = cause.source() {
                cause = inner;
            }
            mistake(cause.to_string(), line)
        })?;
    wgsl::write_string(&module, &info, wgsl::WriterFlags::empty())
        .map(|wgsl| exact_arguments(&wgsl))
        .map_err(|e| mistake(e.to_string(), None))
}

#[cfg(test)]
mod tests {
    use super::*;

    const PLAIN: &str = "void mainImage(out vec4 color, in vec2 at) {
    vec2 uv = at / iResolution.xy;
    color = vec4(uv, 0.5 + 0.5 * sin(iTime + float(iFrame) + iMouse.x + iDate.w), 1.0);
}";

    fn problem(source: &str) -> String {
        translate(source).expect_err("should be refused").to_string()
    }

    #[test]
    fn shadertoy_code_is_translated() {
        translate(PLAIN).expect("a plain shader");
        translate(&format!("// uses no iChannel0\n{PLAIN}")).expect("a comment changes nothing");
    }

    #[test]
    fn function_arguments_are_pinned() {
        let source = "float hash(vec2 p, float q) { p *= q; return fract(p.x * p.y); }\n".to_string()
            + &PLAIN.replace("0.5 +", "hash(uv + 1.0, 2.0) +");
        let wgsl = translate(&source).expect("a shader with a function");
        assert!(wgsl.contains("= rw_exact_xy(p);"), "{wgsl}");
        assert!(wgsl.contains("= rw_exact_x(q);"), "{wgsl}");
        naga::front::wgsl::parse_str(&wgsl).expect("still valid");
    }

    #[test]
    fn sliders_keep_their_default() {
        let sliders = "#iUniform float speed = 0.5 in { 0.0, 1.0 } step 0.1
#iUniform color3 tint = color3(1.0, 0.5, 0.0) // warm
float a = 1.0;
";
        assert_eq!(
            fixed_sliders(sliders),
            "const float speed = 0.5;\nconst vec3 tint = vec3(1.0, 0.5, 0.0);\nfloat a = 1.0;\n"
        );
        let used = PLAIN.replace("0.5 +", "speed * tint.x +");
        translate(&format!("{sliders}{used}")).expect("sliders work as constants");
    }

    #[test]
    fn mistakes_name_the_line_in_the_users_file() {
        let broken = PLAIN.replace("at / iResolution.xy", "at / nothing.xy");
        assert!(problem(&broken).contains("line 2: "), "{}", problem(&broken));
        assert!(problem("void main() {}").contains("mainImage"));
        assert!(problem(&PLAIN.replace("iTime", "texture(iChannel0, uv).x")).contains("iChannel"));
    }

    #[test]
    fn inputs_land_where_the_shader_reads_them() {
        let clock = Clock { time: 2.0, delta: 0.5, frame: 1, date: [2026.0, 0.0, 1.0, 9.0] };
        let bytes = globals(clock, (200.0, 100.0), Some((0.25, 0.25)), false);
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
    }
}
