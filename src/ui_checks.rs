use crate::*;
fn monitor() -> Monitor {
    Monitor {
        settings: Settings::default(),
        feeds: HashMap::new(),
        errors: HashMap::new(),
        demo: true,
        paused: false,
        columns: 0,
        focus: None,
        form: None,
        help: false,
        manage: false,
        remove: None,
        toast: String::new(),
        screenshot: Some(PathBuf::from("unused.png")),
        frames: 0,
        fullscreen: false,
        last_native_fullscreen: false,
        #[cfg(target_os = "macos")]
        menu: None,
    }
}
fn labels(output: &FullOutput) -> Vec<String> {
    output
        .shapes
        .iter()
        .filter_map(|shape| match &shape.shape {
            epaint::Shape::Text(text) => Some(text.galley.text().to_owned()),
            _ => None,
        })
        .collect()
}
fn render(ctx: &Context, app: &mut Monitor, events: Vec<Event>) -> FullOutput {
    ctx.run(
        RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(900., 600.))),
            events,
            ..Default::default()
        },
        |ctx| {
            app.handle_view_controls(ctx);
            app.show_workspace(ctx);
        },
    )
}
#[test]
fn the_camera_window_has_no_headings_navigation_or_buttons_in_either_appearance() {
    for appearance in [Appearance::Light, Appearance::Dark] {
        let ctx = Context::default();
        appearance::configure(&ctx, appearance);
        let mut app = monitor();
        for fullscreen in [false, true] {
            app.fullscreen = fullscreen;
            let output = render(&ctx, &mut app, vec![]);
            let text = labels(&output);
            assert_eq!(text, vec!["SAMPLE"; 4]);
            assert!(!output.shapes.is_empty());
        }
    }
}
#[test]
#[cfg(target_os = "macos")]
fn menu_commands_open_forms_change_the_view_and_keep_appearance_controls_available() {
    use native_menu::Action;
    let ctx = Context::default();
    appearance::configure(&ctx, Appearance::Automatic);
    let mut app = monitor();
    app.menu_action(Action::Add, &ctx);
    render(&ctx, &mut app, vec![]); // egui measures a newly opened window before painting it.
    let output = render(&ctx, &mut app, vec![]);
    assert!(labels(&output).iter().any(|text| text == "Stream address"));
    assert!(app.form.is_some());
    app.menu_action(Action::Manage, &ctx);
    assert!(app.manage && app.form.is_none());
    app.menu_action(Action::Dark, &ctx);
    assert_eq!(ctx.theme(), Theme::Dark);
    app.menu_action(Action::Light, &ctx);
    assert_eq!(ctx.theme(), Theme::Light);
    app.menu_action(Action::Automatic, &ctx);
    assert_eq!(app.settings.appearance, Appearance::Automatic);
    app.menu_action(Action::ThreeColumns, &ctx);
    assert_eq!(app.columns, 3);
    app.menu_action(Action::AutoLayout, &ctx);
    assert_eq!(app.columns, 0);
    app.menu_action(Action::Pause, &ctx);
    assert!(app.paused);
    app.menu_action(Action::Pause, &ctx);
    assert!(!app.paused);
    app.menu_action(Action::Fullscreen, &ctx);
    assert!(app.fullscreen && !app.manage);
    app.focus = Some(2);
    let escape = || Event::Key {
        key: Key::Escape,
        physical_key: Some(Key::Escape),
        pressed: true,
        repeat: false,
        modifiers: Modifiers::NONE,
    };
    render(&ctx, &mut app, vec![escape()]);
    assert!(app.focus.is_none() && app.fullscreen);
    render(
        &ctx,
        &mut app,
        vec![Event::Key {
            key: Key::Escape,
            physical_key: Some(Key::Escape),
            pressed: false,
            repeat: false,
            modifiers: Modifiers::NONE,
        }],
    );
    render(&ctx, &mut app, vec![escape()]);
    assert!(!app.fullscreen);
}
