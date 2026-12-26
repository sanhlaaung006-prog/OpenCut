//! editor-core — unit 1 of the mobile-only OpenCut rewrite in Rust.
//!
//! Pure timeline logic: no GUI, no desktop, no I/O. Designed for phones:
//! integer microsecond time (no float drift in the timeline), zero external
//! dependencies, allocations only where the timeline itself grows, and a
//! small null-checked C ABI so Android (NDK) / iOS (Xcode) can link the same
//! core later. See ../README.md in this crate.

use std::ffi::{c_char, CStr};
use std::fmt;

pub mod json;
pub mod project;
pub mod render;

pub use project::{make_captions, waveform_peaks, Caption, MediaItem, MediaKind, Project};
pub use render::{export_plan, media_color, render_frame, sample_clip, ExportPlan, SampledClip};

// ---------------------------------------------------------------- time

pub type TimeUs = i64;
pub const US_PER_SEC: TimeUs = 1_000_000;
pub const MIN_CLIP_US: TimeUs = 10_000; // 10 ms — below this a trim is a mistake

/// `HH:MM:SS:FF` timecode. `fps == 0` means 30. Negative time clamps to 0.
pub fn format_timecode(us: TimeUs, fps: u32) -> String {
    let fps = if fps == 0 { 30 } else { fps } as i128;
    let total_frames = (us.max(0) as i128 * fps) / US_PER_SEC as i128;
    let ff = total_frames % fps;
    let total_secs = total_frames / fps;
    let ss = total_secs % 60;
    let mm = (total_secs / 60) % 60;
    let hh = total_secs / 3600;
    format!("{hh:02}:{mm:02}:{ss:02}:{ff:02}")
}

