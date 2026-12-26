# Third-party software

The Qwerti Viewer interface and illustrated sample scenes are original. No sample scene is a live camera or photograph.

Video decoding uses FFmpeg 9.1 (LGPL 2.1 or later) as a separate executable, compiled from the unmodified official release at https://ffmpeg.org/releases/ffmpeg-9.1.tar.xz . GPL, nonfree, and external codec libraries are not enabled. The exact source archive and build recipe accompany the application in Contents/Resources. FFmpeg source and licenses are also included in the development project. The only binary change after compilation is an ad-hoc code signature. Build configuration is available by running the bundled ffmpeg with -buildconf. The executable is statically linked to FFmpeg libraries and dynamically linked to macOS system frameworks.

The Rust interface uses eframe/egui (MIT OR Apache-2.0), winit (Apache-2.0), image (MIT OR Apache-2.0), serde/serde_json (MIT OR Apache-2.0), url (MIT OR Apache-2.0), security-framework (MIT OR Apache-2.0), objc2/objc2-app-kit/objc2-foundation (MIT) and their dependencies. Exact versions are in Cargo.lock. Their notices are included in licenses/rust. Default egui fonts include Ubuntu and Hack; their licenses are retained with the Rust sources and notices.
