//! Scene wallpaper session: one wgpu swapchain per scene output host window,
//! rendered by frame-rust's `frame-render` crate (vendor/frame-rust/render,
//! MIT OR Apache-2.0). Cursor scripts, audio-reactive shaders, media
//! listeners, scene sound layers and user property overrides ride the
//! frame-rust APIs directly.

use std::cell::Cell;
use std::collections::BTreeMap;
use std::num::NonZeroIsize;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{Duration, Instant, SystemTime};

use frame_audio::{SceneSoundPlayer, SmtcMediaMonitor, WasapiLoopbackCapture};
use frame_render::{
    GpuContext, GpuContextConfig, RenderError, SceneAssetSource, SceneMonitorSurface, SceneQualityConfig,
    SceneRenderer, ShaderWallpaper,
};
use litewall_core::config::{is_shader_path, Config};
use litewall_core::{Error, Result};
use raw_window_handle::{
    DisplayHandle, HandleError, HasDisplayHandle, HasWindowHandle, RawDisplayHandle,
    RawWindowHandle, Win32WindowHandle, WindowHandle, WindowsDisplayHandle,
};

use crate::controller::Target;

/// The engine's DesktopHost HWND, in the shape `frame-render` wants.
struct HostWindow(NonZeroIsize);

impl HasWindowHandle for HostWindow {
    fn window_handle(&self) -> std::result::Result<WindowHandle<'_>, HandleError> {
        Ok(unsafe {
            WindowHandle::borrow_raw(RawWindowHandle::Win32(Win32WindowHandle::new(self.0)))
        })
    }
}

impl HasDisplayHandle for HostWindow {
    fn display_handle(&self) -> std::result::Result<DisplayHandle<'_>, HandleError> {
        Ok(unsafe {
            DisplayHandle::borrow_raw(RawDisplayHandle::Windows(WindowsDisplayHandle::new()))
        })
    }
}

struct SurfaceSlot {
    surface: SceneMonitorSurface,
    renderer: usize,
    /// Monitor rectangle in virtual desktop pixels (left, top, right, bottom).
    bounds: (i32, i32, i32, i32),
    /// Hidden behind other windows: nothing is painted on it.
    covered: bool,
}

/// True when the window under `(x, y)` is the desktop shell or one of our own
/// wallpaper host windows (the scene cursor scripts only react over the
/// desktop, not while another app's window covers it).
fn over_desktop(x: i32, y: i32) -> bool {
    use windows::Win32::Foundation::POINT;
    use windows::Win32::UI::WindowsAndMessaging::{GetClassNameW, WindowFromPoint};
    let hwnd = unsafe { WindowFromPoint(POINT { x, y }) };
    if hwnd.0.is_null() {
        return false;
    }
    let mut buffer = [0u16; 128];
    let length = unsafe { GetClassNameW(hwnd, &mut buffer) };
    if length <= 0 {
        return false;
    }
    let class = String::from_utf16_lossy(&buffer[..length as usize]);
    matches!(
        class.as_str(),
        "WorkerW"
            | "Progman"
            | "SysListView32"
            | "SHELLDLL_DefView"
            | "QuietWallProductionHost"
    )
}

/// What paints a monitor: a Wallpaper Engine scene or a single shader file.
enum Painter {
    Scene(Box<SceneRenderer>),
    Shader(ShaderWallpaper),
}

impl Painter {
    fn is_static(&self) -> bool {
        match self {
            Self::Scene(scene) => scene.is_strictly_static(),
            Self::Shader(shader) => shader.is_static(),
        }
    }

    fn needs_cursor_tracking(&self) -> bool {
        match self {
            Self::Scene(scene) => scene.needs_cursor_tracking(),
            Self::Shader(shader) => shader.uses_mouse(),
        }
    }

    fn uses_audio(&self) -> bool {
        match self {
            Self::Scene(scene) => scene.uses_audio(),
            Self::Shader(shader) => shader.uses_sound(),
        }
    }
}

