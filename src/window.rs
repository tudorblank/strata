use std::path::PathBuf;
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

use winit::application::ApplicationHandler;
use winit::dpi::{LogicalPosition, LogicalSize};
use winit::event::{ElementState, Ime, MouseButton, MouseScrollDelta, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop, EventLoopProxy};
use winit::keyboard::{Key, NamedKey};
use winit::window::{CursorIcon, Fullscreen, Window, WindowId};

use crate::app::{Cursor, Held, Press, Wish};
use crate::changes;
use crate::compiler;
use crate::desk::{Button, Desk};
use crate::fonts::{Font, Fonts};
use crate::gpu::Screen;
use crate::paint::Painter;
use crate::reader::{self, News};

// the window: gives the mouse, the keys and the news to the desk, and puts what it draws on the screen

const NOTCH: f64 = 120.0; // how far one click of the wheel goes

// what other threads tell us
enum Event {
    Of(u64, News), // about the project in that tab
    Picked(Option<PathBuf>), // the folder you chose
}

struct Shell {
    desk: Desk,
    painter: Painter,
    screen: Option<(Arc<Window>, Screen)>,
    editor: Option<String>,
    news: EventLoopProxy<Event>,
    picking: bool, // the system's window to choose a folder is open
    title: String,
    start: Instant,
    held: Held,
    mouse: (f64, f64),
    bigger: f64, // Ctrl + and Ctrl -
    clipboard: Option<arboard::Clipboard>,
    writing: bool, // the search is open
    broken: Option<String>, // why we had to stop
    misses: u32,
}

pub fn run(folders: &[PathBuf], editor: Option<String>, careful: bool) -> Result<(), String> {
    let events = EventLoop::<Event>::with_user_event().build().map_err(|e| format!("can't open a window: {e}"))?;
    let mut painter = Painter::new(Fonts::new()?);
    let mut desk = Desk::new(painter.wide(Font::Code, 13.0, "M"), careful, true);
    for folder in folders { desk.open(folder); }
    let editor = editor.or_else(reader::find_editor);
    let mut shell = Shell { desk, painter, screen: None, editor, news: events.create_proxy(), picking: false, title: String::new(), start: Instant::now(), held: Held::default(), mouse: (0.0, 0.0), bigger: 1.0, clipboard: None, writing: false, broken: None, misses: 0 };
    let done = events.run_app(&mut shell).map_err(|e| format!("the window stopped: {e}"));
    shell.desk.save();
    match shell.broken { Some(why) => Err(why), None => done }
}

impl Shell {
    fn now(&self) -> f64 { self.start.elapsed().as_secs_f64() * 1000.0 }
    fn scale(&self) -> f64 { self.screen.as_ref().map_or(1.0, |s| s.0.scale_factor()) * self.bigger }
    fn again(&self) { if let Some((window, _)) = &self.screen { window.request_redraw(); } }

    fn paint(&mut self) {
        let (now, scale) = (self.now(), self.scale());
        let Some((window, screen)) = &mut self.screen else { return };
        let size = window.inner_size();
        let (w, h) = (f64::from(size.width) / scale, f64::from(size.height) / scale);
        let (more, shapes) = frame(&mut self.desk, &mut self.painter, scale, w, h, now);
        match screen.show(&shapes, &mut self.painter.fonts.sheet) {
            Ok(true) => { self.misses = 0; if more { window.request_redraw(); } }
            // the window just changed. Not forever, though
            Ok(false) => { self.misses += 1; if self.misses < 100 { window.request_redraw(); } }
            Err(why) => self.broken = Some(why),
        }
    }

