mod appearance;
mod grid;
#[cfg(test)]
mod live_checks;
#[cfg(target_os = "macos")]
mod native_menu;
mod scenes;
mod store;
mod stream;
#[cfg(test)]
mod ui_checks;
use appearance::Palette;
use eframe::egui::*;
use std::{
    collections::HashMap,
    path::PathBuf,
    time::{Duration, SystemTime, UNIX_EPOCH},
};
use store::{Appearance, Camera, Settings};

#[derive(Default)]
struct CameraForm {
    id: Option<String>,
    name: String,
    location: String,
    address: String,
    visible: bool,
    error: String,
}
struct Monitor {
    settings: Settings,
    feeds: HashMap<String, stream::Feed>,
    errors: HashMap<String, String>,
    demo: bool,
    paused: bool,
    columns: usize,
    focus: Option<usize>,
    form: Option<CameraForm>,
    help: bool,
    manage: bool,
    remove: Option<String>,
    toast: String,
    screenshot: Option<PathBuf>,
    frames: u32,
    fullscreen: bool,
    last_native_fullscreen: bool,
    #[cfg(target_os = "macos")]
    menu: Option<native_menu::NativeMenu>,
}
fn button(ui: &mut Ui, label: &str, primary: bool) -> Response {
    let colors = Palette::current(ui.ctx());
    ui.add(
        Button::new(RichText::new(label).color(if primary {
            colors.on_accent
        } else {
            colors.text
        }))
        .fill(if primary { colors.accent } else { colors.card })
        .stroke(Stroke::new(1_f32, colors.line))
        .corner_radius(6.)
        .min_size(vec2(65., 30.)),
    )
}
impl Monitor {
    fn new(cc: &eframe::CreationContext<'_>, screenshot: Option<PathBuf>) -> Self {
        let mut settings = if screenshot.is_some() {
            Settings::default()
        } else {
            store::load()
        };
        let args: Vec<String> = std::env::args().collect();
        let argument = |name: &str| {
            args.iter()
                .position(|a| a == name)
                .and_then(|i| args.get(i + 1))
                .map(String::as_str)
        };
        if screenshot.is_some() {
            settings.appearance = match argument("--appearance") {
                Some("light") => Appearance::Light,
                Some("dark") => Appearance::Dark,
                _ => Appearance::Automatic,
            };
        }
        appearance::configure(&cc.egui_ctx, settings.appearance);
        let demo = screenshot.is_some() && argument("--capture-view") != Some("empty");
        let first_camera = screenshot.is_none() && settings.cameras.is_empty();
        let mut app = Self {
            columns: settings.columns.min(3),
            settings,
            feeds: HashMap::new(),
            errors: HashMap::new(),
            demo,
            paused: false,
            focus: None,
            form: first_camera.then(CameraForm::default),
            help: false,
            manage: false,
            remove: None,
            toast: String::new(),
            screenshot,
            frames: 0,
            fullscreen: false,
            last_native_fullscreen: false,
            #[cfg(target_os = "macos")]
            menu: None,
        };
        if app.screenshot.is_some() {
            match argument("--capture-view") {
                Some("add") => app.form = Some(CameraForm::default()),
                Some("help") => app.help = true,
                Some("cameras") => app.manage = true,
                Some("single") => app.focus = Some(0),
                Some("nine") => app.columns = 3,
                Some("paused") => app.paused = true,
                Some("fullscreen") => app.fullscreen = true,
                Some("fullscreen-single") => {
                    app.fullscreen = true;
                    app.focus = Some(0);
                }
                _ => (),
            }
        }
        for camera in app.settings.cameras.clone() {
            app.connect(&camera.id, &cc.egui_ctx);
        }
        app
    }
    fn connect(&mut self, id: &str, ctx: &Context) {
        self.feeds.remove(id);
        self.errors.remove(id);
        match store::secret_load(id) {
            Some(address) => match stream::Feed::start(address, ctx.clone()) {
                Ok(feed) => {
                    self.feeds.insert(id.to_owned(), feed);
                }
                Err(error) => {
                    self.errors.insert(id.to_owned(), error);
                }
            },
            None => {
                self.errors.insert(
                    id.to_owned(),
                    "Address unavailable. Edit this camera to reconnect.".into(),
                );
            }
        }
    }
    fn count(&self) -> usize {
        if self.demo {
            4
        } else {
            self.settings.cameras.len()
        }
    }
    fn reconnect_all(&mut self, ctx: &Context) {
        self.paused = false;
        for camera in self.settings.cameras.clone() {
            self.connect(&camera.id, ctx);
        }
    }
    fn resume_or_reconnect(&mut self, id: &str, ctx: &Context) {
        if self.paused {
            self.reconnect_all(ctx);
        } else {
            self.connect(id, ctx);
        }
    }
    fn open_edit(&mut self, index: usize) {
        if let Some(camera) = self.settings.cameras.get(index) {
            self.form = Some(CameraForm {
                id: Some(camera.id.clone()),
                name: camera.name.clone(),
                location: camera.location.clone(),
                address: store::secret_load(&camera.id).unwrap_or_default(),
                ..Default::default()
            });
        }
    }
    fn save_settings(&mut self) {
        if self.screenshot.is_none() {
            if let Err(error) = store::save(&self.settings) {
                self.toast = error;
            }
        }
    }
    #[cfg(target_os = "macos")]
    fn menu_action(&mut self, action: native_menu::Action, ctx: &Context) {
        use native_menu::Action;
        match action {
            Action::Add => {
                self.manage = false;
                self.help = false;
                self.form = Some(CameraForm::default());
            }
            Action::Manage => {
                self.form = None;
                self.help = false;
                self.manage = true;
            }
            Action::Pause => {
                if self.paused {
                    self.reconnect_all(ctx);
                } else {
                    self.paused = true;
                    self.feeds.clear();
                }
            }
            Action::Reconnect => self.reconnect_all(ctx),
            Action::ShowAll => self.focus = None,
            Action::AutoLayout | Action::OneColumn | Action::TwoColumns | Action::ThreeColumns => {
                self.columns = match action {
                    Action::OneColumn => 1,
                    Action::TwoColumns => 2,
                    Action::ThreeColumns => 3,
                    _ => 0,
                };
                self.focus = None;
                self.settings.columns = self.columns;
                self.save_settings();
            }
            Action::Automatic | Action::Light | Action::Dark => {
                self.settings.appearance = match action {
                    Action::Light => Appearance::Light,
                    Action::Dark => Appearance::Dark,
                    _ => Appearance::Automatic,
                };
                self.settings.appearance.apply(ctx);
                self.save_settings();
            }
            Action::Fullscreen => self.set_grid_fullscreen(ctx, !self.fullscreen),
            Action::Help => {
                self.form = None;
                self.manage = false;
                self.help = true;
            }
            Action::Samples => {
                self.demo = !self.demo;
                self.focus = None;
                self.form = None;
            }
            Action::Quit | Action::Close => ctx.send_viewport_cmd(ViewportCommand::Close),
            Action::Minimize => ctx.send_viewport_cmd(ViewportCommand::Minimized(true)),
            Action::Copy => ctx.input_mut(|input| input.events.push(Event::Copy)),
            Action::Cut => ctx.input_mut(|input| input.events.push(Event::Cut)),
            Action::Paste => {
                if let Some(text) = native_menu::NativeMenu::clipboard_text() {
                    ctx.input_mut(|input| input.events.push(Event::Paste(text)));
                }
            }
            Action::SelectAll => ctx.input_mut(|input| {
                input.events.push(Event::Key {
                    key: Key::A,
                    physical_key: None,
                    pressed: true,
                    repeat: false,
                    modifiers: Modifiers::COMMAND,
                })
            }),
        }
    }
    fn set_grid_fullscreen(&mut self, ctx: &Context, enabled: bool) {
        self.fullscreen = enabled;
        self.form = None;
        self.manage = false;
        self.help = false;
        self.remove = None;
        ctx.send_viewport_cmd(ViewportCommand::Fullscreen(enabled));
    }
    fn handle_view_controls(&mut self, ctx: &Context) {
        if let Some(native) = ctx.input(|i| i.viewport().fullscreen) {
            if native != self.last_native_fullscreen {
                self.last_native_fullscreen = native;
                self.fullscreen = native;
            }
        }
        if ctx.input(|i| i.key_pressed(Key::Escape)) {
            self.form = None;
            self.manage = false;
            self.help = false;
            self.remove = None;
            if self.focus.is_some() {
                self.focus = None;
            } else if self.fullscreen {
                self.set_grid_fullscreen(ctx, false);
            }
        }
        if ctx.input(|i| i.key_pressed(Key::F11)) {
            self.set_grid_fullscreen(ctx, !self.fullscreen);
        }
    }
    fn visible_cameras(&self) -> Vec<usize> {
        match self.focus.filter(|i| *i < self.count()) {
            Some(index) => vec![index],
            None => (0..self.count()).collect(),
        }
    }
    fn show_workspace(&mut self, ctx: &Context) {
        let colors = Palette::current(ctx);
        CentralPanel::default()
            .frame(Frame::new().fill(if self.fullscreen {
                Color32::BLACK
            } else {
                colors.bg
            }))
            .show(ctx, |ui| {
                let indices = self.visible_cameras();
                let rectangles =
                    grid::camera_tiles(ui.max_rect().shrink(2.), indices.len(), self.columns);
                for (index, rect) in indices.into_iter().zip(rectangles) {
                    let response = ui.interact(rect, Id::new(("camera", index)), Sense::click());
                    let painter = ui.painter().with_clip_rect(rect);
                    self.paint_video(&painter, ctx, index, rect);
                    if !self.demo {
                        response
                            .clone()
                            .on_hover_text(&self.settings.cameras[index].name);
                    }
                    if response.double_clicked() {
                        self.focus = if self.focus == Some(index) {
                            None
                        } else {
                            Some(index)
                        };
                    }
                }
            });
        self.manage_dialog(ctx);
        self.dialogs(ctx);
        if !self.toast.is_empty() {
            let mut open = true;
            Window::new("Couldn’t Save")
                .collapsible(false)
                .resizable(false)
                .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
                .open(&mut open)
                .show(ctx, |ui| {
                    ui.label(&self.toast);
                    if ui.button("OK").clicked() {
                        self.toast.clear();
                    }
                });
            if !open {
                self.toast.clear();
            }
        }
    }
    fn paint_video(&mut self, painter: &Painter, _ctx: &Context, index: usize, video: Rect) {
        painter.rect_filled(video, 0., Color32::BLACK);
        let mut status = String::new();
        if self.demo {
            scenes::draw(painter, video, index);
            painter.rect_filled(
                Rect::from_min_size(video.left_bottom() + vec2(8., -24.), vec2(54., 18.)),
                3.,
                Color32::from_black_alpha(175),
            );
            painter.text(
                video.left_bottom() + vec2(14., -20.),
                Align2::LEFT_TOP,
                "SAMPLE",
                FontId::proportional(10.),
                Color32::WHITE,
            );
        } else {
            let id = &self.settings.cameras[index].id;
            if let Some(feed) = self.feeds.get(id) {
                if let Some(texture) = &feed.texture {
                    painter.image(
                        texture.id(),
                        video,
                        Rect::from_min_max(Pos2::ZERO, pos2(1., 1.)),
                        Color32::WHITE,
                    );
                }
                if !feed.is_live() {
                    status = feed.status();
                }
            } else if !self.paused {
                status = self.errors.get(id).cloned().unwrap_or("Offline".into());
            }
        }
        if self.paused {
            status = "Paused".into();
        }
        if !status.is_empty() {
            painter.rect_filled(video, 0., Color32::from_black_alpha(150));
            let text = if status.chars().count() > 65 {
                "Offline — edit camera to reconnect"
            } else {
                &status
            };
            painter.text(
                video.center(),
                Align2::CENTER_CENTER,
                text,
                FontId::proportional(13.),
                Color32::LIGHT_GRAY,
            );
        }
    }
    fn manage_dialog(&mut self, ctx: &Context) {
        if !self.manage {
            return;
        }
        let mut open = true;
        Window::new("Cameras")
            .collapsible(false)
            .default_width(440.)
            .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
            .open(&mut open)
            .show(ctx, |ui| {
                if self.settings.cameras.is_empty() {
                    ui.label("No saved cameras.");
                }
                ScrollArea::vertical().max_height(400.).show(ui, |ui| {
                    for (index, camera) in self.settings.cameras.clone().iter().enumerate() {
                        ui.horizontal(|ui| {
                            ui.label(&camera.name);
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                if ui.button("Remove").clicked() {
                                    self.remove = Some(camera.id.clone());
                                }
                                if ui.button("Edit").clicked() {
                                    self.open_edit(index);
                                }
                                if ui.button("Reconnect").clicked() {
                                    self.resume_or_reconnect(&camera.id, ctx);
                                }
                            });
                        });
                        ui.separator();
                    }
                });
            });
        self.manage = open;
    }
    fn dialogs(&mut self, ctx: &Context) {
        let colors = Palette::current(ctx);
        if let Some(mut form) = self.form.take() {
            let mut open = true;
            let mut save = false;
            let mut cancel = false;
            Window::new(if form.id.is_some() {
                "Edit Camera"
            } else {
                "Add Camera"
            })
            .collapsible(false)
            .resizable(false)
            .default_width(400.)
            .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
            .open(&mut open)
            .show(ctx, |ui| {
                ui.label("Name");
                ui.add(
                    TextEdit::singleline(&mut form.name)
                        .hint_text("Front entrance")
                        .desired_width(f32::INFINITY),
                );
                ui.label("Stream address");
                ui.add(
                    TextEdit::singleline(&mut form.address)
                        .password(!form.visible)
                        .hint_text("rtsp://camera-address/stream1")
                        .desired_width(f32::INFINITY),
                );
                ui.checkbox(&mut form.visible, "Show address");
                if !form.error.is_empty() {
                    ui.colored_label(colors.warning, &form.error);
                }
                ui.add_space(8.);
                ui.horizontal(|ui| {
                    if button(ui, "Cancel", false).clicked() {
                        cancel = true;
                    }
                    if button(ui, "Save", true).clicked() {
                        save = true;
                    }
                });
            });
            if save {
                if form.name.trim().is_empty() {
                    form.error = "Give your camera a name.".into();
                } else if let Err(e) = store::validate_address(&form.address) {
                    form.error = e;
                } else {
                    let address = store::validate_address(&form.address).unwrap();
                    let id = form.id.clone().unwrap_or_else(|| {
                        SystemTime::now()
                            .duration_since(UNIX_EPOCH)
                            .unwrap()
                            .as_nanos()
                            .to_string()
                    });
                    if let Err(e) = store::secret_save(&id, &address) {
                        form.error = e;
                    } else {
                        let camera = Camera {
                            id: id.clone(),
                            name: form.name.trim().chars().take(45).collect(),
                            location: form.location.trim().chars().take(70).collect(),
                        };
                        let old = self.settings.cameras.clone();
                        if let Some(c) = self.settings.cameras.iter_mut().find(|c| c.id == id) {
                            *c = camera;
                        } else {
                            self.settings.cameras.push(camera);
                        }
                        match store::save(&self.settings) {
                            Ok(()) => {
                                self.demo = false;
                                self.focus = None;
                                self.resume_or_reconnect(&id, ctx);
                                open = false;
                            }
                            Err(e) => {
                                self.settings.cameras = old;
                                form.error = e;
                            }
                        }
                    }
                }
            }
            if open && !cancel {
                self.form = Some(form);
            }
        }
        if self.help {
            let mut open = true;
            Window::new("Connection Help").collapsible(false).default_width(440.)
                .anchor(Align2::CENTER_CENTER, Vec2::ZERO).open(&mut open).show(ctx, |ui| {
                    ui.label("Use Cameras → Add Camera (⌘N) and paste the direct RTSP or HTTP video address that works in IINA.");
                    ui.label("Addresses and passwords are saved in your Mac’s Keychain. Video only; no recording.");
                    ui.separator();
                    ui.label("For Blink, use a working address from your existing stream or bridge setup. Qwerti Viewer does not sign into Blink or create a Blink stream.");
                    ui.hyperlink_to("Tapo connection guide", "https://www.tp-link.com/us/support/faq/2680/");
                    ui.hyperlink_to("Blink Live View guide", "https://support.blinkforhome.com/en_US/using-your-camera/how-to-access-live-view");
                    ui.separator();
                    ui.label("Double-click a camera to enlarge it. Escape returns to the grid or exits full screen.");
                });
            self.help = open;
        }
        if let Some(id) = self.remove.clone() {
            let mut cancel = false;
            let mut remove = false;
            Window::new("Remove camera?")
                .collapsible(false)
                .resizable(false)
                .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
                .show(ctx, |ui| {
                    ui.label("This removes its saved connection from this Mac.");
                    ui.label("You can add it again at any time.");
                    ui.add_space(14.);
                    ui.horizontal(|ui| {
                        if button(ui, "Cancel", false).clicked() {
                            cancel = true;
                        }
                        if button(ui, "Remove camera", true).clicked() {
                            remove = true;
                        }
                    });
                });
            if remove {
                let old = self.settings.cameras.clone();
                self.settings.cameras.retain(|c| c.id != id);
                if let Err(e) = store::save(&self.settings) {
                    self.settings.cameras = old;
                    self.toast = e;
                } else {
                    self.feeds.remove(&id);
                    self.errors.remove(&id);
                    store::secret_delete(&id);
                    self.focus = None;
                }
                self.remove = None;
            }
            if cancel {
                self.remove = None;
            }
        }
    }
}
impl eframe::App for Monitor {
    fn update(&mut self, ctx: &Context, _: &mut eframe::Frame) {
        ctx.request_repaint_after(Duration::from_millis(80));
        self.frames += 1;
        #[cfg(target_os = "macos")]
        {
            if self.menu.is_none() {
                self.menu = Some(native_menu::NativeMenu::new());
            }
            if self.screenshot.is_some() && self.frames == 30 {
                let args: Vec<String> = std::env::args().collect();
                let command = args
                    .iter()
                    .position(|a| a == "--capture-menu")
                    .and_then(|i| args.get(i + 1));
                if let Some(command) = command {
                    let action = match command.as_str() {
                        "add" => native_menu::Action::Add,
                        "manage" => native_menu::Action::Manage,
                        "light" => native_menu::Action::Light,
                        "dark" => native_menu::Action::Dark,
                        "pause" => native_menu::Action::Pause,
                        _ => native_menu::Action::Help,
                    };
                    self.menu.as_ref().unwrap().perform_for_check(action);
                }
            }
            for action in native_menu::NativeMenu::drain() {
                self.menu_action(action, ctx);
            }
            self.menu.as_ref().unwrap().sync(
                self.paused,
                self.fullscreen,
                self.settings.appearance,
                self.columns,
                self.demo,
            );
        }
        self.handle_view_controls(ctx);
        for (id, feed) in self.feeds.iter_mut() {
            feed.update(ctx, id);
        }
        self.show_workspace(ctx);
        if let Some(path) = &self.screenshot {
            if self.frames == 120 {
                ctx.send_viewport_cmd(ViewportCommand::Screenshot(UserData::default()));
            }
            let image = ctx.input(|i| {
                i.events.iter().find_map(|event| {
                    if let Event::Screenshot { image, .. } = event {
                        Some(image.clone())
                    } else {
                        None
                    }
                })
            });
            if let Some(image) = image {
                if let Some(parent) = path.parent() {
                    let _ = std::fs::create_dir_all(parent);
                }
                let bytes: Vec<u8> = image
                    .pixels
                    .iter()
                    .flat_map(|pixel| pixel.to_array())
                    .collect();
                match image::save_buffer(
                    path,
                    &bytes,
                    image.size[0] as u32,
                    image.size[1] as u32,
                    image::ColorType::Rgba8,
                ) {
                    Ok(()) => eprintln!("Screenshot saved."),
                    Err(error) => eprintln!("Screenshot failed: {error}"),
                }
                ctx.send_viewport_cmd(ViewportCommand::Close);
            }
        }
    }
}
fn main() -> eframe::Result {
    let args: Vec<String> = std::env::args().collect();
    let screenshot = args
        .iter()
        .position(|a| a == "--screenshot")
        .and_then(|i| args.get(i + 1))
        .map(PathBuf::from);
    let quiet = screenshot.is_some();
    let app_icon = eframe::icon_data::from_png_bytes(include_bytes!("../assets/app-icon.png"))
        .expect("the bundled app icon is a valid PNG");
    #[allow(unused_mut)]
    let mut viewport = ViewportBuilder::default()
        .with_inner_size(if args.iter().any(|a| a == "--compact") {
            [900., 600.]
        } else {
            [1280., 800.]
        })
        .with_min_inner_size([480., 300.])
        .with_title("Qwerti Viewer")
        .with_icon(app_icon)
        .with_active(!quiet);
    #[cfg(target_os = "windows")]
    if quiet {
        viewport = viewport.with_window_level(WindowLevel::AlwaysOnBottom);
    }
    let mut options = eframe::NativeOptions {
        viewport,
        vsync: true,
        ..Default::default()
    };
    #[cfg(target_os = "macos")]
    {
        use winit::platform::macos::EventLoopBuilderExtMacOS;
        options.event_loop_builder = Some(Box::new(move |builder| {
            if quiet {
                builder.with_activate_ignoring_other_apps(false);
            }
        }));
    }
    eframe::run_native(
        "Qwerti Viewer",
        options,
        Box::new(move |cc| Ok(Box::new(Monitor::new(cc, screenshot)))),
    )
}
