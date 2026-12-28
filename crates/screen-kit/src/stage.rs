//! A headless window for the skins' tests and the gallery (ADR 0048).
//!
//! The stage shows one snapshot in one skin, presses controls by their
//! handles, and tells what was sent, which words were drawn and, where a
//! Vulkan driver is there (Mesa's llvmpipe is enough), how it looks.

use std::borrow::Cow;
use std::cell::RefCell;
use std::collections::BTreeSet;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use gpui_kit::base::Root;
use gpui_kit::test::{ElementSnapshot, TestEventExt, TestQueryExt, TestWindowExt};
use gpui_kit::{
    AnyView, AnyWindowHandle, App, AppContext, Bounds, DevicePixels, ElementId, Entity, Font,
    FontId, FontMetrics, FontRun, GlyphId, HeadlessAppContext, Hsla, IntoElement, LineLayout,
    MissingGlyphSink, MouseButton, ParentElement, Pixels, PlatformTextSystem, Render,
    RenderGlyphParams, Result, SharedString, Size, Styled, Task, TextRenderingMode, Window, div,
    px, size,
};
use image::RgbaImage;
use screen_model::{Tab, UpdateState};
use ssr_types::app::{Intent, Language, Skin, Snapshot, UserError};

use crate::{Backend, FileKind, Link, Scheme, Screen, fonts};

/// The state a stage opens in.
#[derive(Clone, Debug)]
pub struct Scene {
    pub snapshot: Snapshot,
    pub tab: Tab,
    pub scheme: Scheme,
    pub size: (f32, f32),
    /// Device pixels per pixel.
    pub scale: f32,
    /// Windows' text size.
    pub text_scale: f32,
    pub autostart: Option<bool>,
    pub update: UpdateState,
    /// Intents get no answer, so a control stays as it is while sending.
    pub hold: bool,
}

impl Scene {
    pub fn new(snapshot: Snapshot) -> Self {
        Self {
            snapshot,
            tab: Tab::Status,
            scheme: Scheme::Light,
            size: (1280., 800.),
            scale: 1.,
            text_scale: 1.,
            autostart: Some(false),
            update: UpdateState {
                current: "0.15.0".to_owned(),
                ready: None,
            },
            hold: false,
        }
    }

    /// The fixture `name` in `skin`.
    ///
    /// # Panics
    /// When there is no such fixture.
    pub fn fixture(name: &str, language: Language, skin: Skin) -> Self {
        let mut snapshot = screen_fixtures::snapshot(name, language)
            .unwrap_or_else(|| panic!("no fixture named {name}"));
        snapshot.skin = skin;
        Self::new(snapshot)
    }

    pub fn tab(mut self, tab: Tab) -> Self {
        self.tab = tab;
        self
    }

    pub fn dark(mut self) -> Self {
        self.scheme = Scheme::Dark;
        self
    }

    pub fn size(mut self, width: f32, height: f32) -> Self {
        self.size = (width, height);
        self
    }

    pub fn text_scale(mut self, scale: f32) -> Self {
        self.text_scale = scale;
        self
    }

    pub fn hold(mut self) -> Self {
        self.hold = true;
        self
    }
}

/// What the screen asked of the shell.
#[derive(Clone, Debug, PartialEq)]
pub enum Asked {
    Intent(Intent),
    Folder(SharedString),
    File(SharedString, FileKind),
    Autostart(bool),
    Link(Link),
    ApplyUpdate,
}

struct Shell {
    asked: RefCell<Vec<Asked>>,
    hold: bool,
    autostart: Option<bool>,
    /// The next intents' refusals.
    refusals: RefCell<Vec<UserError>>,
    /// What the next dialog gives.
    picked: RefCell<Option<PathBuf>>,
}

struct ShellHandle(Rc<Shell>);

impl Shell {
    fn ask(&self, asked: Asked) {
        self.asked.borrow_mut().push(asked);
    }
}

impl Backend for ShellHandle {
    fn dispatch(&self, intent: Intent, cx: &mut App) -> Task<Result<(), UserError>> {
        self.0.ask(Asked::Intent(intent));
        if self.0.hold {
            return cx.spawn(async |_| std::future::pending().await);
        }
        let refusal = self.0.refusals.borrow_mut().pop();
        Task::ready(refusal.map_or(Ok(()), Err))
    }