fn scenes(painters: &[Painter]) -> impl Iterator<Item = &SceneRenderer> {
    painters.iter().filter_map(|painter| match painter {
        Painter::Scene(scene) => Some(&**scene),
        Painter::Shader(_) => None,
    })
}

fn sound_specs(painters: &mut [Painter]) -> Vec<Vec<frame_audio::SoundLayerSpec>> {
    painters
        .iter_mut()
        .filter_map(|painter| match painter {
            Painter::Scene(scene) => Some(scene.take_sound_specs()),
            Painter::Shader(_) => None,
        })
        .filter(|specs| !specs.is_empty())
        .collect()
}

pub(crate) fn shader_error(error: RenderError) -> Error {
    Error::new(match error {
        RenderError::ShaderCompile(problem) => format!("Shader: {problem}"),
        other => format!("Shader: {other}"),
    })
}

/// Refuses a shader file that cannot be shown, before the current wallpaper is touched. A
/// downloaded file may crash the translation, fill the memory or hang the graphics card, so it is
/// first drawn small in a process of its own.
pub(crate) fn check_shader(path: &std::path::Path) -> Result<()> {
    /// The files of shaders that work, as they were then.
    static WORKING: Mutex<Vec<Vec<(PathBuf, SystemTime)>>> = Mutex::new(Vec::new());
    if !is_shader_path(&path.to_string_lossy()) {
        return Ok(());
    }
    let stamp = |file: PathBuf| {
        let changed = file.metadata().and_then(|about| about.modified());
        (file, changed.unwrap_or(SystemTime::UNIX_EPOCH))
    };
    let files: Vec<_> = ShaderWallpaper::files(path).into_iter().map(stamp).collect();
    if WORKING.lock().unwrap().contains(&files) {
        return Ok(());
    }
    let tried = std::env::current_exe().and_then(|engine| {
        litewall_win::process::run_limited(
            std::process::Command::new(engine).arg("--shader-preview").arg(path),
            Duration::from_secs(10),
            2 << 30,
        )
    });
    match tried {
        Ok((status, _)) if status.success() => {
            let mut working = WORKING.lock().unwrap();
            // An edited shader replaces its old self.
            working.retain(|known| known[0].0 != files[0].0);
            working.push(files);
            Ok(())
        }
        Ok((status, text)) => Err(Error::new(match text.lines().last() {
            // The engine's own words, see `main`.
            Some(line) if status.code() == Some(2) => line.trim_start_matches("RustyWallpaper: "),
            _ => "Shader: it is too complex for the engine",
        })),
        Err(error) if error.kind() == std::io::ErrorKind::TimedOut => {
            Err(Error::new("Shader: it takes too long to draw"))
        }
        Err(error) => Err(Error::new(format!("Shader: it could not be tried out: {error}"))),
    }
}

/// Shadertoy's `iDate`: year, month (from 0), day, seconds since midnight.
fn shader_date() -> [f32; 4] {
    let now = unsafe { windows::Win32::System::SystemInformation::GetLocalTime() };
    let seconds = f32::from(now.wHour) * 3600.0
        + f32::from(now.wMinute) * 60.0
        + f32::from(now.wSecond)
        + f32::from(now.wMilliseconds) / 1000.0;
    [f32::from(now.wYear), f32::from(now.wMonth) - 1.0, f32::from(now.wDay), seconds]
}

