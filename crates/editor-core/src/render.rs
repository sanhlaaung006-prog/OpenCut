//! Headless software renderer + export planning.
//!
//! `render_frame` composites the active clips into an RGBA framebuffer:
//! video = media colour (real decode is the platform unit), text/sticker =
//! centred bar placeholders (real text raster is the platform unit).
//! Keyframed opacity/scale/offset are sampled per clip. This gives the
//! mobile UI a testable, dependency-free frame source today and the exact
//! seam where GPU compositing plugs in later.

use crate::{Clip, TimeUs, Timeline, TrackKind};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SampledClip {
    pub opacity_milli: u32,
    pub scale_milli: u32,
    pub offset_x_milli: i32,
    pub offset_y_milli: i32,
}

fn interp(at: i64, bt: i64, av: i64, bv: i64, t: i64) -> i64 {
    if bt <= at {
        return bv;
    }
    av + (bv - av) * (t - at) / (bt - at)
}

/// Opacity/scale/offset at time `t`: clip defaults, overridden by keyframes
/// (linear between neighbours, clamped outside the keyframe range).
pub fn sample_clip(clip: &Clip, t: TimeUs) -> SampledClip {
    if clip.keyframes.is_empty() {
        return SampledClip {
            opacity_milli: clip.opacity_milli,
            scale_milli: 1000,
            offset_x_milli: 0,
            offset_y_milli: 0,
        };
    }
    let mut kfs: Vec<_> = clip.keyframes.iter().collect();
    kfs.sort_by_key(|k| k.time_us);
    let pick = |k: &crate::Keyframe| SampledClip {
        opacity_milli: k.opacity_milli,
        scale_milli: k.scale_milli,
        offset_x_milli: k.offset_x_milli,
        offset_y_milli: k.offset_y_milli,
    };
    if t <= kfs[0].time_us {
        return pick(kfs[0]);
    }
    if t >= kfs.last().unwrap().time_us {
        return pick(kfs.last().unwrap());
    }
    for pair in kfs.windows(2) {
        let (a, b) = (pair[0], pair[1]);
        if a.time_us <= t && t <= b.time_us {
            return SampledClip {
                opacity_milli: interp(a.time_us, b.time_us, a.opacity_milli as i64, b.opacity_milli as i64, t)
                    .clamp(0, 1000) as u32,
                scale_milli: interp(a.time_us, b.time_us, a.scale_milli as i64, b.scale_milli as i64, t)
                    .max(0) as u32,
                offset_x_milli: interp(a.time_us, b.time_us, a.offset_x_milli as i64, b.offset_x_milli as i64, t) as i32,
                offset_y_milli: interp(a.time_us, b.time_us, a.offset_y_milli as i64, b.offset_y_milli as i64, t) as i32,
            };
        }
    }
    pick(kfs.last().unwrap())
}