    fn pick_folder(&self, title: SharedString, _: &mut App) -> Task<Option<PathBuf>> {
        self.0.ask(Asked::Folder(title));
        Task::ready(self.0.picked.borrow_mut().take())
    }

    fn pick_file(&self, title: SharedString, kind: FileKind, _: &mut App) -> Task<Option<PathBuf>> {
        self.0.ask(Asked::File(title, kind));
        Task::ready(self.0.picked.borrow_mut().take())
    }

    fn autostart(&self, _: &mut App) -> Task<Option<bool>> {
        Task::ready(self.0.autostart)
    }

    fn set_autostart(&self, enabled: bool, _: &mut App) -> Task<(Option<bool>, Option<UserError>)> {
        self.0.ask(Asked::Autostart(enabled));
        Task::ready(match self.0.refusals.borrow_mut().pop() {
            Some(refused) => (self.0.autostart, Some(refused)),
            None => (Some(enabled), None),
        })
    }

    fn open_link(&self, link: Link, _: &mut App) {
        self.0.ask(Asked::Link(link));
    }

    fn apply_update(&self, _: &mut App) -> Task<Result<(), UserError>> {
        self.0.ask(Asked::ApplyUpdate);
        Task::ready(Ok(()))
    }
}

/// A shell that takes everything, for a test with a window of its own, such as
/// one with an accessibility tree, which the stage's has not.
pub fn any_shell() -> Rc<dyn Backend> {
    Rc::new(ShellHandle(Rc::new(Shell {
        asked: RefCell::default(),
        hold: false,
        autostart: Some(false),
        refusals: RefCell::default(),
        picked: RefCell::default(),
    })))
}

/// One for each thread, with the built-in fonts. It comes from a whole platform,
/// and on Linux each of those keeps five threads and nine open files for good.
/// On Windows a headless one lays out every letter equally wide, so there it is
/// the platform the app has.
fn text_system() -> Arc<dyn PlatformTextSystem> {
    thread_local! {
        static TEXT: Arc<dyn PlatformTextSystem> = {
            let headless = !cfg!(windows);
            let text = gpui_kit::platform::current_platform(headless).text_system();
            text.add_fonts(fonts::files()).expect("the built-in fonts load");
            text
        };
    }
    TEXT.with(Arc::clone)
}

/// Passes everything to the real text system and keeps the lines it lays out:
/// whatever is drawn goes through here, however a skin draws it.
struct Listener {
    inner: Arc<dyn PlatformTextSystem>,
    heard: Arc<Mutex<BTreeSet<String>>>,
}

impl PlatformTextSystem for Listener {
    fn add_fonts(&self, _: Vec<Cow<'static, [u8]>>) -> Result<()> {
        // They are there already, and another stage's fonts are the same.
        Ok(())
    }
    fn set_missing_glyph_sink(&self, sink: Option<Arc<dyn MissingGlyphSink>>) {
        self.inner.set_missing_glyph_sink(sink);
    }
    fn all_font_names(&self) -> Vec<String> {
        self.inner.all_font_names()
    }
    fn font_id(&self, descriptor: &Font) -> Result<FontId> {
        self.inner.font_id(descriptor)
    }
    fn prewarm_fonts(&self, font_ids: &[FontId]) {
        self.inner.prewarm_fonts(font_ids);
    }
    fn font_metrics(&self, font_id: FontId) -> FontMetrics {
        self.inner.font_metrics(font_id)
    }
    fn typographic_bounds(&self, font_id: FontId, glyph_id: GlyphId) -> Result<Bounds<f32>> {
        self.inner.typographic_bounds(font_id, glyph_id)
    }
    fn advance(&self, font_id: FontId, glyph_id: GlyphId) -> Result<Size<f32>> {
        self.inner.advance(font_id, glyph_id)
    }
    fn glyph_for_char(&self, font_id: FontId, ch: char) -> Option<GlyphId> {
        self.inner.glyph_for_char(font_id, ch)
    }
    fn glyph_raster_bounds(&self, params: &RenderGlyphParams) -> Result<Bounds<DevicePixels>> {
        self.inner.glyph_raster_bounds(params)
    }
    fn rasterize_glyph(
        &self,
        params: &RenderGlyphParams,
        raster_bounds: Bounds<DevicePixels>,
    ) -> Result<(Size<DevicePixels>, Vec<u8>)> {
        self.inner.rasterize_glyph(params, raster_bounds)
    }
    fn layout_line(&self, text: &str, font_size: Pixels, runs: &[FontRun]) -> LineLayout {
        self.heard.lock().unwrap().insert(text.to_owned());
        self.inner.layout_line(text, font_size, runs)
    }
    fn recommended_rendering_mode(&self, font_id: FontId, font_size: Pixels) -> TextRenderingMode {
        self.inner.recommended_rendering_mode(font_id, font_size)
    }
    fn glyph_dilation_for_color(&self, color: Hsla) -> u8 {
        self.inner.glyph_dilation_for_color(color)
    }
}