/// Field order matters: surfaces and renderers drop before the GPU context.
pub(crate) struct SceneSession {
    surfaces: Vec<SurfaceSlot>,
    renderers: Vec<Painter>,
    sound: Option<SceneSoundPlayer>,
    audio: Option<WasapiLoopbackCapture>,
    media: Option<SmtcMediaMonitor>,
    gpu: GpuContext,
    format: wgpu::TextureFormat,
    paths: Vec<PathBuf>,
    viewport: (u32, u32),
    overrides: BTreeMap<String, serde_json::Value>,
    media_rev: u64,
    period: Duration,
    /// Seconds shown so far. An `f32` would stand still after a week.
    elapsed: f64,
    last_frame: Instant,
    /// When the next frame is due. Advances by whole periods, so a late wake-up does not
    /// lower the frame rate.
    next_due: Instant,
    /// Nothing runs: the policy paused the session or every monitor is covered.
    paused: bool,
    policy_paused: bool,
    muted: bool,
    volume: f32,
    /// Cursor position: (surface index, normalized x, normalized y).
    cursor: Option<(usize, f32, f32)>,
    cursor_over_desktop: bool,
    button_down: bool,
    /// A strictly static scene (no scripts, animations, cursor or audio reactivity;
    /// `SceneRenderer::is_strictly_static`) has been painted and the session is now
    /// parked: it presents nothing until something it shows changes.
    still_painted: bool,
    /// Frames `present()` has advanced. Counts a paint that settles straight
    /// back into the park so the runtime can refresh coverage once after it.
    paints: Cell<u64>,
}

/// How often a parked still scene wakes to look for a change (cursor, settings,
/// monitor) against the frame period: the same half second frame-tools' runner
/// waits between events when it parks.
const STILL_POLL: Duration = Duration::from_millis(500);

/// What the runtime's coverage classifier should do on this pass while a
/// still scene may be parked. A frame already on screen cannot be paused or
/// repainted by other windows, so while the scene stays parked the classifier
/// and its deadlines rest; each paint or unpark earns one fresh look.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum SceneRestStep {
    /// The scene is not parked: coverage runs as usual.
    Run,
    /// The scene painted or left the park: invalidate and look at the windows once.
    LookAgain,
    /// The scene is parked and has not painted: stop the classifier and its deadlines.
    Rest,
}

/// Remembers whether coverage is resting with the parked scene and which paint it saw.
#[derive(Debug, Default)]
pub(crate) struct SceneRest {
    resting: bool,
    paints: u64,
}

impl SceneRest {
    pub(crate) fn resting(&self) -> bool {
        self.resting
    }

    /// Forgets the parked state (a scene session was dropped or replaced).
    pub(crate) fn reset(&mut self) {
        self.resting = false;
        self.paints = 0;
    }

    pub(crate) fn step(&mut self, parked: bool, paints: u64) -> SceneRestStep {
        if !parked {
            let waking = self.resting;
            self.resting = false;
            self.paints = paints;
            return if waking { SceneRestStep::LookAgain } else { SceneRestStep::Run };
        }
        if paints != self.paints {
            let waking = self.resting;
            self.paints = paints;
            self.resting = false;
            return if waking { SceneRestStep::LookAgain } else { SceneRestStep::Run };
        }
        if !self.resting {
            self.resting = true;
            return SceneRestStep::Rest;
        }
        SceneRestStep::Rest
    }
}

/// The frame after the one due at `due` and painted at `now`: one period later, or a period
/// from `now` when painting fell a whole period behind (a pause, a stall, a parked scene).
fn next_due(due: Instant, now: Instant, period: Duration) -> Instant {
    let next = due + period;
    if next > now {
        next
    } else {
        now + period
    }
}

/// Indices of the surfaces one renderer paints this frame: its visible monitors only, the
/// monitor holding the cursor first when that monitor is visible, then the rest in order.
/// Empty when every monitor of the renderer is covered.
fn visible_outputs<'a>(
    count: usize,
    cursor: Option<usize>,
    renderer: usize,
    renderer_of: impl Fn(usize) -> usize + 'a,
    covered: impl Fn(usize) -> bool + 'a,
) -> impl Iterator<Item = usize> + 'a {
    let visible =
        move |index: usize| index < count && renderer_of(index) == renderer && !covered(index);
    let lead = cursor.filter(|index| *index < count && visible(*index));
    lead.into_iter()
        .chain((0..count).filter(move |index| Some(*index) != lead && visible(*index)))
}

