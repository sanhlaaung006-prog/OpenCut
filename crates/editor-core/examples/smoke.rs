//! Smoke run: build a tiny timeline, split it, print the result.
//! `cargo run --example smoke --release`
use editor_core::{format_timecode, ClipSpec, Timeline, TrackKind};

fn main() {
    let mut tl = Timeline::new(30);
    let v = tl.add_track(TrackKind::Video, "V1");
    let a = tl.add_track(TrackKind::Audio, "A1");
    tl.add_clip(ClipSpec::new(v, 1, 0, 6_000_000)).unwrap();
    tl.add_clip({
        let mut s = ClipSpec::new(v, 2, 6_000_000, 6_000_000);
        s.source_in_us = 1_000_000;
        s
    })
    .unwrap();
    tl.add_clip(ClipSpec::new(a, 9, 0, 12_000_000)).unwrap();

    let split = tl.split_at(4_000_000);
    println!("split_at(4s) -> {split} clip(s), total clips: {}", tl.clip_count());
    println!(
        "duration: {} us = {}",
        tl.duration_us(),
        format_timecode(tl.duration_us(), tl.fps)
    );
    for c in tl.clips() {
        println!(
            "  clip {} track {} start {} dur {} ({}..{})",
            c.id,
            c.track_id,
            format_timecode(c.start_us, tl.fps),
            format_timecode(c.duration_us, tl.fps),
            c.start_us,
            c.end_us()
        );
    }
    assert_eq!(tl.duration_us(), 12_000_000);
    assert_eq!(split, 2); // video clip 1 and the audio bed both cross 4s... audio starts 0..12s, video 0..6s
    println!("SMOKE OK");
}