/// Holds the skin's view, as the app's root view does.
struct Host(Entity<Screen>, AnyView);

impl Render for Host {
    fn render(
        &mut self,
        window: &mut Window,
        cx: &mut gpui_kit::Context<Self>,
    ) -> impl IntoElement {
        crate::follow_text_size(&self.0, window, cx);
        div().size_full().child(self.1.clone())
    }
}

/// See the module's own words.
pub struct Stage {
    cx: HeadlessAppContext,
    window: AnyWindowHandle,
    screen: Entity<Screen>,
    shell: Rc<Shell>,
    heard: Arc<Mutex<BTreeSet<String>>>,
}

impl std::fmt::Debug for Stage {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Stage").finish_non_exhaustive()
    }
}

impl Stage {
    /// Opens `scene` in the view `build` makes, which is how a skin's crate
    /// gives its view.
    ///
    /// # Panics
    /// When the window cannot open. A stage is for tests and the gallery.
    pub fn open(
        scene: Scene,
        build: impl FnOnce(Entity<Screen>, &mut Window, &mut App) -> AnyView,
    ) -> Self {
        let heard = Arc::<Mutex<BTreeSet<String>>>::default();
        let text = Arc::new(Listener {
            inner: text_system(),
            heard: heard.clone(),
        });
        let mut cx = HeadlessAppContext::with_platform(
            text,
            Arc::new(()),
            // Without a Vulkan driver everything but the picture still works.
            || {
                Ok(gpui_kit::platform::current_headless_renderer()
                    .ok()
                    .flatten())
            },
        );
        let shell = Rc::new(Shell {
            asked: RefCell::default(),
            hold: scene.hold,
            autostart: scene.autostart,
            refusals: RefCell::default(),
            picked: RefCell::default(),
        });
        let screen = cx.update(|cx| {
            fonts::install(cx).expect("the built-in fonts load");
            gpui_kit::init(cx);
            // Pictures hold still, and a test waits for no movement.
            cx.set_reduce_motion(true);
            let backend = Rc::new(ShellHandle(shell.clone()));
            cx.new(|cx| {
                let mut screen = Screen::new(scene.snapshot, scene.tab, backend, cx);
                screen.set_scheme(Some(scene.scheme), cx);
                screen.set_text_scale(scene.text_scale, cx);
                screen.updated(scene.update, cx);
                screen
            })
        });
        let (width, height) = scene.size;
        let shown = screen.clone();
        let window = cx
            .open_window(size(px(width), px(height)), move |window, cx| {
                let view = build(shown.clone(), window, cx);
                let host = cx.new(|_| Host(shown, view));
                cx.new(|cx| Root::new(host, window, cx))
            })
            .expect("a headless window opens")
            .into();
        cx.simulate_window_scale_factor_change(window, scene.scale);
        let mut stage = Self {
            cx,
            window,
            screen,
            shell,
            heard,
        };
        stage.settle();
        stage
    }

    fn on_window<R>(&mut self, act: impl FnOnce(&mut Window, &mut App) -> R) -> R {
        let result = self
            .cx
            .update_window(self.window, |_, window, cx| act(window, cx))
            .expect("the stage's window is open");
        self.cx.run_until_parked();
        result
    }