fn build_renderer(
    gpu: &GpuContext,
    path: &std::path::Path,
    format: wgpu::TextureFormat,
    viewport: (u32, u32),
    overrides: &BTreeMap<String, serde_json::Value>,
) -> Result<Painter> {
    if is_shader_path(&path.to_string_lossy()) {
        // The file may have changed since it was chosen.
        check_shader(path)?;
        return ShaderWallpaper::load(gpu, path, format)
            .map(Painter::Shader)
            .map_err(shader_error);
    }
    let assets = SceneAssetSource::open(path, None)
        .map_err(|e| Error::new(format!("scene wallpaper: {e}")))?
        .with_user_property_overrides(overrides.clone());
    SceneRenderer::load_for_viewport_with_quality(
        gpu,
        &assets,
        format,
        Some(viewport),
        SceneQualityConfig::default(),
    )
    .map(|scene| Painter::Scene(Box::new(scene)))
    .map_err(|e| Error::new(format!("scene wallpaper: {e}")))
}

impl SceneSession {
    pub(crate) fn start(config: &Config, targets: &[Target]) -> Result<Self> {
        let fps = if config.settings.fps_cap > 0 {
            config.settings.fps_cap
        } else {
            30
        };
        let scene_targets: Vec<&Target> = targets
            .iter()
            .filter(|t| t.dynamic && t.kind == "scene")
            .collect();
        let Some(first) = scene_targets.first().copied() else {
            return Err(Error::new("scene wallpaper: no output host"));
        };
        let window_of = |target: &Target| -> Result<HostWindow> {
            NonZeroIsize::new(target.host.window().0 as isize)
                .map(HostWindow)
                .ok_or_else(|| Error::new("scene wallpaper: output host window is missing"))
        };
        let size_of = |target: &Target| -> (u32, u32) {
            let bounds = target.mapping.bounds;
            (
                (bounds.right - bounds.left).max(1) as u32,
                (bounds.bottom - bounds.top).max(1) as u32,
            )
        };
        let bounds_of = |target: &Target| -> (i32, i32, i32, i32) {
            let bounds = target.mapping.bounds;
            (bounds.left, bounds.top, bounds.right, bounds.bottom)
        };
        let gpu_config = GpuContextConfig::default();
        let instance = GpuContext::create_instance(gpu_config);
        let first_window = window_of(first)?;
        let first_surface =
            unsafe { GpuContext::create_surface_for_window(&instance, &first_window) }
                .map_err(|e| Error::new(format!("scene wallpaper: {e}")))?;
        let mut surface_handles = Vec::new();
        for target in scene_targets.iter().skip(1) {
            let window = window_of(target)?;
            let surface = unsafe { GpuContext::create_surface_for_window(&instance, &window) }
                .map_err(|e| Error::new(format!("scene wallpaper: {e}")))?;
            surface_handles.push((surface, size_of(target)));
        }
        // All surfaces are created from the same instance before the GPU
        // context takes ownership of it.
        let gpu = GpuContext::new(instance, Some(&first_surface), gpu_config)
            .map_err(|e| Error::new(format!("scene wallpaper: {e}")))?;
        let (first_w, first_h) = size_of(first);
        let first_monitor = SceneMonitorSurface::new(&gpu, first_surface, first_w, first_h)
            .map_err(|e| Error::new(format!("scene wallpaper: {e}")))?;
        let format = first_monitor.format();
        let mut pending = Vec::new();
        let mut max_w = first_w;
        let mut max_h = first_h;
        for (surface, (w, h)) in surface_handles {
            max_w = max_w.max(w);
            max_h = max_h.max(h);
            pending.push((surface, w, h));
        }
        let mut paths: Vec<PathBuf> = Vec::new();
        for target in &scene_targets {
            let path = PathBuf::from(&target.assignment.path);
            if !paths.contains(&path) {
                paths.push(path);
            }
        }
        let index_of = |path: &str| -> usize {
            let path = PathBuf::from(path);
            paths.iter().position(|q| q == &path).unwrap_or(0)
        };
        let mut renderers = Vec::new();
        for path in &paths {
            let renderer = build_renderer(&gpu, path, format, (max_w, max_h), &BTreeMap::new())?;
            if let Painter::Shader(shader) = &renderer {
                for target in scene_targets.iter().filter(|t| path == Path::new(&t.assignment.path)) {
                    let (width, height) = size_of(target);
                    shader.prepare(&gpu, width, height).map_err(shader_error)?;
                }
            }
            renderers.push(renderer);
        }
        let mut surfaces = vec![SurfaceSlot {
            surface: first_monitor,
            renderer: index_of(&first.assignment.path),
            bounds: bounds_of(first),
            covered: false,
        }];
        for (index, (surface, w, h)) in pending.into_iter().enumerate() {
            let monitor = SceneMonitorSurface::new(&gpu, surface, w, h)
                .map_err(|e| Error::new(format!("scene wallpaper: {e}")))?;
            surfaces.push(SurfaceSlot {
                surface: monitor,
                renderer: index_of(&scene_targets[index + 1].assignment.path),
                bounds: bounds_of(scene_targets[index + 1]),
                covered: false,
            });
        }
        let volume = (config.settings.audio.volume as f32 / 100.0).clamp(0.0, 1.0);
        let muted = config.settings.audio.muted;
        let uses_audio = renderers.iter().any(Painter::uses_audio);
        let uses_media = scenes(&renderers).any(SceneRenderer::uses_media);
        let mut sound = None;
        for specs in sound_specs(&mut renderers) {
            sound = Some(SceneSoundPlayer::start(specs, volume, muted));
        }
        let audio = uses_audio.then(WasapiLoopbackCapture::start);
        let media = uses_media.then(SmtcMediaMonitor::start);
        let mut session = Self {
            surfaces,
            renderers,
            sound,
            audio,
            media,
            gpu,
            format,
            paths,
            viewport: (max_w, max_h),
            overrides: BTreeMap::new(),
            media_rev: 0,
            period: Duration::from_micros(1_000_000 / u64::from(fps.max(1))),
            elapsed: 0.0,
            last_frame: Instant::now(),
            next_due: Instant::now(),
            paused: false,
            policy_paused: false,
            muted,
            volume,
            cursor: None,
            cursor_over_desktop: false,
            button_down: false,
            still_painted: false,
            paints: Cell::new(0),
        };
        // Paint the first frame now so the scene is on screen before the next tick.
        session.present();
        session.settle_if_still();
        // Loading leaves QuickJS garbage and the pages it touched behind; drop the garbage
        // and hand the pages back now, as frame-tools does after its load, instead of
        // carrying them until the engine's next idle trim.
        for renderer in scenes(&session.renderers) {
            renderer.run_script_gc();
        }
        litewall_win::process::trim_working_set();
        Ok(session)
    }

