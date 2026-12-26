use crate::*;
use std::io::BufRead;
use std::time::Instant;

// Opt-in only: never stores a supplied address or camera imagery on disk.
#[test]
#[ignore = "requires an authorized camera address on standard input"]
fn supplied_camera_plays_in_grid() {
    let mut address = String::new();
    std::io::stdin()
        .lock()
        .read_line(&mut address)
        .expect("read camera address from standard input");
    let address = store::validate_address(&address).expect("valid stream address");
    let ctx = Context::default();
    ctx.set_theme(ThemePreference::Dark);
    let feed = stream::Feed::start(address, ctx.clone()).expect("video engine is available");
    let id = "temporary-live-test".to_string();
    let mut app = Monitor {
        settings: Settings {
            cameras: vec![Camera {
                id: id.clone(),
                name: "Camera test".into(),
                location: "Temporary test".into(),
            }],
            columns: 2,
            ..Default::default()
        },
        feeds: HashMap::from([(id.clone(), feed)]),
        errors: HashMap::new(),
        demo: false,
        paused: false,
        columns: 2,
        focus: None,
        form: None,
        help: false,
        manage: false,
        #[cfg(target_os = "macos")]
        menu: None,
        remove: None,
        toast: String::new(),
        screenshot: None,
        frames: 0,
        fullscreen: false,
        last_native_fullscreen: false,
    };
    let deadline = Instant::now() + Duration::from_secs(22);
    let mut live_renders = 0;
    let mut video_uploads = 0;
    let mut first_live = None;
    while Instant::now() < deadline {
        let output = ctx.run(
            RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1200., 800.))),
                ..Default::default()
            },
            |ctx| {
                for (id, feed) in app.feeds.iter_mut() {
                    feed.update(ctx, id);
                }
                app.show_workspace(ctx);
            },
        );
        let feed = app.feeds.get(&id).unwrap();
        if feed.is_live() && feed.texture.is_some() && feed.has_frame {
            assert!(
                !output.shapes.is_empty(),
                "grid renders the live video tile"
            );
            live_renders += 1;
            let video_id = feed.texture.as_ref().unwrap().id();
            if output
                .textures_delta
                .set
                .iter()
                .any(|(id, _)| *id == video_id)
            {
                video_uploads += 1;
            }
            let started = first_live.get_or_insert_with(Instant::now);
            if started.elapsed() >= Duration::from_secs(3) {
                break;
            }
        }
        std::thread::sleep(Duration::from_millis(80));
    }
    assert!(
        live_renders >= 10,
        "camera must decode, upload video textures and render live in the grid"
    );
    assert!(
        video_uploads >= 10,
        "live camera must keep supplying fresh video textures"
    );
    app.feeds.clear();
    println!("Live camera test passed: decoded video, uploaded textures, rendered the grid for 3 seconds and stopped playback.");
}