    /// Lets what was started finish and draws a frame.
    pub fn settle(&mut self) {
        self.cx.run_until_parked();
        self.on_window(|window, cx| window.render_frame(cx));
    }

    /// Lets `time` pass.
    pub fn wait(&mut self, time: Duration) {
        self.cx.advance_clock(time);
        self.settle();
    }

    /// Clicks the middle of the control with this handle.
    ///
    /// # Panics
    /// When it is not there, not visible or there twice.
    pub fn click(&mut self, handle: &str) {
        let id = ElementId::Name(handle.to_owned().into());
        self.on_window(|window, cx| window.click(id, cx));
        self.settle();
    }

    /// Clicks at a place in the window.
    pub fn click_at(&mut self, x: f32, y: f32) {
        let at = gpui_kit::point(px(x), px(y));
        self.on_window(|window, cx| {
            window.pointer_move(at, None, cx);
            window.pointer_down(at, MouseButton::Left, cx);
            window.pointer_up(at, MouseButton::Left, cx);
        });
        self.settle();
    }

    /// Moves the pointer over the control.
    pub fn hover(&mut self, handle: &str) {
        let id = ElementId::Name(handle.to_owned().into());
        self.on_window(|window, cx| window.hover(id, cx));
        self.settle();
    }

    /// Presses Tab until the control has the keyboard focus.
    ///
    /// # Panics
    /// When Tab never reaches it.
    pub fn focus(&mut self, handle: &str) {
        for _ in 0..400 {
            if self
                .find(handle)
                .is_some_and(|it| it.try_focused() == Ok(Some(true)))
            {
                return;
            }
            self.press("tab");
        }
        let at = self.focused();
        panic!("Tab does not reach {handle}; it is at {at:?}");
    }

    /// The controls that have the keyboard or hold what has it, outermost
    /// first.
    pub fn focused(&mut self) -> Vec<String> {
        self.on_window(|window, _| {
            window
                .elements()
                .into_iter()
                .filter(|it| it.try_focused() == Ok(Some(true)))
                .filter_map(|it| it.path().last().map(ToString::to_string))
                .collect()
        })
    }

    /// Presses a key, such as `enter`, `escape` or `ctrl-k`.
    pub fn press(&mut self, key: &str) {
        self.on_window(|window, cx| window.press(key, cx));
        self.settle();
    }

    /// Types into the focused field.
    pub fn input(&mut self, text: &str) {
        self.on_window(|window, cx| window.input(text, cx));
        self.settle();
    }

    /// Drags from the middle of one control by a distance.
    pub fn drag(&mut self, handle: &str, x: f32, y: f32) {
        let from = self
            .find(handle)
            .unwrap_or_else(|| panic!("nothing to drag at {handle}"))
            .bounds()
            .center();
        let to = from + gpui_kit::point(px(x), px(y));
        self.on_window(|window, cx| window.drag(from, to, cx));
        self.settle();
    }

    /// The control with this handle, as last drawn.
    pub fn find(&mut self, handle: &str) -> Option<ElementSnapshot> {
        let id = ElementId::Name(handle.to_owned().into());
        self.on_window(|window, _| window.try_find(id))
    }

    /// Whether the control is there and in sight.
    pub fn shows(&mut self, handle: &str) -> bool {
        self.find(handle).is_some_and(|it| it.visible())
    }

    /// What was asked of the shell since the last call.
    pub fn asked(&mut self) -> Vec<Asked> {
        self.shell.asked.take()
    }

    /// The intents among them.
    pub fn sent(&mut self) -> Vec<Intent> {
        self.asked()
            .into_iter()
            .filter_map(|asked| match asked {
                Asked::Intent(intent) => Some(intent),
                _ => None,
            })
            .collect()
    }

    /// The next intent, or the next change of the login start, is refused with
    /// this.
    pub fn refuse(&mut self, error: UserError) {
        self.shell.refusals.borrow_mut().push(error);
    }

    /// The next dialog gives this.
    pub fn will_pick(&mut self, path: impl Into<PathBuf>) {
        *self.shell.picked.borrow_mut() = Some(path.into());
    }