    /// All renderers of this session show the same frame forever unless their
    /// window or settings change (`SceneRenderer::is_strictly_static`).
    fn strictly_static(&self) -> bool {
        self.renderers.iter().all(Painter::is_static)
    }

    /// After a paint of a strictly static scene: let the GPU finish, hand the
    /// pages back and park the session. A still wallpaper then costs what a
    /// still picture does, as frame-rust's own runner does after its first frame.
    fn settle_if_still(&mut self) {
        if self.strictly_static() {
            self.gpu.wait_idle();
            litewall_win::process::trim_working_set();
            self.still_painted = true;
        }
    }

    /// Paints every visible monitor. Each renderer advances once, on the visible monitor that
    /// holds the cursor (its scripts read the cursor there), and its other visible monitors
    /// show that same frame. Covered monitors stay untouched; a renderer with no visible
    /// monitor does not advance at all.
    fn present(&self) {
        self.paints.set(self.paints.get().wrapping_add(1));
        let cursor_on = |index: usize| {
            self.cursor
                .and_then(|(at, x, y)| (at == index).then_some((x, y)))
        };
        for (renderer_index, renderer) in self.renderers.iter().enumerate() {
            let mut order = visible_outputs(
                self.surfaces.len(),
                self.cursor.map(|(index, ..)| index),
                renderer_index,
                |index| self.surfaces[index].renderer,
                |index| self.surfaces[index].covered,
            )
            .peekable();
            if order.peek().is_none() {
                continue;
            }
            let outputs = order.map(|index| (&self.surfaces[index].surface, cursor_on(index)));
            match renderer {
                Painter::Scene(scene) => {
                    SceneMonitorSurface::render_scene_frame(&self.gpu, scene, self.elapsed as f32, outputs);
                }
                Painter::Shader(shader) => {
                    shader.advance(self.elapsed, shader_date());
                    shader.set_pressed(self.button_down && self.cursor_over_desktop);
                    SceneMonitorSurface::render_shader_frame(&self.gpu, shader, outputs);
                }
            }
        }
    }

