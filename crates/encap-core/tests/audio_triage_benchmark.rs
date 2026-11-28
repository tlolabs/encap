use encap_core::{
    edit_audio, AudioEdits, AudioSource, ProjectDocument, TranscriptSegment, TranscriptWord,
};
use std::{hint::black_box, time::Instant};

fn workload(count: usize) -> (ProjectDocument, Vec<std::path::PathBuf>) {
    let mut project = ProjectDocument::default();
    let mut removed = Vec::new();
    for i in 0..count {
        let source_path = format!("episode-clip-{i:04}.wav").into();
        let source = AudioSource {
            source_path,
            display_name: format!("Clip {i}"),
            duration_seconds: 16.0,
            stored_path: None,
            extensions: Default::default(),
        };
        if i % 2 == 1 {
            removed.push(source.source_path.clone());
        }
        project.audio_sources.push(source);
        for j in 0..16 {
            let start = (i * 16 + j) as f64;
            project.transcript_segments.push(TranscriptSegment {
                id: format!("{i}-{j}"),
                start_time_seconds: start,
                end_time_seconds: start + 0.75,
                speaker: "Reporter".into(),
                text: "This is the caption".into(),
                words: (0..4)
                    .map(|k| TranscriptWord {
                        id: format!("{i}-{j}-{k}"),
                        start_time_seconds: start + k as f64 * 0.125,
                        end_time_seconds: start + (k + 1) as f64 * 0.125,
                        text: ["This", "is", "the", "caption"][k].into(),
                        extensions: Default::default(),
                    })
                    .collect(),
                extensions: Default::default(),
            });
        }
    }
    (project, removed)
}

#[test]
#[ignore = "diagnostic benchmark; run in release mode with --ignored --nocapture"]
fn remove_alternating_clips_in_dense_legacy_transcript() {
    for count in [16, 160, 400] {
        let (project, removed) = workload(count);
        let run = || {
            edit_audio(
                black_box(&project),
                AudioEdits {
                    remove_files: removed.clone(),
                    ..Default::default()
                },
            )
            .unwrap()
        };
        let expected = run();
        assert_eq!(expected.audio_sources.len(), count / 2);
        assert_eq!(expected.transcript_segments.len(), count * 8);
        assert!(expected
            .transcript_segments
            .iter()
            .enumerate()
            .all(|(index, segment)| segment.start_time_seconds == index as f64));
        if let Some(dir) = std::env::var_os("ENCAP_TRIAGE_BENCH_OUTPUT") {
            let path = std::path::PathBuf::from(dir).join(format!("triage-{count}.json"));
            std::fs::write(path, serde_json::to_vec(&expected).unwrap()).unwrap();
        }
        for _ in 0..3 {
            drop(black_box(run()));
        }
        for _ in 0..13 {
            let start = Instant::now();
            for _ in 0..5 {
                drop(black_box(run()));
            }
            println!("triage,{count},{}", start.elapsed().as_secs_f64() * 200.0);
        }
    }
}