    /// Acts on the screen as the shell does: `show`, `meter`, `updated`.
    pub fn screen<R>(
        &mut self,
        act: impl FnOnce(&mut Screen, &mut gpui_kit::Context<Screen>) -> R,
    ) -> R {
        let screen = self.screen.clone();
        let result = self.cx.update(|cx| screen.update(cx, act));
        self.settle();
        result
    }

    /// Acts on the screen and draws only what that changed, as the app does.
    /// Every other method draws the whole window again, which would hide a
    /// part that keeps an old drawing.
    pub fn act(&mut self, act: impl FnOnce(&mut Screen, &mut gpui_kit::Context<Screen>)) {
        let screen = self.screen.clone();
        self.cx.update(|cx| screen.update(cx, act));
        self.cx.run_until_parked();
        self.on_window(|window, cx| window.draw(cx).clear(cx));
    }

    /// Every line of text laid out since the stage opened, each once. A line
    /// that wraps is there whole and in its parts.
    pub fn heard(&self) -> Vec<String> {
        self.heard.lock().unwrap().iter().cloned().collect()
    }

    /// Some line laid out since the stage opened has these words.
    pub fn says(&self, words: &str) -> bool {
        self.heard
            .lock()
            .unwrap()
            .iter()
            .any(|line| line.contains(words))
    }

    /// Forgets the lines heard and draws again, so [`Self::heard`] is what the
    /// window shows now.
    pub fn listen_again(&mut self) {
        // GPUI remembers the lines it laid out; new fonts make it forget.
        self.cx.update(|cx| {
            cx.text_system()
                .add_fonts(Vec::new())
                .expect("no fonts are added");
        });
        self.heard.lock().unwrap().clear();
        self.on_window(|window, cx| {
            window.refresh();
            window.render_frame(cx);
        });
    }

    /// How much of the page is out of sight, to the right and below.
    pub fn overflow(&mut self) -> (f32, f32) {
        let hidden = self
            .cx
            .update(|cx| self.screen.read(cx).page().max_offset());
        (f32::from(hidden.x), f32::from(hidden.y))
    }

    /// Every control and where it is, by its name and from the top down.
    pub fn places(&mut self) -> Vec<(String, Bounds<Pixels>)> {
        self.on_window(|window, _| {
            let elements = window.elements().into_iter();
            let mut all: Vec<_> = elements
                .map(|it| (format!("{:?}", it.path()), it.bounds()))
                .collect();
            all.sort_by(|(a, x), (b, y)| {
                let across = |at: &Bounds<Pixels>| f32::from(at.left());
                let down = |at: &Bounds<Pixels>| f32::from(at.top());
                a.cmp(b)
                    .then(down(x).total_cmp(&down(y)))
                    .then(across(x).total_cmp(&across(y)))
            });
            all
        })
    }

    /// The controls that reach past the left or the right edge of the window,
    /// which a page that does not scroll sideways hides from [`Self::overflow`].
    pub fn outside(&mut self) -> Vec<String> {
        self.on_window(|window, _| {
            let width = window.viewport_size().width;
            window
                .elements()
                .into_iter()
                .filter(|it| {
                    let bounds = it.bounds();
                    bounds.size.width > px(0.)
                        && (bounds.left() < px(-0.5) || bounds.right() > width + px(0.5))
                })
                .map(|it| match it.path().last() {
                    Some(id) => format!("{id:?}"),
                    None => String::new(),
                })
                .collect()
        })
    }

    /// How the window looks.
    ///
    /// # Errors
    /// Without a Vulkan driver.
    pub fn picture(&mut self) -> Result<RgbaImage> {
        self.settle();
        self.last_picture()
    }

    /// How the last frame looks, without drawing another.
    ///
    /// # Errors
    /// Without a Vulkan driver.
    pub fn last_picture(&mut self) -> Result<RgbaImage> {
        self.cx.capture_screenshot(self.window)
    }
}

/// Everything that is not in the built-in fonts, for a check that nothing on a
/// screen comes from another typeface. Emoji are the OS's.
pub fn is_emoji(char: char) -> bool {
    matches!(u32::from(char), 0x2600..=0x27BF | 0x2B00..=0x2BFF | 0xFE0F | 0x200D | 0x1F000..=0x1FAFF)
}