    /// Rebuilds the renderers with new `project.json` user property overrides
    /// (frame-render reads user properties at load time).
    pub(crate) fn apply_user_properties(&mut self, props: BTreeMap<String, serde_json::Value>) {
        self.overrides = props;
        for index in 0..self.paths.len() {
            if matches!(self.renderers[index], Painter::Shader(_)) {
                continue;
            }
            let path = self.paths[index].clone();
            if let Ok(renderer) = build_renderer(
                &self.gpu,
                &path,
                self.format,
                self.viewport,
                &self.overrides,
            ) {
                self.renderers[index] = renderer;
            }
        }
        // A rebuilt renderer may carry new sound layers; the old player holds
        // decoded tracks from the old ones, so it is replaced whole.
        let mut sound = None;
        for specs in sound_specs(&mut self.renderers) {
            sound = Some(SceneSoundPlayer::start(
                specs,
                self.volume,
                self.muted || self.paused,
            ));
        }
        self.sound = sound;
        if self.audio.is_none() && self.renderers.iter().any(Painter::uses_audio) {
            self.audio = Some(WasapiLoopbackCapture::start());
        }
        if self.media.is_none() && scenes(&self.renderers).any(SceneRenderer::uses_media) {
            self.media = Some(SmtcMediaMonitor::start());
            self.media_rev = 0;
        }
        self.present();
        self.still_painted = false;
        self.settle_if_still();
    }

    pub(crate) fn set_paused(&mut self, paused: bool) {
        self.policy_paused = paused;
        self.apply_pause();
    }

    /// Tells which monitors are hidden behind other windows, in the order of the session's
    /// targets. Hidden monitors are not painted; when all are hidden the session pauses.
    pub(crate) fn set_covered(&mut self, covered: impl Iterator<Item = bool>) {
        let mut changed = false;
        for (slot, covered) in self.surfaces.iter_mut().zip(covered) {
            changed |= slot.covered != covered;
            slot.covered = covered;
        }
        if changed {
            // A still scene may have changed while this monitor was hidden.
            self.still_painted = false;
            self.apply_pause();
        }
    }

    fn apply_pause(&mut self) {
        let paused = self.policy_paused || self.surfaces.iter().all(|slot| slot.covered);
        if paused != self.paused {
            self.last_frame = Instant::now();
            // a resume paints again, also for a still scene that was parked
            self.still_painted = false;
            if paused {
                // A paused scene should cost only the frame it leaves on screen: hand back
                // the script heap and the pages the load touched, as frame-tools does on pause.
                for renderer in scenes(&self.renderers) {
                    renderer.run_script_gc();
                }
                self.gpu.wait_idle();
                litewall_win::process::trim_working_set();
            }
        }
        self.paused = paused;
        if let Some(sound) = &mut self.sound {
            sound.set_paused(paused || self.muted);
        }
        if let Some(audio) = &self.audio {
            audio.set_paused(paused);
        }
    }

    pub(crate) fn set_muted(&mut self, muted: bool, volume: i32) {
        self.muted = muted;
        self.volume = (volume as f32 / 100.0).clamp(0.0, 1.0);
        if let Some(sound) = &mut self.sound {
            sound.set_master_volume(if muted { 0.0 } else { self.volume });
            sound.set_paused(self.paused || muted);
        }
    }

    /// The still scene sits parked: nothing is painted until something it shows changes.
    pub(crate) fn parked(&self) -> bool {
        self.still_painted && !self.paused
    }