// ---------------------------------------------------------------- model

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrackKind {
    Video,
    Audio,
    Text,
    Sticker,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Track {
    pub id: u64,
    pub kind: TrackKind,
    pub name: String,
    pub muted: bool,
    pub hidden: bool,
}

/// One animation keyframe (absolute timeline time). Missing fields fall
/// back to the clip's static values when sampled (see `render::sample_clip`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Keyframe {
    pub time_us: TimeUs,
    pub opacity_milli: u32,
    /// 1000 = 1.0x.
    pub scale_milli: u32,
    pub offset_x_milli: i32,
    pub offset_y_milli: i32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Clip {
    pub id: u64,
    pub track_id: u64,
    pub media_id: u64,
    pub start_us: TimeUs,
    pub duration_us: TimeUs,
    pub source_in_us: TimeUs,
    /// `<= 0` = unknown/unbounded source length.
    pub source_duration_us: TimeUs,
    /// 1000 = 1.0x. Must be > 0.
    pub speed_milli: u32,
    /// 1000 = unity. 0..=2000 (allow +6 dB boost, editors do).
    pub volume_milli: u32,
    /// 0..=1000.
    pub opacity_milli: u32,
    pub text: Option<String>,
    pub keyframes: Vec<Keyframe>,
}

impl Clip {
    pub fn end_us(&self) -> TimeUs {
        self.start_us.saturating_add(self.duration_us)
    }
    /// Source timestamp at the clip's tail, honouring speed.
    pub fn source_out_us(&self) -> TimeUs {
        let delta = (self.duration_us as i128 * self.speed_milli as i128 / 1000) as TimeUs;
        self.source_in_us.saturating_add(delta)
    }
}

/// Everything needed to add a clip, without inventing an id.
#[derive(Debug, Clone)]
pub struct ClipSpec {
    pub track_id: u64,
    pub media_id: u64,
    pub start_us: TimeUs,
    pub duration_us: TimeUs,
    pub source_in_us: TimeUs,
    pub source_duration_us: TimeUs,
    pub speed_milli: u32,
    pub volume_milli: u32,
    pub opacity_milli: u32,
    pub text: Option<String>,
    pub keyframes: Vec<Keyframe>,
}

impl ClipSpec {
    pub fn new(track_id: u64, media_id: u64, start_us: TimeUs, duration_us: TimeUs) -> Self {
        Self {
            track_id,
            media_id,
            start_us,
            duration_us,
            source_in_us: 0,
            source_duration_us: 0,
            speed_milli: 1000,
            volume_milli: 1000,
            opacity_milli: 1000,
            text: None,
            keyframes: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrimEdge {
    Head,
    Tail,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Error {
    UnknownTrack(u64),
    UnknownClip(u64),
    Overlap,
    Invalid(&'static str),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::UnknownTrack(id) => write!(f, "unknown track {id}"),
            Error::UnknownClip(id) => write!(f, "unknown clip {id}"),
            Error::Overlap => write!(f, "clip overlaps another clip on the same track"),
            Error::Invalid(m) => write!(f, "invalid clip: {m}"),
        }
    }
}
impl std::error::Error for Error {}

fn ranges_overlap(a_start: TimeUs, a_end: TimeUs, b_start: TimeUs, b_end: TimeUs) -> bool {
    a_start < b_end && b_start < a_end
}

// ---------------------------------------------------------------- timeline

#[derive(Debug, Clone)]
pub struct Timeline {
    pub fps: u32,
    tracks: Vec<Track>,
    clips: Vec<Clip>,
    next_id: u64,
}

impl Timeline {
    pub fn new(fps: u32) -> Self {
        Self {
            fps: if fps == 0 { 30 } else { fps },
            tracks: Vec::new(),
            clips: Vec::new(),
            next_id: 1,
        }
    }

    fn alloc_id(&mut self) -> u64 {
        let id = self.next_id;
        self.next_id = self.next_id.saturating_add(1).max(id + 1);
        id
    }

    pub fn add_track(&mut self, kind: TrackKind, name: impl Into<String>) -> u64 {
        let id = self.alloc_id();
        self.tracks.push(Track {
            id,
            kind,
            name: name.into(),
            muted: false,
            hidden: false,
        });
        id
    }

    pub fn track(&self, id: u64) -> Option<&Track> {
        self.tracks.iter().find(|t| t.id == id)
    }
    pub fn clip(&self, id: u64) -> Option<&Clip> {
        self.clips.iter().find(|c| c.id == id)
    }
    pub fn clip_count(&self) -> usize {
        self.clips.len()
    }
    pub fn tracks(&self) -> &[Track] {
        &self.tracks
    }
    pub fn clips(&self) -> &[Clip] {
        &self.clips
    }

    fn validate_spec(&self, s: &ClipSpec) -> Result<(), Error> {
        if self.track(s.track_id).is_none() {
            return Err(Error::UnknownTrack(s.track_id));
        }
        if s.duration_us < MIN_CLIP_US {
            return Err(Error::Invalid("duration below minimum"));
        }
        if s.start_us < 0 || s.source_in_us < 0 {
            return Err(Error::Invalid("negative start/source_in"));
        }
        if s.speed_milli == 0 {
            return Err(Error::Invalid("speed must be > 0"));
        }
        if s.volume_milli > 2000 || s.opacity_milli > 1000 {
            return Err(Error::Invalid("volume/opacity out of range"));
        }
        if s.source_duration_us > 0 && s.source_in_us >= s.source_duration_us {
            return Err(Error::Invalid("source_in beyond source duration"));
        }
        let end = s.start_us.saturating_add(s.duration_us);
        if self.clips.iter().any(|c| {
            c.track_id == s.track_id && ranges_overlap(s.start_us, end, c.start_us, c.end_us())
        }) {
            return Err(Error::Overlap);
        }
        Ok(())
    }

    pub fn add_clip(&mut self, spec: ClipSpec) -> Result<u64, Error> {
        self.validate_spec(&spec)?;
        let id = self.alloc_id();
        self.clips.push(Clip {
            id,
            track_id: spec.track_id,
            media_id: spec.media_id,
            start_us: spec.start_us,
            duration_us: spec.duration_us,
            source_in_us: spec.source_in_us,
            source_duration_us: spec.source_duration_us,
            speed_milli: spec.speed_milli,
            volume_milli: spec.volume_milli,
            opacity_milli: spec.opacity_milli,
            text: spec.text,
            keyframes: spec.keyframes,
        });
        Ok(id)
    }

    /// End of the last clip on any track, or 0 for an empty timeline.
    pub fn duration_us(&self) -> TimeUs {
        self.clips.iter().map(|c| c.end_us()).max().unwrap_or(0)
    }

    /// All clips covering `t`, ordered by (track, start) — render order.
    pub fn clips_at(&self, t: TimeUs) -> Vec<&Clip> {
        let mut v: Vec<&Clip> = self
            .clips
            .iter()
            .filter(|c| c.start_us <= t && t < c.end_us())
            .collect();
        v.sort_by_key(|c| (c.track_id, c.start_us));
        v
    }

    pub fn active_on_track(&self, track_id: u64, t: TimeUs) -> Option<&Clip> {
        self.clips
            .iter()
            .find(|c| c.track_id == track_id && c.start_us <= t && t < c.end_us())
    }

    /// Split every clip the playhead crosses. Returns how many were split.
    pub fn split_at(&mut self, t: TimeUs) -> usize {
        let crossing: Vec<Clip> = self
            .clips
            .iter()
            .filter(|c| c.start_us < t && t < c.end_us())
            .cloned()
            .collect();
        let mut count = 0;
        for orig in crossing {
            let Some(pos) = self.clips.iter().position(|c| c.id == orig.id) else {
                continue;
            };
            let left_dur = t - orig.start_us;
            let right_src_in = orig.source_in_us
                + (left_dur as i128 * orig.speed_milli as i128 / 1000) as TimeUs;
            self.clips[pos].duration_us = left_dur;
            let new_id = self.alloc_id();
            self.clips.insert(
                pos + 1,
                Clip {
                    id: new_id,
                    duration_us: orig.duration_us - left_dur,
                    start_us: t,
                    source_in_us: right_src_in,
                    ..orig
                },
            );
            count += 1;
        }
        count
    }

    /// Trim one edge by `delta_us` (positive grows the clip). Clamped to the
    /// timeline start (0), the minimum clip length, the available source
    /// head, and `source_duration_us` when known. Returns the applied delta.
    pub fn trim(&mut self, clip_id: u64, edge: TrimEdge, delta_us: TimeUs) -> Result<TimeUs, Error> {
        let c = self
            .clips
            .iter_mut()
            .find(|c| c.id == clip_id)
            .ok_or(Error::UnknownClip(clip_id))?;
        match edge {
            TrimEdge::Head => {
                let mut d = delta_us.clamp(-c.start_us, c.duration_us - MIN_CLIP_US);
                let max_back = (c.source_in_us as i128 * 1000 / c.speed_milli.max(1) as i128) as TimeUs;
                d = d.max(-max_back);
                c.start_us += d;
                c.duration_us -= d;
                c.source_in_us += (d as i128 * c.speed_milli as i128 / 1000) as TimeUs;
                Ok(d)
            }
            TrimEdge::Tail => {
                let mut new_dur = (c.duration_us + delta_us).max(MIN_CLIP_US);
                if c.source_duration_us > 0 && c.speed_milli > 0 {
                    let max_dur = ((c.source_duration_us - c.source_in_us) as i128 * 1000
                        / c.speed_milli as i128) as TimeUs;
                    if max_dur >= MIN_CLIP_US {
                        new_dur = new_dur.min(max_dur);
                    }
                }
                let applied = new_dur - c.duration_us;
                c.duration_us = new_dur;
                Ok(applied)
            }
        }
    }

    /// Move a clip, rejecting overlaps (timeline left unchanged on error).
    pub fn move_clip(&mut self, clip_id: u64, new_start_us: TimeUs) -> Result<(), Error> {
        let (track_id, dur) = {
            let c = self
                .clip(clip_id)
                .ok_or(Error::UnknownClip(clip_id))?;
            (c.track_id, c.duration_us)
        };
        let new_start = new_start_us.max(0);
        let new_end = new_start.saturating_add(dur);
        if self.clips.iter().any(|c| {
            c.id != clip_id
                && c.track_id == track_id
                && ranges_overlap(new_start, new_end, c.start_us, c.end_us())
        }) {
            return Err(Error::Overlap);
        }
        if let Some(c) = self.clips.iter_mut().find(|c| c.id == clip_id) {
            c.start_us = new_start;
        }
        Ok(())
    }

    /// Duplicate a clip right after its own end. Errors if that spot is taken.
    pub fn duplicate_clip(&mut self, clip_id: u64) -> Result<u64, Error> {
        let src = self
            .clip(clip_id)
            .ok_or(Error::UnknownClip(clip_id))?
            .clone();
        let spec = ClipSpec {
            track_id: src.track_id,
            media_id: src.media_id,
            start_us: src.end_us(),
            duration_us: src.duration_us,
            source_in_us: src.source_in_us,
            source_duration_us: src.source_duration_us,
            speed_milli: src.speed_milli,
            volume_milli: src.volume_milli,
            opacity_milli: src.opacity_milli,
            text: src.text.clone(),
            keyframes: src.keyframes.clone(),
        };
        // add_clip validates overlap against the (possibly occupied) target slot.
        self.add_clip(spec)
    }

    /// Delete a clip. With `ripple`, later clips on the same track shift left
    /// by the removed duration (gap closed), like pro editors' ripple delete.
    pub fn delete_clip(&mut self, clip_id: u64, ripple: bool) -> Result<(), Error> {
        let pos = self
            .clips
            .iter()
            .position(|c| c.id == clip_id)
            .ok_or(Error::UnknownClip(clip_id))?;
        let removed = self.clips.remove(pos);
        if ripple {
            for c in self.clips.iter_mut() {
                if c.track_id == removed.track_id && c.start_us > removed.start_us {
                    c.start_us = (c.start_us - removed.duration_us).max(0);
                }
            }
        }
        Ok(())
    }
}

// ---------------------------------------------------------------- easing / transitions

/// Integer smoothstep, 0..=1000 → 0..=1000. Monotonic, 0 at 0, 1000 at 1000.
pub fn smoothstep_milli(p: i64) -> i64 {
    let p = p.clamp(0, 1000) as i128;
    (p * p * (3000 - 2 * p) / 1_000_000) as i64
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransitionKind {
    None,
    Fade,
    Zoom,
    SlideUp,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TransitionFrame {
    pub alpha_milli: u32,
    /// 1000 = 1.0x scale.
    pub scale_milli: u32,
    /// Milli-units of container height (1000 = one full height below).
    pub offset_y_milli: i32,
}

/// Frame state at `progress_milli` (0..=1000) into a transition.
pub fn transition_frame(kind: TransitionKind, progress_milli: i64) -> TransitionFrame {
    let s = smoothstep_milli(progress_milli);
    match kind {
        TransitionKind::None => TransitionFrame {
            alpha_milli: 1000,
            scale_milli: 1000,
            offset_y_milli: 0,
        },
        TransitionKind::Fade => TransitionFrame {
            alpha_milli: s as u32,
            scale_milli: 1000,
            offset_y_milli: 0,
        },
        TransitionKind::Zoom => TransitionFrame {
            alpha_milli: s as u32,
            scale_milli: (800 + 200 * s / 1000) as u32,
            offset_y_milli: 0,
        },
        TransitionKind::SlideUp => TransitionFrame {
            alpha_milli: s as u32,
            scale_milli: 1000,
            offset_y_milli: (1000 - s) as i32,
        },
    }
}

/// Largest `aspect_w:aspect_h` rect fitting the container, centred
/// (letterbox/pillarbox). Zero sizes return the container at the origin.
pub fn aspect_fit(cw: i64, ch: i64, aw: i64, ah: i64) -> (i64, i64, i64, i64) {
    if cw <= 0 || ch <= 0 {
        return (0, 0, cw.max(0), ch.max(0));
    }
    if aw <= 0 || ah <= 0 {
        return (0, 0, cw, ch);
    }
    let (w, h) = if cw as i128 * ah as i128 <= ch as i128 * aw as i128 {
        (cw, cw * ah / aw)
    } else {
        (ch * aw / ah, ch)
    };
    ((cw - w) / 2, (ch - h) / 2, w, h)
}

// ---------------------------------------------------------------- C ABI (mobile FFI)

/// Every entry point null-checks its pointer: mobile hosts pass whatever
/// they pass, the core must never crash the host app.
#[no_mangle]
pub extern "C" fn editor_core_version() -> *const c_char {
    b"0.1.0\0".as_ptr() as *const c_char
}

#[no_mangle]
pub extern "C" fn timeline_new(fps: u32) -> *mut Timeline {
    Box::into_raw(Box::new(Timeline::new(fps)))
}

/// # Safety
/// `tl` must come from `timeline_new` (or be null). The caller owns it.
#[no_mangle]
pub unsafe extern "C" fn timeline_free(tl: *mut Timeline) {
    if !tl.is_null() {
        drop(Box::from_raw(tl));
    }
}

fn track_kind_from_i32(kind: i32) -> TrackKind {
    match kind {
        1 => TrackKind::Audio,
        2 => TrackKind::Text,
        3 => TrackKind::Sticker,
        _ => TrackKind::Video,
    }
}

/// # Safety
/// `tl` from `timeline_new`; `name` a valid C string or null.
/// Returns the new track id, or -1 on null timeline.
#[no_mangle]
pub unsafe extern "C" fn timeline_add_track(tl: *mut Timeline, kind: i32, name: *const c_char) -> i64 {
    if tl.is_null() {
        return -1;
    }
    let name: String = if name.is_null() {
        String::new()
    } else {
        CStr::from_ptr(name).to_string_lossy().into_owned()
    };
    (*tl).add_track(track_kind_from_i32(kind), name) as i64
}

/// Returns the new clip id (> 0), or -1 on any error/null timeline.
#[no_mangle]
pub extern "C" fn timeline_add_clip(
    tl: *mut Timeline,
    track_id: u64,
    media_id: u64,
    start_us: i64,
    duration_us: i64,
    source_in_us: i64,
) -> i64 {
    if tl.is_null() {
        return -1;
    }
    let mut spec = ClipSpec::new(track_id, media_id, start_us, duration_us);
    spec.source_in_us = source_in_us;
    // SAFETY: tl non-null checked; caller contract as above.
    match unsafe { &mut *tl }.add_clip(spec) {
        Ok(id) => id as i64,
        Err(_) => -1,
    }
}

#[no_mangle]
pub extern "C" fn timeline_duration_us(tl: *const Timeline) -> i64 {
    if tl.is_null() {
        0
    } else {
        unsafe { &*tl }.duration_us()
    }
}

/// Returns clips split (0 if none crossed the playhead), -1 on null.
#[no_mangle]
pub extern "C" fn timeline_split_at(tl: *mut Timeline, t_us: i64) -> i32 {
    if tl.is_null() {
        -1
    } else {
        unsafe { &mut *tl }.split_at(t_us) as i32
    }
}

/// Returns 0 on success, -1 on error/null.
#[no_mangle]
pub extern "C" fn timeline_delete_clip(tl: *mut Timeline, clip_id: u64, ripple: i32) -> i32 {
    if tl.is_null() {
        return -1;
    }
    match unsafe { &mut *tl }.delete_clip(clip_id, ripple != 0) {
        Ok(()) => 0,
        Err(_) => -1,
    }
}

// ---------------------------------------------------------------- tests

#[cfg(test)]
mod tests {
    use super::*;

    fn spec(track: u64, start: TimeUs, dur: TimeUs) -> ClipSpec {
        ClipSpec::new(track, 42, start, dur)
    }

    fn sample() -> (Timeline, u64, u64) {
        let mut tl = Timeline::new(30);
        let v = tl.add_track(TrackKind::Video, "V1");
        let a = tl.add_track(TrackKind::Audio, "A1");
        (tl, v, a)
    }

    #[test]
    fn add_and_duration_and_clips_at() {
        let (mut tl, v, a) = sample();
        let c1 = tl.add_clip(spec(v, 0, 5_000_000)).unwrap();
        tl.add_clip(spec(v, 6_000_000, 4_000_000)).unwrap();
        tl.add_clip(spec(a, 0, 10_000_000)).unwrap();
        assert_eq!(tl.duration_us(), 10_000_000);
        assert_eq!(tl.clips_at(2_000_000).len(), 2);
        assert_eq!(tl.active_on_track(v, 2_000_000).unwrap().id, c1);
        assert!(tl.active_on_track(v, 5_500_000).is_none()); // the gap
        assert!(tl.clips_at(50_000_000).is_empty());
    }

    #[test]
    fn overlap_and_invalid_rejected_atomically() {
        let (mut tl, v, _) = sample();
        tl.add_clip(spec(v, 0, 5_000_000)).unwrap();
        assert_eq!(tl.add_clip(spec(v, 4_000_000, 2_000_000)), Err(Error::Overlap));
        assert_eq!(tl.clip_count(), 1);
        assert_eq!(tl.add_clip(spec(999, 9_000_000, 1_000_000)), Err(Error::UnknownTrack(999)));
        let mut bad = spec(v, 9_000_000, 1_000_000);
        bad.speed_milli = 0;
        assert!(matches!(tl.add_clip(bad), Err(Error::Invalid(_))));
        let mut bad2 = spec(v, 9_000_000, 5_000); // below MIN_CLIP_US
        bad2.track_id = v;
        assert!(tl.add_clip(bad2).is_err());
    }

    #[test]
    fn split_at_playhead_respects_speed() {
        let (mut tl, v, _) = sample();
        let mut s = spec(v, 0, 10_000_000);
        s.speed_milli = 2000;
        let c = tl.add_clip(s).unwrap();
        assert_eq!(tl.split_at(4_000_000), 1);
        assert_eq!(tl.clip_count(), 2);
        let left = tl.clip(c).unwrap();
        assert_eq!(left.duration_us, 4_000_000);
        let right = tl.clips().iter().find(|x| x.id != c).unwrap();
        assert_eq!(right.start_us, 4_000_000);
        assert_eq!(right.source_in_us, 8_000_000); // 4s at 2x = 8s of source
        assert_eq!(right.source_out_us(), 20_000_000);
        assert_eq!(tl.split_at(4_000_000), 0); // on the cut: nothing crosses
    }

    #[test]
    fn trim_head_clamps_to_zero_and_source() {
        let (mut tl, v, _) = sample();
        let mut s = spec(v, 5_000_000, 5_000_000);
        s.source_in_us = 2_000_000;
        let c = tl.add_clip(s).unwrap();
        // try to head-trim 10s: clamped by source head (2s) first
        let applied = tl.trim(c, TrimEdge::Head, -10_000_000).unwrap();
        assert_eq!(applied, -2_000_000);
        let clip = tl.clip(c).unwrap();
        assert_eq!(clip.start_us, 3_000_000);
        assert_eq!(clip.source_in_us, 0);
        assert_eq!(clip.duration_us, 7_000_000);
    }

    #[test]
    fn trim_tail_clamps_to_source_duration_and_minimum() {
        let (mut tl, v, _) = sample();
        let mut s = spec(v, 0, 5_000_000);
        s.source_duration_us = 8_000_000;
        let c = tl.add_clip(s).unwrap();
        tl.trim(c, TrimEdge::Tail, 100_000_000).unwrap();
        assert_eq!(tl.clip(c).unwrap().duration_us, 8_000_000);
        tl.trim(c, TrimEdge::Tail, -100_000_000).unwrap();
        assert_eq!(tl.clip(c).unwrap().duration_us, MIN_CLIP_US);
    }

    #[test]
    fn move_rejects_overlap_and_keeps_position() {
        let (mut tl, v, _) = sample();
        let c1 = tl.add_clip(spec(v, 0, 5_000_000)).unwrap();
        let c2 = tl.add_clip(spec(v, 6_000_000, 4_000_000)).unwrap();
        assert_eq!(tl.move_clip(c2, 4_000_000), Err(Error::Overlap));
        assert_eq!(tl.clip(c2).unwrap().start_us, 6_000_000);
        tl.move_clip(c2, 20_000_000).unwrap();
        assert_eq!(tl.clip(c2).unwrap().start_us, 20_000_000);
        assert!(tl.clip(c1).is_some());
    }

    #[test]
    fn duplicate_places_after_end_and_checks_slot() {
        let (mut tl, v, _) = sample();
        let c1 = tl.add_clip(spec(v, 0, 5_000_000)).unwrap();
        let c2 = tl.add_clip(spec(v, 5_000_000, 5_000_000)).unwrap();
        assert_eq!(tl.duplicate_clip(c1), Err(Error::Overlap)); // slot taken by c2
        tl.delete_clip(c2, false).unwrap();
        let dup = tl.duplicate_clip(c1).unwrap();
        assert_eq!(tl.clip(dup).unwrap().start_us, 5_000_000);
    }

    #[test]
    fn ripple_delete_shifts_same_track_only() {
        let (mut tl, v, a) = sample();
        let c1 = tl.add_clip(spec(v, 0, 5_000_000)).unwrap();
        let c2 = tl.add_clip(spec(v, 5_000_000, 5_000_000)).unwrap();
        let c3 = tl.add_clip(spec(v, 10_000_000, 5_000_000)).unwrap();
        let a1 = tl.add_clip(spec(a, 10_000_000, 5_000_000)).unwrap();
        tl.delete_clip(c2, true).unwrap();
        assert_eq!(tl.clip(c3).unwrap().start_us, 5_000_000); // closed the gap
        assert_eq!(tl.clip(a1).unwrap().start_us, 10_000_000); // other track untouched
        tl.delete_clip(c1, false).unwrap();
        assert_eq!(tl.clip(c3).unwrap().start_us, 5_000_000); // no ripple: gap stays
        assert_eq!(tl.delete_clip(999, false), Err(Error::UnknownClip(999)));
    }

    #[test]
    fn timecode_format() {
        assert_eq!(format_timecode(0, 30), "00:00:00:00");
        assert_eq!(format_timecode(1_500_000, 30), "00:00:01:15");
        assert_eq!(format_timecode(3_723_000_000, 30), "01:02:03:00");
        assert_eq!(format_timecode(-5, 0), "00:00:00:00"); // clamped, fps default 30
        assert_eq!(format_timecode(1_000_000, 24), "00:00:01:00");
    }

    #[test]
    fn transitions_and_easing_bounds() {
        assert_eq!(smoothstep_milli(-100), 0);
        assert_eq!(smoothstep_milli(10000), 1000);
        assert_eq!(smoothstep_milli(500), 500);
        let z0 = transition_frame(TransitionKind::Zoom, 0);
        assert_eq!((z0.alpha_milli, z0.scale_milli), (0, 800));
        let z1 = transition_frame(TransitionKind::Zoom, 1000);
        assert_eq!((z1.alpha_milli, z1.scale_milli), (1000, 1000));
        let s0 = transition_frame(TransitionKind::SlideUp, 0);
        assert_eq!(s0.offset_y_milli, 1000);
        let n = transition_frame(TransitionKind::None, 0);
        assert_eq!((n.alpha_milli, n.scale_milli, n.offset_y_milli), (1000, 1000, 0));
    }

    #[test]
    fn aspect_fit_letterboxes() {
        assert_eq!(aspect_fit(1920, 1080, 9, 16), (656, 0, 607, 1080));
        assert_eq!(aspect_fit(1080, 1920, 16, 9), (0, 656, 1080, 607));
        assert_eq!(aspect_fit(800, 600, 0, 9), (0, 0, 800, 600));
        assert_eq!(aspect_fit(0, 600, 16, 9), (0, 0, 0, 600));
    }

    #[test]
    fn ffi_smoke_and_null_safety() {
        unsafe {
            assert!(!editor_core_version().is_null());
            assert_eq!(timeline_duration_us(std::ptr::null()), 0);
            assert_eq!(timeline_split_at(std::ptr::null_mut(), 0), -1);
            assert_eq!(timeline_add_clip(std::ptr::null_mut(), 1, 1, 0, 1_000_000, 0), -1);
            timeline_free(std::ptr::null_mut()); // must not crash

            let tl = timeline_new(30);
            assert!(!tl.is_null());
            let track = timeline_add_track(tl, 0, b"V1\0".as_ptr() as *const c_char);
            assert!(track > 0);
            let clip = timeline_add_clip(tl, track as u64, 7, 0, 5_000_000, 0);
            assert!(clip > 0);
            assert_eq!(timeline_add_clip(tl, track as u64, 7, 1_000_000, 5_000_000, 0), -1); // overlap
            assert_eq!(timeline_duration_us(tl), 5_000_000);
            assert_eq!(timeline_split_at(tl, 2_000_000), 1);
            assert_eq!(timeline_delete_clip(tl, clip as u64, 0), 0);
            assert_eq!(timeline_delete_clip(tl, 9999, 0), -1);
            timeline_free(tl);
        }
    }
}
