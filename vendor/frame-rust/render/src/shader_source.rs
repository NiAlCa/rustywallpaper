//! Reads a Shadertoy-style GLSL file and the helper files it names, and turns them into WGSL.
//! This module is RustyWallpaper's own, not part of frame-rust.
//!
//! What a shader reads through `iChannel0` to `iChannel3` is named in the file, the way VS Code's
//! Shader Toy extension does it: `#iChannel0 "audio"` for the sound the computer plays,
//! `#iChannel0 "file://water.glsl"` for a helper shader drawn first, and in a helper
//! `#iChannel0 "self"` for its own previous frame.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use naga::back::wgsl;
use naga::front::glsl::{self, TokenValue};
use naga::valid::{Capabilities, ValidationFlags, Validator};

use crate::{RenderError, Result};

pub(crate) const CHANNELS: usize = 4;
/// Every helper keeps two pictures the size of the screen in graphics memory.
const MAX_PASSES: usize = 8;
/// The longest shaders on Shadertoy are about a fifth of this.
const MAX_BYTES: u64 = 512 * 1024;

/// Version 460 also accepts a `;` after a function, like the browsers do.
const PRELUDE: &str = "#version 460 core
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
    vec3 iChannelResolution[4];
    vec4 iChannelTime;
};
layout(set = 0, binding = 1) uniform texture2D rw_picture0;
layout(set = 0, binding = 2) uniform texture2D rw_picture1;
layout(set = 0, binding = 3) uniform texture2D rw_picture2;
layout(set = 0, binding = 4) uniform texture2D rw_picture3;
layout(set = 0, binding = 5) uniform sampler rw_sampler0;
layout(set = 0, binding = 6) uniform sampler rw_sampler1;
layout(set = 0, binding = 7) uniform sampler rw_sampler2;
layout(set = 0, binding = 8) uniform sampler rw_sampler3;
#define iChannel0 sampler2D(rw_picture0, rw_sampler0)
#define iChannel1 sampler2D(rw_picture1, rw_sampler1)
#define iChannel2 sampler2D(rw_picture2, rw_sampler2)
#define iChannel3 sampler2D(rw_picture3, rw_sampler3)
float rw_exact_x(float v) { return intBitsToFloat(floatBitsToInt(v) ^ rw_zero); }
vec2 rw_exact_xy(vec2 v) { return intBitsToFloat(floatBitsToInt(v) ^ ivec2(rw_zero)); }
vec3 rw_exact_xyz(vec3 v) { return intBitsToFloat(floatBitsToInt(v) ^ ivec3(rw_zero)); }
vec4 rw_exact_xyzw(vec4 v) { return intBitsToFloat(floatBitsToInt(v) ^ ivec4(rw_zero)); }
";

/// `MAIN` turns the picture upside down, and with it the difference between two rows.
const MAIN_PRELUDE: &str = "#define dFdy(v) (-dFdy(v))
#define dFdyCoarse(v) (-dFdyCoarse(v))
#define dFdyFine(v) (-dFdyFine(v))
";

/// Shadertoy counts rows from the bottom, screens from the top.
const MAIN: &str = "
void main() {
    vec4 color = vec4(0.0);
    mainImage(color, vec2(gl_FragCoord.x, iResolution.y - gl_FragCoord.y));
    rw_color = vec4(color.rgb, 1.0);
}
";

/// Only other shaders read what a helper draws, so its rows and its fourth value stay as they are.
const HELPER_MAIN: &str = "
void main() {
    vec4 color = vec4(0.0);
    mainImage(color, gl_FragCoord.xy);
    rw_color = color;
}
";

/// What a channel reads.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Input {
    Sound,
    /// The helper at this place in the drawing order. One that has not been drawn yet this
    /// frame, such as the reader itself, gives its previous frame.
    Pass(usize),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Channel {
    pub input: Input,
    pub sharp: bool,
    pub repeat: bool,
}

/// One shader file, translated.
#[derive(Debug)]
pub(crate) struct Pass {
    pub wgsl: String,
    pub channels: [Option<Channel>; CHANNELS],
    /// The code without comments, for looking up which inputs it uses.
    pub code: String,
}

/// The shader file and every helper file it names, directly or through another helper.
pub(crate) fn files(path: &Path) -> Vec<PathBuf> {
    let mut found = vec![path.to_path_buf()];
    let mut next = 0;
    while next < found.len() && found.len() <= MAX_PASSES {
        let named = read(&found[next]).and_then(|source| named_channels(&source));
        for channel in named.into_iter().flatten().flatten() {
            if let Source::Helper(name) = channel.source {
                let file = path.with_file_name(name);
                if !found.iter().any(|known| same_file(known, &file)) {
                    found.push(file);
                }
            }
        }
        next += 1;
    }
    found
}