    /// Frames `present()` has advanced so far (also counts a paint that re-parks).
    pub(crate) fn paints(&self) -> u64 {
        self.paints.get()
    }

    pub(crate) fn next_frame_due(&self) -> Option<Instant> {
        if self.paused {
            return None;
        }
        // A parked still scene has no frame to paint: it only wakes now and then to look for a
        // change (a moved cursor, a rebuilt renderer, a monitor), so a still wallpaper costs
        // what a still picture does, as frame-rust's own runner does.
        if self.still_painted {
            return Some(self.last_frame + STILL_POLL);
        }
        Some(self.next_due)
    }

    /// Samples the cursor and feeds cursor scripts / pointer buttons. Runs at
    /// frame cadence; only does work when a renderer asks for cursor input.
    fn update_cursor(&mut self) {
        let track = self.renderers.iter().any(Painter::needs_cursor_tracking);
        let buttons = scenes(&self.renderers).any(SceneRenderer::needs_pointer_buttons);
        if !track && !buttons {
            return;
        }
        let Some((x, y, down)) = litewall_win::widget_providers::cursor_and_primary_button()
        else {
            return;
        };
        let desktop = over_desktop(x, y);
        let (x, y) = litewall_win::dpi::cursor_in_pixels().unwrap_or((x, y));
        let hit = self.surfaces.iter().position(|slot| {
            let (left, top, right, bottom) = slot.bounds;
            x >= left && x < right && y >= top && y < bottom
        });
        let normalized = hit.map(|index| {
            let (left, top, right, bottom) = self.surfaces[index].bounds;
            let nx = ((x - left) as f32 / (right - left).max(1) as f32).clamp(0.0, 1.0);
            let ny = ((y - top) as f32 / (bottom - top).max(1) as f32).clamp(0.0, 1.0);
            (index, nx, ny)
        });
        let moved = match (self.cursor, normalized) {
            (Some((a, ax, ay)), Some((b, bx, by))) => {
                a != b || (ax - bx).abs() > 1e-4 || (ay - by).abs() > 1e-4
            }
            (None, None) => false,
            _ => true,
        };
        let was_down = self.button_down;
        self.button_down = down;
        self.cursor = normalized;
        self.cursor_over_desktop = desktop;
        let Some((index, nx, ny)) = normalized else {
            if buttons && was_down && !down {
                for renderer in scenes(&self.renderers) {
                    renderer.set_pointer_buttons(false, false);
                }
            }
            return;
        };
        let Painter::Scene(renderer) = &self.renderers[self.surfaces[index].renderer] else {
            return;
        };
        if buttons {
            let pressed = down && !was_down;
            renderer.set_pointer_buttons(down && desktop, pressed && desktop);
            if desktop {
                if pressed {
                    renderer.dispatch_cursor_down(nx, ny);
                }
                if was_down && !down {
                    renderer.dispatch_cursor_up(nx, ny);
                }
                if moved {
                    renderer.dispatch_cursor_move(nx, ny);
                }
            }
        } else if track && desktop && moved {
            renderer.dispatch_cursor_move(nx, ny);
        }
    }

    /// The graphics card was reset, by a driver update or a wallpaper that is too heavy. Nothing
    /// this session draws arrives any more.
    pub(crate) fn is_lost(&self) -> bool {
        self.gpu.is_device_lost()
    }