    // what the desk asked for
    fn grant(&mut self, events: &ActiveEventLoop) {
        for job in std::mem::take(&mut self.desk.jobs) {
            let news = self.news.clone();
            thread::spawn(move || { let id = job.id; reader::watch(job.project, &job.orders, move |it| news.send_event(Event::Of(id, it)).is_ok()) });
        }
        for (id, root, wish) in self.desk.wishes() {
            match wish {
                Wish::Open { file, line } => if let Err(why) = reader::open_editor(self.editor.as_deref(), &root, &file, line) && let Some(app) = self.desk.app() { app.say(why, true); },
                Wish::Copy(text) => if let Some(clipboard) = self.clipboard() { let _ = clipboard.set_text(text); },
                Wish::Explain(code) => { let news = self.news.clone(); thread::spawn(move || { let text = compiler::explain(&root, &code); let _ = news.send_event(Event::Of(id, News::Explained(code, text))); }); }
                Wish::Past => { let news = self.news.clone(); thread::spawn(move || { let _ = news.send_event(Event::Of(id, News::Past(changes::past(&root)))); }); }
                Wish::Paste => if let Some(text) = self.clipboard().and_then(|c| c.get_text().ok()) && let Some(app) = self.desk.app() { app.typed(&text); },
                Wish::Whole => self.whole(),
                Wish::Again | Wish::Since(_) | Wish::Looked(_) | Wish::Story { .. } => {} // the desk did those
            }
        }
        if std::mem::take(&mut self.desk.pick) { self.pick(); }
        let title = self.desk.title();
        let (cursor, caret) = (self.desk.cursor(), self.desk.caret());
        if let Some((window, _)) = &self.screen {
            if title != self.title { window.set_title(&title); self.title = title; }
            window.set_cursor(match cursor { Cursor::Arrow => CursorIcon::Default, Cursor::Hand => CursorIcon::Pointer, Cursor::Grab => CursorIcon::Grab, Cursor::Grabbing => CursorIcon::Grabbing, Cursor::Text => CursorIcon::Text,
                Cursor::Size((0, _)) => CursorIcon::NsResize, Cursor::Size((_, 0)) => CursorIcon::EwResize, Cursor::Size((a, b)) if a == b => CursorIcon::NwseResize, Cursor::Size(_) => CursorIcon::NeswResize });
            if self.writing != caret.is_some() { self.writing = caret.is_some(); window.set_ime_allowed(self.writing); }
            if let Some(c) = caret { window.set_ime_cursor_area(LogicalPosition::new(c.x * self.bigger, c.y * self.bigger), LogicalSize::new(c.w, c.h)); }
        }
        if self.broken.is_some() || self.desk.close { events.exit(); }
    }

    fn whole(&self) { if let Some((window, _)) = &self.screen { window.set_fullscreen(if window.fullscreen().is_some() { None } else { Some(Fullscreen::Borderless(None)) }); } }

    // The system's own window to choose a folder. It has to be made here, and then somebody else waits for it
    fn pick(&mut self) {
        let Some((window, _)) = self.screen.as_ref().filter(|_| !self.picking) else { return };
        self.picking = true;
        let mut ask = rfd::AsyncFileDialog::new().set_title("Open a Rust project").set_parent(window);
        if let Some(near) = self.desk.near() { ask = ask.set_directory(near); }
        let (chosen, news) = (ask.pick_folder(), self.news.clone());
        thread::spawn(move || { let folder = pollster::block_on(chosen); let _ = news.send_event(Event::Picked(folder.map(|f| f.path().to_path_buf()))); });
    }
    fn clipboard(&mut self) -> Option<&mut arboard::Clipboard> {
        if self.clipboard.is_none() { self.clipboard = arboard::Clipboard::new().ok(); }
        self.clipboard.as_mut()
    }

    fn key(&mut self, key: &Key, text: Option<&str>) {
        if self.held.ctrl && let Key::Character(c) = key {
            let bigger = match c.as_str() { "+" | "=" => self.bigger * 1.1, "-" => self.bigger / 1.1, "0" => 1.0, _ => 0.0 };
            if bigger > 0.0 { self.bigger = bigger.clamp(0.5, 3.0); return }
        }
        let press = match key {
            Key::Named(name) => match name {
                NamedKey::Escape => Press::Escape, NamedKey::Enter => Press::Enter, NamedKey::Backspace => Press::Backspace, NamedKey::Delete => Press::Delete,
                NamedKey::ArrowLeft => Press::Left, NamedKey::ArrowRight => Press::Right, NamedKey::ArrowUp => Press::Up, NamedKey::ArrowDown => Press::Down,
                NamedKey::Home => Press::Home, NamedKey::End => Press::End, NamedKey::PageUp => Press::PageUp, NamedKey::PageDown => Press::PageDown, NamedKey::F8 => Press::F8, NamedKey::F11 => Press::F11, NamedKey::F5 => Press::F5, NamedKey::Tab => Press::Tab, NamedKey::Space => Press::Char(' '),
                _ => return,
            },
            Key::Character(c) => match c.chars().next() { Some(c) => Press::Char(c.to_lowercase().next().unwrap_or(c)), None => return },
            _ => return,
        };
        if press == Press::F11 { return self.whole() }
        let writing = self.desk.caret().is_some();
        self.desk.key(press, self.held);
        // Option writes other letters on a Mac: ă, @. A plain letter with Alt is a shortcut
        let letter = |text: &str| !self.held.alt || !text.chars().all(|c| c.is_ascii_alphanumeric());
        if writing && !self.held.ctrl && matches!(press, Press::Char(_)) && let Some(text) = text.filter(|t| letter(t)) && let Some(app) = self.desk.app() { app.typed(text); }
    }
}

