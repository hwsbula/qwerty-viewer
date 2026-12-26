use egui::{ColorImage, Context, TextureHandle, TextureOptions};
use std::{
    io::Read,
    path::PathBuf,
    process::{Child, Command, Stdio},
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc, Mutex,
    },
    thread,
    time::{Duration, Instant},
};

pub const W: usize = 960;
pub const H: usize = 540;
struct Shared {
    child: Mutex<Option<Child>>,
    frame: Mutex<Option<Vec<u8>>>,
    status: Mutex<String>,
    last_frame: Mutex<Instant>,
    stop: AtomicBool,
}
pub struct Feed {
    shared: Arc<Shared>,
    pub texture: Option<TextureHandle>,
    pub has_frame: bool,
}
pub fn decoder_path() -> Option<PathBuf> {
    let exe = std::env::current_exe().ok()?;
    let candidates = [
        exe.parent()?.join("ffmpeg"),
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("runtime/ffmpeg"),
        PathBuf::from("/opt/homebrew/bin/ffmpeg"),
        PathBuf::from("/usr/local/bin/ffmpeg"),
    ];
    candidates.into_iter().find(|p| p.is_file())
}
impl Feed {
    pub fn start(address: String, ctx: Context) -> Result<Self, String> {
        let decoder =
            decoder_path().ok_or("Video engine is missing. Reinstall the complete Mac app.")?;
        let shared = Arc::new(Shared {
            child: Mutex::new(None),
            frame: Mutex::new(None),
            status: Mutex::new("Connecting…".into()),
            last_frame: Mutex::new(Instant::now()),
            stop: AtomicBool::new(false),
        });
        let s = shared.clone();
        thread::spawn(move || {
            while !s.stop.load(Ordering::Relaxed) {
                *s.status.lock().unwrap() = "Connecting…".into();
                *s.last_frame.lock().unwrap() = Instant::now();
                let mut command = Command::new(&decoder);
                command.args(["-hide_banner", "-loglevel", "error", "-nostdin"]);
                if address.starts_with("rtsp://") || address.starts_with("rtsps://") {
                    // RTSP handles its sockets in the demuxer, so the generic protocol
                    // rw_timeout option is rejected before it connects to a camera.
                    command.args([
                        "-timeout",
                        "10000000",
                        "-rtsp_transport",
                        "tcp",
                        "-allowed_media_types",
                        "video",
                    ]);
                } else {
                    command.args(["-rw_timeout", "10000000"]);
                }
                command.args(["-i", &address, "-an", "-sn", "-vf", "fps=12,scale=960:540:force_original_aspect_ratio=decrease,pad=960:540:(ow-iw)/2:(oh-ih)/2", "-threads", "2", "-pix_fmt", "rgba", "-f", "rawvideo", "pipe:1"]);
                command
                    .stdin(Stdio::null())
                    .stdout(Stdio::piped())
                    .stderr(Stdio::null());
                if let Ok(mut child) = command.spawn() {
                    let mut output = child.stdout.take().unwrap();
                    *s.child.lock().unwrap() = Some(child);
                    while !s.stop.load(Ordering::Relaxed) {
                        let mut pixels = vec![0; W * H * 4];
                        if output.read_exact(&mut pixels).is_err() {
                            break;
                        }
                        *s.frame.lock().unwrap() = Some(pixels);
                        *s.last_frame.lock().unwrap() = Instant::now();
                        *s.status.lock().unwrap() = "Live".into();
                        ctx.request_repaint();
                    }
                    if let Some(mut child) = s.child.lock().unwrap().take() {
                        let _ = child.kill();
                        let _ = child.wait();
                    }
                }
                if s.stop.load(Ordering::Relaxed) {
                    break;
                }
                *s.status.lock().unwrap() = "Connection lost · retrying…".into();
                ctx.request_repaint();
                for _ in 0..40 {
                    if s.stop.load(Ordering::Relaxed) {
                        break;
                    }
                    thread::sleep(Duration::from_millis(100));
                }
            }
        });
        Ok(Self {
            shared,
            texture: None,
            has_frame: false,
        })
    }
    pub fn update(&mut self, ctx: &Context, id: &str) {
        if let Some(bytes) = self.shared.frame.lock().unwrap().take() {
            let image = ColorImage::from_rgba_unmultiplied([W, H], &bytes);
            if let Some(texture) = &mut self.texture {
                texture.set(image, TextureOptions::LINEAR);
            } else {
                self.texture = Some(ctx.load_texture(id, image, TextureOptions::LINEAR));
            }
            self.has_frame = true;
        }
        // Kill a stalled read so the worker can reconnect instead of showing a stale frame as live.
        if self.shared.last_frame.lock().unwrap().elapsed() > Duration::from_secs(18) {
            *self.shared.status.lock().unwrap() = "Connection lost · retrying…".into();
            if let Some(child) = self.shared.child.lock().unwrap().as_mut() {
                let _ = child.kill();
            }
        }
    }
    pub fn status(&self) -> String {
        self.shared.status.lock().unwrap().clone()
    }
    pub fn is_live(&self) -> bool {
        self.status() == "Live"
            && self.shared.last_frame.lock().unwrap().elapsed() < Duration::from_secs(5)
    }
}
impl Drop for Feed {
    fn drop(&mut self) {
        self.shared.stop.store(true, Ordering::Relaxed);
        if let Some(mut child) = self.shared.child.lock().unwrap().take() {
            let _ = child.kill();
            let _ = child.wait();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{Read, Write};
    use std::net::TcpListener;
    #[test]
    fn rtsp_connection_reaches_server() {
        // The former generic timeout flag failed before sending any RTSP request.
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = format!("rtsp://{}/stream1", listener.local_addr().unwrap());
        listener.set_nonblocking(true).unwrap();
        let server = thread::spawn(move || {
            let deadline = Instant::now() + Duration::from_secs(5);
            while Instant::now() < deadline {
                if let Ok((mut socket, _)) = listener.accept() {
                    socket
                        .set_read_timeout(Some(Duration::from_secs(2)))
                        .unwrap();
                    let mut request = [0; 2048];
                    let n = socket.read(&mut request).unwrap_or(0);
                    return String::from_utf8_lossy(&request[..n]).starts_with("OPTIONS rtsp://");
                }
                thread::sleep(Duration::from_millis(10));
            }
            false
        });
        let feed = Feed::start(address, Context::default()).unwrap();
        let received_request = server.join().unwrap();
        drop(feed);
        assert!(
            received_request,
            "decoder must send an RTSP request instead of rejecting its options"
        );
    }

    #[test]
    fn decodes_two_http_feeds_and_stops_children() {
        let listener = TcpListener::bind("127.0.0.1:0").expect("local stream fixture listener");
        let address = format!("http://{}/camera.ts", listener.local_addr().unwrap());
        listener.set_nonblocking(true).unwrap();
        let server = thread::spawn(move || {
            let deadline = Instant::now() + Duration::from_secs(12);
            let mut served = 0;
            while served < 2 && Instant::now() < deadline {
                if let Ok((mut socket, _)) = listener.accept() {
                    socket
                        .set_read_timeout(Some(Duration::from_secs(2)))
                        .unwrap();
                    socket
                        .set_write_timeout(Some(Duration::from_secs(2)))
                        .unwrap();
                    let mut request = [0; 2048];
                    let _ = socket.read(&mut request);
                    let data = include_bytes!("../tests/pattern.ts");
                    let header=format!("HTTP/1.1 200 OK\r\nContent-Type: video/mp2t\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",data.len());
                    let _ = socket.write_all(header.as_bytes());
                    let _ = socket.write_all(data);
                    served += 1;
                } else {
                    thread::sleep(Duration::from_millis(10));
                }
            }
            served
        });
        let a = Feed::start(address.clone(), Context::default()).unwrap();
        let b = Feed::start(address, Context::default()).unwrap();
        let deadline = Instant::now() + Duration::from_secs(12);
        while Instant::now() < deadline
            && (a.shared.frame.lock().unwrap().is_none()
                || b.shared.frame.lock().unwrap().is_none())
        {
            thread::sleep(Duration::from_millis(30));
        }
        for feed in [&a, &b] {
            let frame = feed.shared.frame.lock().unwrap();
            let frame = frame.as_ref().expect("decoded video pixels");
            assert_eq!(frame.len(), W * H * 4);
            assert!(frame.chunks_exact(4).any(|p| p[0] > 150));
        }
        let sa = a.shared.clone();
        let sb = b.shared.clone();
        drop(a);
        drop(b);
        assert!(sa.stop.load(Ordering::Relaxed) && sb.stop.load(Ordering::Relaxed));
        assert!(sa.child.lock().unwrap().is_none() && sb.child.lock().unwrap().is_none());
        assert_eq!(server.join().unwrap(), 2);
    }
}