/// Reads a shader and its helpers, in drawing order: the shader itself comes last.
pub(crate) fn load(path: &Path) -> Result<Vec<Pass>> {
    let mut loader = Loader::default();
    loader.add(path, &read(path)?, true)?;
    // Helpers may name each other in a circle, so some places are only known now.
    for (reader, slot, file) in std::mem::take(&mut loader.waiting) {
        let place = loader.place(&file).flatten();
        if let (Some(channel), Some(place)) = (&mut loader.passes[reader].channels[slot], place) {
            channel.input = Input::Pass(place);
        }
    }
    Ok(loader.passes)
}

#[derive(Default)]
struct Loader {
    passes: Vec<Pass>,
    /// Every file seen, and its place in the drawing order once that is known.
    files: Vec<(PathBuf, Option<usize>)>,
    /// Channels that read a file whose place is not known yet: (reader, channel, file).
    waiting: Vec<(usize, usize, PathBuf)>,
}

/// Windows does not tell upper from lower case, so neither does this.
fn same_file(a: &Path, b: &Path) -> bool {
    a.as_os_str().eq_ignore_ascii_case(b)
}

impl Loader {
    /// The place of a file in the drawing order. `Some(None)` is a file that is being read.
    fn place(&self, file: &Path) -> Option<Option<usize>> {
        self.files.iter().find(|(known, _)| same_file(known, file)).map(|(_, at)| *at)
    }

    fn add(&mut self, path: &Path, source: &str, is_main: bool) -> Result<usize> {
        if self.files.len() >= MAX_PASSES {
            return refuse(format!("a shader can use at most {} helper files", MAX_PASSES - 1));
        }
        let entry = self.files.len();
        self.files.push((path.into(), None));
        let named = named_channels(source)?;
        let mut channels = [None; CHANNELS];
        let mut waiting = Vec::new();
        for (slot, named) in named.into_iter().enumerate() {
            let Some(NamedChannel { source, sharp, repeat }) = named else { continue };
            let file = match source {
                Source::Sound => None,
                Source::Myself => Some(path.to_path_buf()),
                Source::Helper(name) => Some(path.with_file_name(name)),
            };
            let input = match file {
                None => Input::Sound,
                Some(file) => {
                    // The screen cannot be read back, so there is no previous frame of it.
                    if same_file(&file, &self.files[0].0) {
                        return refuse(
                            "the wallpaper itself cannot be read back; move that part to a helper \
                             file and name it with #iChannel0 \"file://helper.glsl\"",
                        );
                    }
                    match self.place(&file) {
                        Some(Some(place)) => Input::Pass(place),
                        Some(None) => {
                            waiting.push((slot, file));
                            Input::Pass(0)
                        }
                        None => Input::Pass(self.add_helper(&file)?),
                    }
                }
            };
            channels[slot] = Some(Channel { input, sharp, repeat });
        }
        let wgsl = translate(source, is_main)?;
        let place = self.passes.len();
        self.passes.push(Pass { wgsl, channels, code: without_comments(source) });
        self.files[entry].1 = Some(place);
        self.waiting.extend(waiting.into_iter().map(|(slot, file)| (place, slot, file)));
        Ok(place)
    }

    fn add_helper(&mut self, file: &Path) -> Result<usize> {
        let name = file.file_name().unwrap_or_default().to_string_lossy().into_owned();
        if !file.is_file() {
            return refuse(format!("the helper file {name} is missing; it belongs next to the shader"));
        }
        let source = read(file)?;
        self.add(file, &source, false).map_err(|error| match error {
            RenderError::ShaderCompile(problem) => {
                RenderError::ShaderCompile(format!("{name}, {problem}"))
            }
            other => other,
        })
    }
}

fn refuse<T>(problem: impl Into<String>) -> Result<T> {
    Err(RenderError::ShaderCompile(problem.into()))
}

fn read(path: &Path) -> Result<String> {
    let problem = |e: std::io::Error| RenderError::Io(format!("read `{}`: {e}", path.display()));
    if path.metadata().map_err(problem)?.len() > MAX_BYTES {
        return refuse(format!("the file is larger than {} KB", MAX_BYTES / 1024));
    }
    let bytes = std::fs::read(path).map_err(problem)?;
    let text = String::from_utf8_lossy(&bytes);
    Ok(text.trim_start_matches('\u{feff}').to_string())
}