// one picture. The sheet with letters was full? Then once more, on an empty one
pub fn frame(desk: &mut Desk, painter: &mut Painter, scale: f64, w: f64, h: f64, now: f64) -> (bool, Vec<crate::gpu::Shape>) {
    let mut more = false;
    for tries in 0..4 {
        painter.start(scale, w, h);
        more |= desk.paint(painter, w, h, now);
        if !painter.fonts.sheet.full { break }
        painter.fonts.sheet.clear(tries > 0);
    }
    (more, painter.done())
}

impl ApplicationHandler<Event> for Shell {
    fn resumed(&mut self, events: &ActiveEventLoop) {
        if self.screen.is_some() { return }
        let how = Window::default_attributes().with_title("Strata").with_inner_size(LogicalSize::new(1600.0, 950.0)).with_min_inner_size(LogicalSize::new(640.0, 400.0));
        #[cfg(target_os = "linux")]
        let how = winit::platform::wayland::WindowAttributesExtWayland::with_name(how, "strata", "");
        let made = events.create_window(how).map_err(|e| format!("can't open a window: {e}")).and_then(|window| {
            let window = Arc::new(window);
            Ok((window.clone(), Screen::new(window, events.owned_display_handle())?))
        });
        match made { Ok(screen) => { self.screen = Some(screen); self.again(); } Err(why) => { self.broken = Some(why); events.exit(); } }
    }

    fn user_event(&mut self, events: &ActiveEventLoop, event: Event) {
        match event {
            Event::Of(id, news) => self.desk.news(id, news),
            Event::Picked(folder) => { self.picking = false; if let Some(folder) = folder { self.desk.open(&folder); } }
        }
        self.grant(events);
        self.again();
    }

    fn window_event(&mut self, events: &ActiveEventLoop, _: WindowId, event: WindowEvent) {
        let scale = self.scale();
        match event {
            WindowEvent::CloseRequested => self.desk.quit(),
            WindowEvent::RedrawRequested => { self.paint(); self.grant(events); return }
            WindowEvent::ModifiersChanged(held) => { let held = held.state(); self.held = Held { ctrl: held.control_key() || held.super_key(), shift: held.shift_key(), alt: held.alt_key() }; self.desk.hold(self.held); }
            WindowEvent::CursorMoved { position, .. } => { self.mouse = (position.x / scale, position.y / scale); self.desk.moved(self.mouse.0, self.mouse.1); }
            WindowEvent::CursorLeft { .. } => self.desk.left(),
            WindowEvent::MouseInput { state, button, .. } => {
                let (x, y) = self.mouse;
                match (button, state) {
                    (MouseButton::Left, ElementState::Pressed) => self.desk.pressed(x, y, Button::Left),
                    (MouseButton::Middle, ElementState::Pressed) => self.desk.pressed(x, y, Button::Middle),
                    (MouseButton::Right, ElementState::Pressed) => self.desk.pressed(x, y, Button::Right),
                    (MouseButton::Left | MouseButton::Middle | MouseButton::Right, ElementState::Released) => self.desk.released(x, y),
                    (MouseButton::Back | MouseButton::Forward, ElementState::Released) => if let Some(app) = self.desk.app() { app.side_button(button == MouseButton::Back); },
                    _ => {}
                }
            }
            WindowEvent::MouseWheel { delta, .. } => {
                let (dx, dy) = match delta { MouseScrollDelta::LineDelta(x, y) => (-f64::from(x) * NOTCH, -f64::from(y) * NOTCH), MouseScrollDelta::PixelDelta(d) => (-d.x / scale, -d.y / scale) };
                self.desk.wheel(self.mouse.0, self.mouse.1, dx, dy, self.held);
            }
            WindowEvent::PinchGesture { delta, .. } => if let Some(app) = self.desk.app() { app.pinch(delta); },
            WindowEvent::KeyboardInput { event, .. } if event.state == ElementState::Pressed => self.key(&event.logical_key, event.text.as_deref()),
            WindowEvent::Ime(Ime::Commit(text)) => if let Some(app) = self.desk.app() { app.typed(&text); },
            WindowEvent::DroppedFile(path) => self.desk.open(if path.is_dir() { &path } else { path.parent().unwrap_or(&path) }),
            WindowEvent::Resized(_) | WindowEvent::ScaleFactorChanged { .. } | WindowEvent::Focused(_) | WindowEvent::Occluded(_) => {}
            _ => return,
        }
        self.grant(events);
        self.again();
    }

    fn about_to_wait(&mut self, events: &ActiveEventLoop) {
        let now = self.now();
        events.set_control_flow(match self.desk.next() {
            Some(when) if when <= now => { self.again(); ControlFlow::WaitUntil(Instant::now() + Duration::from_millis(16)) }
            Some(when) => ControlFlow::WaitUntil(self.start + Duration::from_secs_f64(when / 1000.0)),
            None => ControlFlow::Wait,
        });
    }
}