/// Deterministic placeholder colour per media id (splitmix64), kept bright.
pub fn media_color(media_id: u64) -> (u8, u8, u8) {
    let mut x = media_id.wrapping_add(0x9E37_79B9_7F4A_7C15);
    x = (x ^ (x >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    x ^= x >> 31;
    (
        64 + ((x >> 16) as u8 % 160),
        64 + ((x >> 8) as u8 % 160),
        64 + (x as u8 % 160),
    )
}

fn blend_rect(
    frame: &mut [u8],
    w: i64,
    h: i64,
    x0: i64,
    y0: i64,
    rw: i64,
    rh: i64,
    color: (u8, u8, u8),
    alpha_milli: u32,
) {
    let a = alpha_milli.min(1000) as i64;
    if a == 0 || rw <= 0 || rh <= 0 {
        return;
    }
    let xs = x0.max(0);
    let ys = y0.max(0);
    let xe = (x0 + rw).min(w);
    let ye = (y0 + rh).min(h);
    for y in ys..ye {
        for x in xs..xe {
            let i = ((y * w + x) * 4) as usize;
            let srcs = [color.0, color.1, color.2];
            for ch in 0..3 {
                let src = srcs[ch] as i64;
                let dst = frame[i + ch] as i64;
                frame[i + ch] = ((src * a + dst * (1000 - a)) / 1000) as u8;
            }
        }
    }
}

/// Render the timeline at `t` into a packed RGBA8 frame (row-major).
/// Empty background is opaque black.
pub fn render_frame(tl: &Timeline, t: TimeUs, width: u32, height: u32) -> Vec<u8> {
    let (w, h) = (width as i64, height as i64);
    let mut frame = vec![0u8; (w.max(0) * h.max(0) * 4) as usize];
    for px in frame.chunks_exact_mut(4) {
        px[3] = 255;
    }
    if w <= 0 || h <= 0 {
        return frame;
    }
    for clip in tl.clips_at(t) {
        let sampled = sample_clip(clip, t);
        let kind = tl.track(clip.track_id).map(|tr| tr.kind);
        match kind {
            Some(TrackKind::Audio) | None => continue,
            Some(TrackKind::Text) | Some(TrackKind::Sticker) => {
                let pct: i64 = match &clip.text {
                    Some(txt) => ((txt.chars().count() as i64) * 6).clamp(30, 70),
                    None => 30,
                };
                let bw = w * pct / 100;
                let bh = (h * 12 / 100).max(1);
                let bx = (w - bw) / 2 + (sampled.offset_x_milli as i64) * w / 1000;
                let by = (h - bh) / 2 + (sampled.offset_y_milli as i64) * h / 1000;
                let color = if kind == Some(TrackKind::Text) {
                    (240, 240, 240)
                } else {
                    (255, 92, 122)
                };
                blend_rect(&mut frame, w, h, bx, by, bw, bh, color, sampled.opacity_milli);
            }
            Some(TrackKind::Video) => {
                let scale = sampled.scale_milli as i64;
                let vw = (w * scale / 1000).max(0);
                let vh = (h * scale / 1000).max(0);
                let vx = (w - vw) / 2 + (sampled.offset_x_milli as i64) * w / 1000;
                let vy = (h - vh) / 2 + (sampled.offset_y_milli as i64) * h / 1000;
                blend_rect(
                    &mut frame,
                    w,
                    h,
                    vx,
                    vy,
                    vw,
                    vh,
                    media_color(clip.media_id),
                    sampled.opacity_milli,
                );
            }
        }
    }
    frame
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ExportPlan {
    pub width: u32,
    pub height: u32,
    pub fps: u32,
    pub duration_us: TimeUs,
    pub frames: u64,
    /// Rough size estimate at the chosen bitrate (video+audio combined).
    pub estimated_bytes: u64,
}

pub fn export_plan(tl: &Timeline, width: u32, height: u32, fps: u32, bitrate_kbps: u64) -> ExportPlan {
    let fps = if fps == 0 { tl.fps } else { fps };
    let duration_us = tl.duration_us();
    let frames = ((duration_us as i128 * fps as i128 + 999_999) / 1_000_000).max(0) as u64;
    let estimated_bytes = ((duration_us as i128 * bitrate_kbps as i128 * 1000) / 8 / 1_000_000).max(0) as u64;
    ExportPlan {
        width,
        height,
        fps,
        duration_us,
        frames,
        estimated_bytes,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{ClipSpec, Keyframe, TrackKind};

    fn px(frame: &[u8], w: usize, x: usize, y: usize) -> (u8, u8, u8, u8) {
        let i = (y * w + x) * 4;
        (frame[i], frame[i + 1], frame[i + 2], frame[i + 3])
    }

    #[test]
    fn empty_and_video_frames() {
        let mut tl = Timeline::new(30);
        let v = tl.add_track(TrackKind::Video, "V");
        assert_eq!(px(&render_frame(&tl, 0, 64, 64), 64, 32, 32), (0, 0, 0, 255));
        tl.add_clip(ClipSpec::new(v, 42, 0, 5_000_000)).unwrap();
        let f = render_frame(&tl, 1_000_000, 64, 64);
        let (r, g, b) = media_color(42);
        assert_eq!(px(&f, 64, 32, 32), (r, g, b, 255));
        // after the clip ends: black again
        assert_eq!(px(&render_frame(&tl, 9_000_000, 64, 64), 64, 32, 32), (0, 0, 0, 255));
        assert_eq!(f.len(), 64 * 64 * 4);
    }

    #[test]
    fn text_bar_and_keyframe_sampling() {
        let mut tl = Timeline::new(30);
        let t = tl.add_track(TrackKind::Text, "T");
        let mut s = ClipSpec::new(t, 0, 0, 10_000_000);
        s.text = Some("Hello world".into());
        s.keyframes = vec![
            Keyframe { time_us: 0, opacity_milli: 1000, scale_milli: 1000, offset_x_milli: 0, offset_y_milli: 0 },
            Keyframe { time_us: 10_000_000, opacity_milli: 0, scale_milli: 2000, offset_x_milli: 100, offset_y_milli: -100 },
        ];
        let id = tl.add_clip(s).unwrap();
        let clip = tl.clip(id).unwrap();
        let mid = sample_clip(clip, 5_000_000);
        assert_eq!(mid.opacity_milli, 500);
        assert_eq!(mid.scale_milli, 1500);
        assert_eq!(mid.offset_y_milli, -50);
        assert_eq!(sample_clip(clip, -1_000_000).opacity_milli, 1000); // clamped to first
        assert_eq!(sample_clip(clip, 99_000_000).opacity_milli, 0); // clamped to last

        let f = render_frame(&tl, 0, 100, 100);
        assert_eq!(px(&f, 100, 50, 50).0, 240); // inside the bar (opacity 1000)
        assert_eq!(px(&f, 100, 50, 5), (0, 0, 0, 255)); // above the bar
    }

    #[test]
    fn export_plan_math() {
        let mut tl = Timeline::new(30);
        let v = tl.add_track(TrackKind::Video, "V");
        tl.add_clip(ClipSpec::new(v, 1, 0, 12_000_000)).unwrap();
        let plan = export_plan(&tl, 1080, 1920, 0, 8000);
        assert_eq!(plan.fps, 30);
        assert_eq!(plan.frames, 360);
        assert_eq!(plan.estimated_bytes, 12_000_000); // 8 Mbit/s * 12 s / 8
        assert_eq!((plan.width, plan.height), (1080, 1920));
    }
}