#[derive(Debug, PartialEq, Eq)]
enum Source {
    Sound,
    Myself,
    /// A shader file in the same folder.
    Helper(String),
}

#[derive(Debug, PartialEq, Eq)]
struct NamedChannel {
    source: Source,
    sharp: bool,
    repeat: bool,
}

/// Reads the `#iChannel` lines, such as `#iChannel0 "audio"` and
/// `#iChannel0::MagFilter "Nearest"`.
fn named_channels(source: &str) -> Result<[Option<NamedChannel>; CHANNELS]> {
    let mut channels = [const { None }; CHANNELS];
    for (index, line) in without_comments(source).lines().enumerate() {
        let Some(rest) = line.trim_start().strip_prefix("#iChannel") else { continue };
        let line = index + 1;
        let slot = rest.chars().next().and_then(|digit| digit.to_digit(10)).unwrap_or(9) as usize;
        let value = rest.split('"').nth(1);
        let (Some(channel), Some(value)) = (channels.get_mut(slot), value) else {
            return refuse(format!("line {line}: expected something like #iChannel0 \"audio\""));
        };
        if let Some(option) = rest[1..].strip_prefix("::") {
            if let Some(NamedChannel { sharp, repeat, .. }) = channel {
                match option.split_whitespace().next() {
                    Some("MinFilter" | "MagFilter") => *sharp = value.starts_with("Nearest"),
                    Some("WrapMode") => *repeat = value == "Repeat",
                    _ => {}
                }
            }
            continue;
        }
        let name = value.strip_prefix("file://").unwrap_or(value);
        let name = name.strip_prefix("./").unwrap_or(name);
        let kind = Path::new(name).extension().unwrap_or_default().to_ascii_lowercase();
        let source = match value {
            "audio" => Source::Sound,
            "self" => Source::Myself,
            // A downloaded shader has no business reading elsewhere on the disk or the network.
            _ if name.contains(['/', '\\', ':']) => {
                return refuse(format!(
                    "line {line}: a helper file has to be in the same folder as the shader"
                ));
            }
            _ if kind != "glsl" && kind != "frag" => {
                return refuse(format!(
                    "line {line}: \"{value}\" is not supported; a channel can be \"audio\" or a \
                     helper shader"
                ));
            }
            _ => Source::Helper(name.into()),
        };
        *channel = Some(NamedChannel { source, sharp: false, repeat: false });
    }
    Ok(channels)
}

/// The source without its comments. Lines stay in place, for the line numbers in messages.
fn without_comments(source: &str) -> String {
    let (mut code, mut rest) = (String::with_capacity(source.len()), source);
    while let Some(start) = rest.find(['/', '"']) {
        code.push_str(&rest[..start]);
        rest = &rest[start..];
        let is_comment = rest.starts_with("//") || rest.starts_with("/*");
        let length = if rest.starts_with("//") {
            rest.find('\n')
        } else if is_comment {
            rest[2..].find("*/").map(|end| end + 4)
        } else if rest.starts_with('"') {
            // The name in `#iChannel0 "file://water.glsl"` is not a comment.
            rest[1..].find(['"', '\n']).map(|end| end + 2)
        } else {
            Some(1)
        };
        let (part, after) = rest.split_at(length.unwrap_or(rest.len()));
        if is_comment {
            code.push(' ');
            code.extend(part.chars().filter(|c| *c == '\n'));
        } else {
            code.push_str(part);
        }
        rest = after;
    }
    code + rest
}

