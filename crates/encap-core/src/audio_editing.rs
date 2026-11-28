use crate::{inspect_files, ProjectDocument, Result};
use serde::Deserialize;
use std::collections::{BTreeMap, BTreeSet};
use std::{ops::Range, path::PathBuf};

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct AudioEdits {
    pub add_files: Vec<PathBuf>,
    pub remove_files: Vec<PathBuf>,
}

struct RemovedRanges {
    ranges: Vec<Range<f64>>,
    cumulative_durations: Option<Vec<f64>>,
}

impl RemovedRanges {
    fn new(ranges: Vec<Range<f64>>) -> Self {
        // Keep the simple path for small selections and tolerate malformed
        // pre-validation input exactly as the previous linear scan did.
        let cumulative_durations = (ranges.len() >= 8
            && ranges
                .iter()
                .all(|r| r.start.is_finite() && r.end.is_finite())
            && ranges.windows(2).all(|pair| pair[0].end <= pair[1].start))
        .then(|| {
            let mut totals = Vec::with_capacity(ranges.len() + 1);
            totals.push(0.0);
            for range in &ranges {
                totals.push(totals[totals.len() - 1] + (range.end - range.start));
            }
            totals
        });
        Self {
            ranges,
            cumulative_durations,
        }
    }

    fn adjusted(&self, time: f64) -> f64 {
        if let Some(totals) = &self.cumulative_durations {
            let finished = self.ranges.partition_point(|range| range.end <= time);
            let partial = self
                .ranges
                .get(finished)
                .map_or(0.0, |range| (time.min(range.end) - range.start).max(0.0));
            return time - (totals[finished] + partial);
        }
        time - self
            .ranges
            .iter()
            .map(|range| (time.min(range.end) - range.start).max(0.0))
            .sum::<f64>()
    }

    fn overlaps(&self, start: f64, end: f64) -> bool {
        if self.cumulative_durations.is_some() && !start.is_nan() {
            let first = self.ranges.partition_point(|range| range.end <= start);
            return self
                .ranges
                .get(first)
                .is_some_and(|range| end > range.start);
        }
        self.ranges
            .iter()
            .any(|range| start < range.end && end > range.start)
    }
}

