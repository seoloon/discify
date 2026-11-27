// SPDX-License-Identifier: GPL-3.0-only
//! Prints every SMTC snapshot: `cargo run --example smtc_dump`.
use discify::media;

fn main() {
    let (tx, rx) = std::sync::mpsc::channel();
    media::spawn(tx);
    for s in rx {
        let track = s.track.as_ref().map_or("<no track>".into(), |t| {
            let cover = t.cover.as_ref().map_or(0, Vec::len);
            format!("{} - {} [{}] {:.1}s/{:.1}s cover={cover}B", t.title, t.artist, t.album, s.position.as_secs_f32(), t.duration.as_secs_f32())
        });
        println!("{track} playing={} source={:?} pid={:?}", s.playing, s.source, s.source_pid);
    }
}