/// VS Code's Shader Toy extension and some wallpaper apps define a slider with
/// `#iUniform float speed = 0.5 in { 0.0, 1.0 }`. There are no sliders here, so such a value
/// always keeps its default. `#iChannel` lines have been read already, and `PRELUDE` sets the
/// version. Lines stay in place, for the line numbers in messages.
fn plain_glsl(code: &str) -> String {
    let mut plain = String::with_capacity(code.len());
    let vec3 = |text: &str| {
        text.strip_prefix("color3").map_or(text.to_string(), |rest| format!("vec3{rest}"))
    };
    for line in code.lines() {
        let start = line.trim_start();
        if let Some(slider) = start.strip_prefix("#iUniform") {
            if let Some((kind_and_name, rest)) = slider.split_once('=') {
                let value = [" in ", " in{", " step "]
                    .iter()
                    .fold(rest, |value, end| value.split(end).next().unwrap_or(value));
                let value = value.trim().trim_end_matches(';');
                let _ = write!(plain, "const {} = {};", vec3(kind_and_name.trim()), vec3(value));
            } else {
                plain.push_str(line);
            }
        } else if !start.starts_with("#iChannel") && !start.starts_with("#version") {
            plain.push_str(line);
        }
        plain.push('\n');
    }
    plain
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

/// naga writes some mistakes in the names of its own code, such as `found Identifier("speed")`.
fn in_plain_words(problem: &glsl::ErrorKind) -> String {
    match problem {
        glsl::ErrorKind::InvalidToken(TokenValue::Identifier(name), _) if name == "sampler2D" => {
            "a function cannot take a sampler2D here; read the iChannel inside the function".into()
        }
        glsl::ErrorKind::InvalidToken(TokenValue::Identifier(name), _) => {
            format!("`{name}` does not belong here")
        }
        glsl::ErrorKind::InvalidToken(found, _) => format!("{found:?} does not belong here"),
        glsl::ErrorKind::EndOfFile => "the file ends too early; is a } missing?".into(),
        glsl::ErrorKind::PreprocessorError(problem) => {
            format!("a line that starts with # is wrong ({problem:?})")
        }
        other => other.to_string(),
    }
}

/// Turns the GLSL file into WGSL, or says what is wrong with it.
fn translate(source: &str, is_main: bool) -> Result<String> {
    let code = without_comments(source);
    if !code.contains("mainImage") {
        return refuse("this is not a Shadertoy-style shader: it has no mainImage function");
    }
    let named = named_channels(source)?;
    for (slot, channel) in named.iter().enumerate() {
        let name = format!("iChannel{slot}");
        if channel.is_none() && code.replace(&format!("#{name}"), "").contains(&name) {
            return refuse(format!(
                "this shader reads {name}, but the file does not say what that is; for sound, add \
                 the line #{name} \"audio\""
            ));
        }
    }
    let (extra, main) = if is_main { (MAIN_PRELUDE, MAIN) } else { ("", HELPER_MAIN) };
    let full = format!("{PRELUDE}{extra}{}\n{main}", plain_glsl(&code));
    let before = (PRELUDE.lines().count() + extra.lines().count()) as u32;
    // Describes a mistake by its place in the user's file.
    let mistake = |message: String, line: Option<u32>| {
        let mut text = String::new();
        let line = line.and_then(|line| line.checked_sub(before));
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
                mistake(in_plain_words(&first.kind), line)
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
        translate(source, true).expect_err("should be refused").to_string()
    }

    #[test]
    fn shadertoy_code_is_translated() {
        translate(PLAIN, true).expect("a plain shader");
        translate(&format!("// uses no iChannel0\n{PLAIN}"), true).expect("a comment changes nothing");
    }

    #[test]
    fn function_arguments_are_pinned() {
        let source = "float hash(vec2 p, float q) { p *= q; return fract(p.x * p.y); }\n".to_string()
            + &PLAIN.replace("0.5 +", "hash(uv + 1.0, 2.0) +");
        let wgsl = translate(&source, true).expect("a shader with a function");
        assert!(wgsl.contains("= rw_exact_xy(p);"), "{wgsl}");
        assert!(wgsl.contains("= rw_exact_x(q);"), "{wgsl}");
        naga::front::wgsl::parse_str(&wgsl).expect("still valid");
    }

    #[test]
    fn sliders_keep_their_default() {
        let sliders = "#iUniform float speed = 0.5 in { 0.0, 1.0 } step 0.1
#iUniform color3 my_color3 = color3(1.0, 0.5, 0.0); // warm
float a = 1.0;
";
        assert_eq!(
            plain_glsl(&without_comments(sliders)),
            "const float speed = 0.5;\nconst vec3 my_color3 = vec3(1.0, 0.5, 0.0);\nfloat a = 1.0;\n"
        );
        let used = PLAIN.replace("0.5 +", "speed * my_color3.x +");
        translate(&format!("{sliders}{used}"), true).expect("sliders work as constants");
    }

    #[test]
    fn what_browsers_accept_is_accepted() {
        translate(&format!("#version 300 es\nfloat f() {{ return 1.0; }};\n{PLAIN}"), true)
            .expect("a version line and a ; after a function");
        let slope = PLAIN.replace("0.5 +", "dFdy(at.y) + dFdyFine(at.y) +");
        translate(&slope, true).expect("the difference between two rows");
        translate(&slope, false).expect("also in a helper");
    }

    #[test]
    fn comments_are_skipped_and_lines_stay_in_place() {
        let source = "a /* b\n\"c\" */ d // e\n#iChannel0 \"file://f.glsl\"\ng / h";
        assert_eq!(without_comments(source), "a  \n d  \n#iChannel0 \"file://f.glsl\"\ng / h");
        let commented = format!("/*\n#iChannel0 \"file://noise.png\"\n*/\n{PLAIN}");
        translate(&commented, true).expect("a commented channel does not count");
        let broken = commented.replace("at / iResolution.xy", "at / nothing.xy");
        assert!(problem(&broken).contains("line 5: "), "{}", problem(&broken));
    }

    #[test]
    fn mistakes_name_the_line_in_the_users_file() {
        let broken = PLAIN.replace("at / iResolution.xy", "at / nothing.xy");
        assert!(problem(&broken).contains("line 2: "), "{}", problem(&broken));
        assert!(problem("void main() {}").contains("mainImage"));
        assert!(problem(&PLAIN.replace("iTime", "texture(iChannel0, uv).x")).contains("iChannel0"));
    }

    /// Writes the files into a folder of their own and loads the first one.
    fn load_files(folder: &str, files: &[(&str, &str)]) -> Result<Vec<Pass>> {
        let folder = std::env::temp_dir().join(format!("rw-shader-{}-{folder}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        for (name, source) in files {
            std::fs::write(folder.join(name), source).unwrap();
        }
        let passes = load(&folder.join(files[0].0));
        let _ = std::fs::remove_dir_all(&folder);
        passes
    }

    /// A shader that adds up its channels, which `lines` names.
    fn reader(lines: &str, channels: &[usize]) -> String {
        let reads: String = channels
            .iter()
            .map(|n| format!("color += texelFetch(iChannel{n}, ivec2(at), 0) + texture(iChannel{n}, at);\n"))
            .collect();
        format!("{lines}\nvoid mainImage(out vec4 color, in vec2 at) {{ color = vec4(0.0);\n{reads}}}")
    }

    fn inputs(pass: &Pass) -> Vec<Input> {
        pass.channels.iter().flatten().map(|channel| channel.input).collect()
    }

    #[test]
    fn helpers_are_drawn_before_the_shader_that_reads_them() {
        let main = reader("#iChannel0 \"file://water.glsl\"\n#iChannel1 \"audio\"", &[0, 1]);
        let water = reader("#iChannel0 \"self\"\n#iChannel1 \"file://b.frag\"", &[0, 1]);
        // b reads water in turn, so it gets the water of the previous frame.
        let b = reader("#iChannel2 \"file://./Water.glsl\"", &[2]);
        let files = [("a.glsl", &*main), ("water.glsl", &*water), ("b.frag", &*b)];
        let passes = load_files("order", &files).expect("a shader with helpers");
        assert_eq!(passes.len(), 3);
        assert_eq!(inputs(&passes[0]), [Input::Pass(1)], "b.frag");
        assert_eq!(inputs(&passes[1]), [Input::Pass(1), Input::Pass(0)], "water.glsl");
        assert_eq!(inputs(&passes[2]), [Input::Pass(1), Input::Sound], "a.glsl");
    }

    #[test]
    fn problems_with_channels_are_explained() {
        let refused = |line: &str| {
            let error = load_files("refused", &[("a.glsl", &reader(line, &[0]))]);
            error.expect_err("should be refused").to_string()
        };
        assert!(refused("#iChannel0 \"file://gone.glsl\"").contains("gone.glsl is missing"));
        assert!(refused("#iChannel0 \"file://../a.glsl\"").contains("same folder"));
        assert!(refused("#iChannel0 \"file:////server/a.glsl\"").contains("same folder"));
        assert!(refused("#iChannel0 \"file://C:a.glsl\"").contains("same folder"));
        assert!(refused("\n#iChannel0 \"file://noise.png\"").contains("line 2: \"file://noise.png\""));
        assert!(refused("#iChannel0 \"self\"").contains("helper"));
        assert!(refused("#iChannel7 \"audio\"").contains("line 1: "));
        let files = [("a.glsl", &*reader("#iChannel0 \"file://b.glsl\"", &[0])), ("b.glsl", "\nbroken")];
        let error = load_files("broken", &files).expect_err("a broken helper").to_string();
        assert!(error.contains("b.glsl, "), "{error}");
    }

    #[test]
    fn channel_options_are_read() {
        let named = named_channels(
            "#iChannel1 \"audio\"\n#iChannel1::MagFilter \"Nearest\"\n#iChannel1::WrapMode \"Repeat\"",
        )
        .unwrap();
        let expected = NamedChannel { source: Source::Sound, sharp: true, repeat: true };
        assert_eq!(named, [None, Some(expected), None, None]);
    }
}
