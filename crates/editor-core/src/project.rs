//! Project = media bin + timeline + canvas. JSON save/load (via `json`),
//! caption timing and waveform peaks for the mobile UI.

use crate::json::{parse, stringify, Json};
use crate::{ClipSpec, Keyframe, Timeline, TimeUs, TrackKind};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MediaKind {
    Video,
    Image,
    Audio,
    Generated,
}

impl MediaKind {
    pub fn as_str(&self) -> &'static str {
        match self {
            MediaKind::Video => "video",
            MediaKind::Image => "image",
            MediaKind::Audio => "audio",
            MediaKind::Generated => "generated",
        }
    }
    pub fn from_str(s: &str) -> Option<Self> {
        Some(match s {
            "video" => MediaKind::Video,
            "image" => MediaKind::Image,
            "audio" => MediaKind::Audio,
            "generated" => MediaKind::Generated,
            _ => return None,
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MediaItem {
    pub id: u64,
    pub name: String,
    pub kind: MediaKind,
    pub duration_us: TimeUs,
    pub width: u32,
    pub height: u32,
}

#[derive(Debug, Clone)]
pub struct Project {
    pub name: String,
    pub width: u32,
    pub height: u32,
    pub media: Vec<MediaItem>,
    pub timeline: Timeline,
}

fn track_kind_str(k: TrackKind) -> &'static str {
    match k {
        TrackKind::Video => "video",
        TrackKind::Audio => "audio",
        TrackKind::Text => "text",
        TrackKind::Sticker => "sticker",
    }
}
fn track_kind_parse(s: &str) -> TrackKind {
    match s {
        "audio" => TrackKind::Audio,
        "text" => TrackKind::Text,
        "sticker" => TrackKind::Sticker,
        _ => TrackKind::Video,
    }
}

impl Project {
    pub fn new(name: impl Into<String>, width: u32, height: u32, fps: u32) -> Self {
        Self {
            name: name.into(),
            width: if width == 0 { 1280 } else { width },
            height: if height == 0 { 720 } else { height },
            media: Vec::new(),
            timeline: Timeline::new(fps),
        }
    }

    pub fn add_media(&mut self, name: impl Into<String>, kind: MediaKind, duration_us: TimeUs, width: u32, height: u32) -> u64 {
        let id = self.media.iter().map(|m| m.id).max().unwrap_or(0) + 1;
        self.media.push(MediaItem {
            id,
            name: name.into(),
            kind,
            duration_us,
            width,
            height,
        });
        id
    }

    pub fn to_json(&self) -> String {
        let media = Json::Arr(
            self.media
                .iter()
                .map(|m| {
                    Json::Obj(vec![
                        ("id".into(), Json::Num(m.id as f64)),
                        ("name".into(), Json::Str(m.name.clone())),
                        ("kind".into(), Json::Str(m.kind.as_str().into())),
                        ("duration_us".into(), Json::Num(m.duration_us as f64)),
                        ("width".into(), Json::Num(m.width as f64)),
                        ("height".into(), Json::Num(m.height as f64)),
                    ])
                })
                .collect(),
        );
        let tracks = Json::Arr(
            self.timeline
                .tracks()
                .iter()
                .map(|t| {
                    Json::Obj(vec![
                        ("id".into(), Json::Num(t.id as f64)),
                        ("kind".into(), Json::Str(track_kind_str(t.kind).into())),
                        ("name".into(), Json::Str(t.name.clone())),
                        ("muted".into(), Json::Bool(t.muted)),
                        ("hidden".into(), Json::Bool(t.hidden)),
                    ])
                })
                .collect(),
        );
        let clips = Json::Arr(
            self.timeline
                .clips()
                .iter()
                .map(|c| {
                    Json::Obj(vec![
                        ("id".into(), Json::Num(c.id as f64)),
                        ("track_id".into(), Json::Num(c.track_id as f64)),
                        ("media_id".into(), Json::Num(c.media_id as f64)),
                        ("start_us".into(), Json::Num(c.start_us as f64)),
                        ("duration_us".into(), Json::Num(c.duration_us as f64)),
                        ("source_in_us".into(), Json::Num(c.source_in_us as f64)),
                        ("source_duration_us".into(), Json::Num(c.source_duration_us as f64)),
                        ("speed_milli".into(), Json::Num(c.speed_milli as f64)),
                        ("volume_milli".into(), Json::Num(c.volume_milli as f64)),
                        ("opacity_milli".into(), Json::Num(c.opacity_milli as f64)),
                        (
                            "text".into(),
                            c.text.clone().map(Json::Str).unwrap_or(Json::Null),
                        ),
                        (
                            "keyframes".into(),
                            Json::Arr(
                                c.keyframes
                                    .iter()
                                    .map(|k| {
                                        Json::Obj(vec![
                                            ("time_us".into(), Json::Num(k.time_us as f64)),
                                            ("opacity_milli".into(), Json::Num(k.opacity_milli as f64)),
                                            ("scale_milli".into(), Json::Num(k.scale_milli as f64)),
                                            ("offset_x_milli".into(), Json::Num(k.offset_x_milli as f64)),
                                            ("offset_y_milli".into(), Json::Num(k.offset_y_milli as f64)),
                                        ])
                                    })
                                    .collect(),
                            ),
                        ),
                    ])
                })
                .collect(),
        );
        stringify(&Json::Obj(vec![
            ("version".into(), Json::Num(1.0)),
            ("name".into(), Json::Str(self.name.clone())),
            ("width".into(), Json::Num(self.width as f64)),
            ("height".into(), Json::Num(self.height as f64)),
            ("fps".into(), Json::Num(self.timeline.fps as f64)),
            ("media".into(), media),
            ("tracks".into(), tracks),
            ("clips".into(), clips),
        ]))
    }

    /// Load a project. Track/clip ids are remapped to fresh internal ids
    /// (kept consistent within the project); media ids are preserved.
    /// Overlapping/invalid clips in the file are an error, never a panic.
    pub fn from_json(text: &str) -> Result<Self, String> {
        let v = parse(text).map_err(|e| e.to_string())?;
        let get_i = |key: &str, default: i64| -> i64 {
            v.get(key).and_then(|x| x.as_i64()).unwrap_or(default)
        };
        let mut project = Project::new(
            v.get("name").and_then(|x| x.as_str()).unwrap_or("Untitled"),
            get_i("width", 1280).max(0) as u32,
            get_i("height", 720).max(0) as u32,
            get_i("fps", 30).max(0) as u32,
        );
        if let Some(media) = v.get("media").and_then(|x| x.as_arr()) {
            for m in media {
                project.media.push(MediaItem {
                    id: m.get("id").and_then(|x| x.as_i64()).unwrap_or(0).max(0) as u64,
                    name: m.get("name").and_then(|x| x.as_str()).unwrap_or("").into(),
                    kind: m
                        .get("kind")
                        .and_then(|x| x.as_str())
                        .and_then(MediaKind::from_str)
                        .ok_or_else(|| "unknown media kind".to_string())?,
                    duration_us: m.get("duration_us").and_then(|x| x.as_i64()).unwrap_or(0),
                    width: m.get("width").and_then(|x| x.as_i64()).unwrap_or(0).max(0) as u32,
                    height: m.get("height").and_then(|x| x.as_i64()).unwrap_or(0).max(0) as u32,
                });
            }
        }
        let mut track_map: Vec<(u64, u64)> = Vec::new(); // (saved id, new id)
        if let Some(tracks) = v.get("tracks").and_then(|x| x.as_arr()) {
            for t in tracks {
                let old_id = t.get("id").and_then(|x| x.as_i64()).unwrap_or(0).max(0) as u64;
                let kind = track_kind_parse(t.get("kind").and_then(|x| x.as_str()).unwrap_or("video"));
                let name = t.get("name").and_then(|x| x.as_str()).unwrap_or("");
                let new_id = project.timeline.add_track(kind, name);
                let muted = t.get("muted").and_then(|x| x.as_bool()).unwrap_or(false);
                let hidden = t.get("hidden").and_then(|x| x.as_bool()).unwrap_or(false);
                // Timeline lives in the crate root; child modules may touch
                // its private fields (same crate privacy rule).
                if let Some(tr) = project.timeline.tracks.iter_mut().find(|x| x.id == new_id) {
                    tr.muted = muted;
                    tr.hidden = hidden;
                }
                track_map.push((old_id, new_id));
            }
        }
        if let Some(clips) = v.get("clips").and_then(|x| x.as_arr()) {
            for c in clips {
                let old_track = c.get("track_id").and_then(|x| x.as_i64()).unwrap_or(-1);
                let new_track = track_map
                    .iter()
                    .find(|(old, _)| *old as i64 == old_track)
                    .map(|(_, n)| *n)
                    .ok_or_else(|| "clip references unknown track".to_string())?;
                let mut spec = ClipSpec::new(
                    new_track,
                    c.get("media_id").and_then(|x| x.as_i64()).unwrap_or(0).max(0) as u64,
                    c.get("start_us").and_then(|x| x.as_i64()).unwrap_or(0),
                    c.get("duration_us").and_then(|x| x.as_i64()).unwrap_or(0),
                );
                spec.source_in_us = c.get("source_in_us").and_then(|x| x.as_i64()).unwrap_or(0);
                spec.source_duration_us = c
                    .get("source_duration_us")
                    .and_then(|x| x.as_i64())
                    .unwrap_or(0);
                spec.speed_milli = c.get("speed_milli").and_then(|x| x.as_i64()).unwrap_or(1000).clamp(1, 100_000) as u32;
                spec.volume_milli = c.get("volume_milli").and_then(|x| x.as_i64()).unwrap_or(1000).clamp(0, 2000) as u32;
                spec.opacity_milli = c.get("opacity_milli").and_then(|x| x.as_i64()).unwrap_or(1000).clamp(0, 1000) as u32;
                spec.text = c.get("text").and_then(|x| x.as_str()).map(|s| s.to_string());
                if let Some(kfs) = c.get("keyframes").and_then(|x| x.as_arr()) {
                    for k in kfs {
                        spec.keyframes.push(Keyframe {
                            time_us: k.get("time_us").and_then(|x| x.as_i64()).unwrap_or(0),
                            opacity_milli: k.get("opacity_milli").and_then(|x| x.as_i64()).unwrap_or(1000).clamp(0, 1000) as u32,
                            scale_milli: k.get("scale_milli").and_then(|x| x.as_i64()).unwrap_or(1000).max(0) as u32,
                            offset_x_milli: k.get("offset_x_milli").and_then(|x| x.as_i64()).unwrap_or(0) as i32,
                            offset_y_milli: k.get("offset_y_milli").and_then(|x| x.as_i64()).unwrap_or(0) as i32,
                        });
                    }
                }
                project
                    .timeline
                    .add_clip(spec)
                    .map_err(|e| format!("invalid clip in project file: {e}"))?;
            }
        }
        Ok(project)
    }
}

// ---------------------------------------------------------------- captions & waveform

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Caption {
    pub start_us: TimeUs,
    pub duration_us: TimeUs,
    pub text: String,
}

/// Time caption lines one after another from `start_us` (pro editors then
/// nudge/retime). Blank lines are skipped.
pub fn make_captions(lines: &[&str], start_us: TimeUs, line_duration_us: TimeUs) -> Vec<Caption> {
    let mut out = Vec::new();
    for line in lines {
        let text = line.trim();
        if text.is_empty() {
            continue;
        }
        let start = start_us + (out.len() as i64) * line_duration_us;
        out.push(Caption {
            start_us: start,
            duration_us: line_duration_us,
            text: text.to_string(),
        });
    }
    out
}

/// Peak amplitudes normalised to 0..=255, one per bucket — waveform UI data.
pub fn waveform_peaks(samples: &[i16], buckets: usize) -> Vec<u8> {
    if buckets == 0 {
        return Vec::new();
    }
    if samples.is_empty() {
        return vec![0; buckets];
    }
    let per = (samples.len() + buckets - 1) / buckets;
    let mut out = Vec::with_capacity(buckets);
    for b in samples.chunks(per.max(1)).take(buckets) {
        let peak = b.iter().map(|s| (*s as i32).abs()).max().unwrap_or(0);
        out.push((peak * 255 / 32768).min(255) as u8);
    }
    out.resize(buckets, 0);
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{ClipSpec, TrackKind};

    fn sample_project() -> Project {
        let mut p = Project::new("Trip \"cut\"\nfinal", 1080, 1920, 30);
        let mv = p.add_media("clip-a.mp4", MediaKind::Video, 12_000_000, 1080, 1920);
        let mu = p.add_media("song.mp3", MediaKind::Audio, 12_000_000, 0, 0);
        let v = p.timeline.add_track(TrackKind::Video, "V1");
        let t = p.timeline.add_track(TrackKind::Text, "Captions");
        let a = p.timeline.add_track(TrackKind::Audio, "Music");
        p.timeline.add_clip(ClipSpec::new(v, mv, 0, 6_000_000)).unwrap();
        let mut cap = ClipSpec::new(t, 0, 6_000_000, 2_000_000);
        cap.text = Some("Hello \"world\"\nline 2".into());
        cap.keyframes.push(Keyframe {
            time_us: 6_000_000,
            opacity_milli: 0,
            scale_milli: 800,
            offset_x_milli: 0,
            offset_y_milli: 100,
        });
        p.timeline.add_clip(cap).unwrap();
        p.timeline.add_clip(ClipSpec::new(a, mu, 0, 12_000_000)).unwrap();
        p
    }

    #[test]
    fn json_round_trip_preserves_project() {
        let p = sample_project();
        let text = p.to_json();
        let q = Project::from_json(&text).expect("round-trip load");
        assert_eq!(q.name, p.name);
        assert_eq!((q.width, q.height, q.timeline.fps), (1080, 1920, 30));
        assert_eq!(q.media.len(), 2);
        assert_eq!(q.media[0].kind, MediaKind::Video);
        assert_eq!(q.media[1].name, "song.mp3");
        assert_eq!(q.timeline.tracks().len(), 3);
        assert_eq!(q.timeline.clip_count(), 3);
        assert_eq!(q.timeline.duration_us(), 12_000_000);
        let text_clip = q
            .timeline
            .clips()
            .iter()
            .find(|c| c.text.is_some())
            .expect("text clip survives");
        assert_eq!(text_clip.text.as_deref(), Some("Hello \"world\"\nline 2"));
        assert_eq!(text_clip.keyframes.len(), 1);
        assert_eq!(text_clip.keyframes[0].opacity_milli, 0);
    }

    #[test]
    fn from_json_rejects_garbage_and_unknown_track() {
        assert!(Project::from_json("not json").is_err());
        assert!(Project::from_json(r#"{"clips":[{"track_id":9,"start_us":0,"duration_us":1000000}]}"#).is_err());
    }

    #[test]
    fn captions_timing_and_blank_skip() {
        let caps = make_captions(&[" one ", "", "two"], 1_000_000, 2_000_000);
        assert_eq!(caps.len(), 2);
        assert_eq!((caps[0].start_us, caps[0].text.as_str()), (1_000_000, "one"));
        assert_eq!((caps[1].start_us, caps[1].text.as_str()), (3_000_000, "two"));
        assert!(make_captions(&[], 0, 1_000_000).is_empty());
    }

    #[test]
    fn waveform_peaks_normalised() {
        assert_eq!(waveform_peaks(&[0, 16384, -32768, 8192], 2), vec![127, 255]);
        assert_eq!(waveform_peaks(&[], 3), vec![0, 0, 0]);
        assert!(waveform_peaks(&[1, 2, 3], 0).is_empty());
        assert_eq!(waveform_peaks(&[-1000], 4), vec![7, 0, 0, 0]);
    }
}