/// Apply triage atomically to project records. Original media is never deleted.
pub fn edit_audio(project: &ProjectDocument, edits: AudioEdits) -> Result<ProjectDocument> {
    let mut result = project.clone();
    let removed: BTreeSet<_> = edits.remove_files.into_iter().collect();
    if result
        .audio_sources
        .iter()
        .any(|source| removed.contains(&source.source_path))
    {
        let removed_source_ids: BTreeSet<_> = project
            .audio_sources
            .iter()
            .filter(|source| removed.contains(&source.source_path))
            .map(|source| source.transcription_source_id())
            .collect();
        let mut numbers = BTreeMap::new();
        let mut cuts = Vec::new();
        let mut starts = Vec::new();
        let mut position = 0.0;
        let mut retained_position = 0.0;
        let mut retained_source_positions = BTreeMap::new();
        let mut kept = Vec::new();
        for (index, source) in std::mem::take(&mut result.audio_sources)
            .into_iter()
            .enumerate()
        {
            starts.push(position);
            let end = position + source.duration_seconds;
            if removed.contains(&source.source_path) {
                if position < end {
                    cuts.push(position..end);
                }
            } else {
                retained_source_positions.insert(
                    source.transcription_source_id(),
                    (retained_position, source.duration_seconds),
                );
                retained_position += source.duration_seconds;
                kept.push(source);
                numbers.insert(index as u32 + 1, kept.len() as u32);
            }
            position = end;
        }
        let cuts = RemovedRanges::new(cuts);
        result.chapters.retain_mut(|chapter| {
            let old =
                if chapter.chapter_number > 0 && chapter.chapter_number as usize <= starts.len() {
                    chapter.chapter_number
                } else {
                    starts
                        .iter()
                        .rposition(|start| *start <= chapter.start_time_seconds)
                        .unwrap_or(0) as u32
                        + 1
                };
            let Some(&number) = numbers.get(&old) else {
                return false;
            };
            let end = cuts.adjusted(chapter.start_time_seconds + chapter.duration_seconds);
            chapter.start_time_seconds = cuts.adjusted(chapter.start_time_seconds);
            chapter.duration_seconds = (end - chapter.start_time_seconds).max(0.0);
            if chapter.duration_seconds <= 0.0 {
                return false;
            }
            chapter.chapter_number = number;
            if chapter.title == format!("Chapter {old}") {
                chapter.title = format!("Chapter {number}");
            }
            true
        });
        result.transcript_segments.retain_mut(|segment| {
            if let Some(origin) = segment.transcription_origin() {
                if removed_source_ids.contains(&origin.source_id) {
                    return false;
                }
                if let Some(&(start, duration)) = retained_source_positions.get(&origin.source_id) {
                    // Native backends may overshoot a source boundary slightly.
                    // Its known source identity decides retention, not overlap
                    // with the adjacent source's removed episode range.
                    segment.reproject_to_source(start, duration);
                    return true;
                }
            }
            if cuts.overlaps(segment.start_time_seconds, segment.end_time_seconds) {
                return false;
            }
            let previous_start = segment.start_time_seconds;
            segment.start_time_seconds = cuts.adjusted(previous_start);
            segment.end_time_seconds = cuts.adjusted(segment.end_time_seconds);
            segment.shift_transcription_projection(segment.start_time_seconds - previous_start);
            for word in &mut segment.words {
                word.start_time_seconds = cuts.adjusted(word.start_time_seconds);
                word.end_time_seconds = cuts.adjusted(word.end_time_seconds);
            }
            true
        });
        result.audio_sources = kept;
        crate::transcript_origin::transfer_removed_history(
            &project.transcript_segments,
            &mut result,
        );
        if result.audio_sources.is_empty() {
            result.chapters.clear();
            result.transcript_segments.clear();
        }
        let known: BTreeSet<_> = result.chapters.iter().map(|chapter| &chapter.id).collect();
        result
            .video
            .export_settings
            .selected_chapter_ids
            .retain(|id| known.contains(id));
    }
    let mut known: BTreeSet<_> = result
        .audio_sources
        .iter()
        .map(|source| source.source_path.clone())
        .collect();
    let added: Vec<_> = edits
        .add_files
        .into_iter()
        .filter(|path| known.insert(path.clone()))
        .collect();
    // Inspect the entire selection before committing any additions.
    let imported = inspect_files(&added)?;
    let select_new = !result.video.export_settings.selection_initialized
        || result
            .chapters
            .iter()
            .map(|chapter| &chapter.id)
            .collect::<BTreeSet<_>>()
            == result
                .video
                .export_settings
                .selected_chapter_ids
                .iter()
                .collect::<BTreeSet<_>>();
    let mut start: f64 = result
        .audio_sources
        .iter()
        .map(|source| source.duration_seconds)
        .sum();
    for (source, mut chapter) in imported.audio_sources.into_iter().zip(imported.chapters) {
        result.audio_sources.push(source);
        chapter.chapter_number = result.audio_sources.len() as u32;
        chapter.start_time_seconds = start;
        start += chapter.duration_seconds;
        if select_new && result.video.export_settings.selection_initialized {
            result
                .video
                .export_settings
                .selected_chapter_ids
                .push(chapter.id.clone());
        }
        result.chapters.push(chapter);
    }
    result.validate()?;
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Chapter;
    use serde_json::json;

    fn fixture() -> ProjectDocument {
        serde_json::from_value(json!({
            "audio_sources": [
                {"source_path":"a.wav", "display_name":"A", "duration_seconds":10},
                {"source_path":"b.wav", "display_name":"B", "duration_seconds":20},
                {"source_path":"c.wav", "display_name":"C", "duration_seconds":30}
            ],
            "chapters": [
                {"id":"a", "chapter_number":1, "title":"Chapter 1", "start_time_seconds":0, "duration_seconds":10},
                {"id":"b", "chapter_number":2, "title":"Chapter 2", "start_time_seconds":10, "duration_seconds":20},
                {"id":"c", "chapter_number":3, "title":"Chapter 3", "start_time_seconds":30, "duration_seconds":20},
                {"id":"custom", "chapter_number":3, "title":"Closing", "start_time_seconds":50, "duration_seconds":10, "link_url":"https://example.com", "image_path":"art.png"}
            ],
            "transcript_segments": [
                {"id":"gone", "start_time_seconds":10, "end_time_seconds":15, "text":"B"},
                {"id":"kept", "start_time_seconds":30, "end_time_seconds":35, "text":"C", "words":[{"id":"w", "start_time_seconds":31,"end_time_seconds":32,"text":"C"}]}
            ],
            "video":{"export_settings":{"selected_chapter_ids":["c","b"],"selection_initialized":true}}
        })).unwrap()
    }

    #[test]
    fn indexed_cuts_preserve_linear_timing_and_boundary_rules() {
        let ordered: Vec<_> = (0..12)
            .map(|i| {
                let start = i as f64 * 2.01;
                start..start + 1.03
            })
            .collect();
        let mut unordered = ordered.clone();
        unordered.swap(0, 11);
        for (ranges, indexed) in [(ordered, true), (unordered, false)] {
            let cuts = RemovedRanges::new(ranges.clone());
            assert_eq!(cuts.cumulative_durations.is_some(), indexed);
            let samples: Vec<_> = ranges
                .iter()
                .flat_map(|range| {
                    [
                        range.start - 0.2,
                        range.start,
                        (range.start + range.end) / 2.0,
                        range.end,
                        range.end + 0.2,
                    ]
                })
                .collect();
            for &time in &samples {
                let linear = time
                    - ranges
                        .iter()
                        .map(|range| (time.min(range.end) - range.start).max(0.0))
                        .sum::<f64>();
                assert_eq!(cuts.adjusted(time), linear, "timestamp {time}");
                for &end in &samples {
                    assert_eq!(
                        cuts.overlaps(time, end),
                        ranges
                            .iter()
                            .any(|range| time < range.end && end > range.start)
                    );
                }
            }
        }
    }

    #[test]
    fn triage_preserves_source_mapping_custom_metadata_and_transcript_timing() {
        let project = fixture();
        let result = edit_audio(
            &project,
            AudioEdits {
                remove_files: vec!["b.wav".into()],
                ..Default::default()
            },
        )
        .unwrap();
        assert_eq!(result.audio_sources.len(), 2);
        assert_eq!(
            result
                .chapters
                .iter()
                .map(|c| c.chapter_number)
                .collect::<Vec<_>>(),
            [1, 2, 2]
        );
        assert_eq!(
            result
                .chapters
                .iter()
                .map(|c| c.start_time_seconds)
                .collect::<Vec<_>>(),
            [0.0, 10.0, 30.0]
        );
        assert_eq!(result.chapters[1].title, "Chapter 2");
        assert_eq!(result.chapters[2].title, "Closing");
        assert_eq!(result.chapters[2].image_path, Some("art.png".into()));
        assert_eq!(result.chapters[2].link_url, "https://example.com");
        assert_eq!(result.transcript_segments.len(), 1);
        assert_eq!(
            result.transcript_segments[0].words[0].start_time_seconds,
            11.0
        );
        assert_eq!(result.video.export_settings.selected_chapter_ids, ["c"]);
        assert_eq!(project, fixture());
    }

    #[test]
    fn removing_a_zero_duration_source_keeps_transcript_across_the_boundary() {
        let project: ProjectDocument = serde_json::from_value(json!({
            "audio_sources": [
                {"source_path":"a.wav", "duration_seconds":10},
                {"source_path":"b.wav", "duration_seconds":0},
                {"source_path":"c.wav", "duration_seconds":10}
            ],
            "transcript_segments": [
                {"id":"legacy", "start_time_seconds":9, "end_time_seconds":11, "text":"Keep this",
                 "words":[{"id":"word","start_time_seconds":9.5,"end_time_seconds":10.5,"text":"Keep this"}]}
            ]
        }))
        .unwrap();
        project.validate().unwrap();

        let result = edit_audio(
            &project,
            AudioEdits {
                remove_files: vec!["b.wav".into()],
                ..Default::default()
            },
        )
        .unwrap();

        assert_eq!(result.audio_sources.len(), 2);
        assert_eq!(result.transcript_segments, project.transcript_segments);
    }

    #[test]
    fn multiple_removal_and_all_removal_leave_no_dangling_chapters() {
        let project = fixture();
        let result = edit_audio(
            &project,
            AudioEdits {
                remove_files: vec!["a.wav".into(), "c.wav".into()],
                ..Default::default()
            },
        )
        .unwrap();
        assert_eq!(result.chapters.len(), 1);
        assert_eq!(result.chapters[0].title, "Chapter 1");
        assert_eq!(result.chapters[0].start_time_seconds, 0.0);
        let empty = edit_audio(
            &project,
            AudioEdits {
                remove_files: project
                    .audio_sources
                    .iter()
                    .map(|s| s.source_path.clone())
                    .collect(),
                ..Default::default()
            },
        )
        .unwrap();
        assert!(
            empty.audio_sources.is_empty()
                && empty.chapters.is_empty()
                && empty.transcript_segments.is_empty()
        );
        assert!(empty.video.export_settings.selected_chapter_ids.is_empty());
    }

    #[test]
    fn unknown_removal_and_duplicate_addition_are_noops() {
        let project = fixture();
        let result = edit_audio(
            &project,
            AudioEdits {
                remove_files: vec!["unknown".into()],
                add_files: vec!["a.wav".into()],
            },
        )
        .unwrap();
        assert_eq!(result, project);
        assert!(edit_audio(
            &project,
            AudioEdits {
                add_files: vec!["missing-file.wav".into()],
                ..Default::default()
            }
        )
        .is_err());
        assert_eq!(project, fixture());
    }

    #[test]
    fn audio_removal_prunes_zero_duration_chapters_and_validates() {
        let mut project = fixture();
        // Add a chapter whose time window falls entirely inside source b.wav (range 10.0..30.0)
        // but whose chapter_number explicitly points to source 3 (c.wav).
        // When b.wav is removed, adjusting the interval drops duration to 0.0.
        project.chapters.push(Chapter {
            id: "zero_dur".into(),
            chapter_number: 3,
            title: "Cut Out Chapter".into(),
            start_time_seconds: 12.0,
            duration_seconds: 5.0,
            link_url: String::new(),
            image_path: None,
            image_stored_path: None,
            extensions: Default::default(),
        });
        project.chapters.sort_by(|a, b| {
            a.start_time_seconds
                .partial_cmp(&b.start_time_seconds)
                .unwrap()
        });

        let result = edit_audio(
            &project,
            AudioEdits {
                remove_files: vec!["b.wav".into()],
                ..Default::default()
            },
        )
        .unwrap();

        // The zero-duration chapter must be pruned
        assert!(result.chapters.iter().all(|c| c.id != "zero_dur"));
        assert!(result.chapters.iter().all(|c| c.duration_seconds > 0.0));
        assert!(result.validate().is_ok());
    }
}