    pub(crate) fn tick(&mut self, now: Instant) {
        if self.paused {
            return;
        }
        let dt = now
            .saturating_duration_since(self.last_frame)
            .as_secs_f64()
            .min(0.25);
        self.last_frame = now;
        self.next_due = next_due(self.next_due, now, self.period);
        self.elapsed += dt;
        if let Some(audio) = &self.audio {
            let snapshot = audio.snapshot();
            for renderer in &self.renderers {
                match renderer {
                    Painter::Scene(scene) => scene.set_audio_spectrum(snapshot),
                    Painter::Shader(shader) if shader.uses_sound() => {
                        shader.set_sound(&self.gpu, &snapshot);
                    }
                    Painter::Shader(_) => {}
                }
            }
        }
        if let Some(media) = &self.media {
            if let Some(snapshot) = media.snapshot_if_changed(&mut self.media_rev) {
                for renderer in scenes(&self.renderers) {
                    renderer.dispatch_media(&snapshot);
                }
            }
        }
        let mut triggers = 0usize;
        for renderer in scenes(&self.renderers) {
            for trigger in renderer.take_sound_triggers() {
                triggers += 1;
                if let Some(sound) = &mut self.sound {
                    sound.trigger_layer(&trigger);
                }
            }
        }
        let before = (self.cursor, self.button_down);
        self.update_cursor();
        let inputs_changed = before != (self.cursor, self.button_down);
        if self.still_painted && !inputs_changed && triggers == 0 {
            // Parked still scene: nothing it shows has changed, so nothing is painted. The next
            // look is due STILL_POLL later (`next_frame_due`).
            return;
        }
        self.present();
        self.settle_if_still();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frames_keep_their_rate_after_a_late_wake_up_and_skip_missed_ones() {
        let period = Duration::from_millis(33);
        let due = Instant::now();
        let late = due + Duration::from_millis(14);
        assert_eq!(next_due(due, late, period), due + period);
        let stalled = due + Duration::from_secs(5);
        assert_eq!(next_due(due, stalled, period), stalled + period);
    }

    #[test]
    fn covered_monitors_are_skipped_and_the_cursor_monitor_leads() {
        let renderers = [0, 0, 0];
        let covered = [true, false, false];
        let order = |covered: &[bool], cursor: Option<usize>, renderer: usize| {
            visible_outputs(
                renderers.len(),
                cursor,
                renderer,
                |index| renderers[index],
                |index| covered[index],
            )
            .collect::<Vec<_>>()
        };
        assert_eq!(order(&covered, Some(0), 0), vec![1, 2]);
        assert_eq!(order(&covered, Some(2), 0), vec![2, 1]);
        assert!(order(&[true, true, true], Some(1), 0).is_empty());

        let split = [0, 1, 0];
        let order = |covered: &[bool], cursor: Option<usize>, renderer: usize| {
            visible_outputs(
                split.len(),
                cursor,
                renderer,
                |index| split[index],
                |index| covered[index],
            )
            .collect::<Vec<_>>()
        };
        assert_eq!(order(&[false, false, false], Some(1), 0), vec![0, 2]);
        assert_eq!(order(&[true, false, true], Some(0), 0), Vec::<usize>::new());
        assert_eq!(order(&[true, false, false], Some(0), 0), vec![2]);
        assert_eq!(order(&[false, false, false], Some(1), 1), vec![1]);
    }

    #[test]
    fn coverage_rests_with_a_parked_scene_and_rechecks_on_paint_or_unpark() {
        let mut rest = SceneRest::default();
        // Animated scene: coverage runs as usual.
        assert_eq!(rest.step(false, 4), SceneRestStep::Run);
        // Parks after a paint: one normal pass, then the classifier rests.
        assert_eq!(rest.step(true, 5), SceneRestStep::Run);
        assert_eq!(rest.step(true, 5), SceneRestStep::Rest);
        assert!(rest.resting());
        assert_eq!(rest.step(true, 5), SceneRestStep::Rest);
        // A repaint that re-parks at once earns one look, then rests again.
        assert_eq!(rest.step(true, 6), SceneRestStep::LookAgain);
        assert!(!rest.resting());
        assert_eq!(rest.step(true, 6), SceneRestStep::Rest);
        // Leaving the park wakes the classifier once too.
        assert_eq!(rest.step(false, 7), SceneRestStep::LookAgain);
        assert_eq!(rest.step(false, 7), SceneRestStep::Run);
        // Resetting (a scene session was dropped) forgets the old paint count.
        rest.reset();
        assert_eq!(rest.step(true, 1), SceneRestStep::Run);
        assert_eq!(rest.step(true, 1), SceneRestStep::Rest);
    }
}
