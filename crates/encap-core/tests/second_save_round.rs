use encap_core::{load_project, save_project, AudioSource, ProjectDocument};
use std::{fs, hint::black_box, path::Path, time::Instant};

fn fixture(root: &Path, count: usize) -> ProjectDocument {
    let mut project = ProjectDocument::default();
    for index in 0..count {
        let folder = root.join(index.to_string());
        fs::create_dir(&folder).unwrap();
        let path = folder.join("same-name.wav");
        fs::write(&path, format!("opaque sample {index}")).unwrap();
        project.audio_sources.push(AudioSource {
            source_path: path,
            display_name: format!("Clip {index}"),
            duration_seconds: 1.0,
            stored_path: None,
            extensions: Default::default(),
        });
    }
    project
}

#[test]
fn repeat_source_and_displaced_archive_names_roundtrip() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    let mut project = fixture(root, 70);
    // Same canonical file with another timeline identity: share one stored member.
    let mut alias = project.audio_sources[0].clone();
    alias.display_name = "Repeat clip".into();
    project.audio_sources.push(alias);
    let first = save_project(&project, &root.join("episode.encap")).unwrap();
    let mut prior = load_project(&first, Some(root)).unwrap();
    assert_eq!(
        prior.audio_sources[0].stored_path,
        prior.audio_sources[70].stored_path
    );
    // A new source at the front tries the first previous suggested member name;
    // the old source must get a deterministic collision-free name thereafter.
    let extra = root.join("same-name.wav");
    fs::write(&extra, b"new clip").unwrap();
    prior.audio_sources.insert(
        0,
        AudioSource {
            source_path: extra,
            display_name: "New clip".into(),
            duration_seconds: 1.0,
            stored_path: None,
            extensions: Default::default(),
        },
    );
    let revised = save_project(&prior, &first).unwrap();
    let reopened = load_project(&revised, Some(root)).unwrap();
    assert_eq!(
        fs::read(&reopened.audio_sources[0].source_path).unwrap(),
        b"new clip"
    );
    for index in 0..70 {
        assert_eq!(
            fs::read(&reopened.audio_sources[index + 1].source_path).unwrap(),
            format!("opaque sample {index}").as_bytes()
        );
    }
    assert_eq!(
        reopened.audio_sources[1].stored_path,
        reopened.audio_sources[71].stored_path
    );
    assert_ne!(
        reopened.audio_sources[1].stored_path,
        reopened.audio_sources[0].stored_path
    );
}

#[test]
#[ignore = "opt-in synthetic project-save timing"]
fn warmed_project_save_large_and_small() {
    for count in [36, 1600] {
        let temp = tempfile::tempdir().unwrap();
        let mut project = fixture(temp.path(), count);
        let path = save_project(&project, &temp.path().join("episode.encap")).unwrap();
        let mut samples = Vec::new();
        for i in 0..9 {
            project.metadata.summary = format!("Update {i}");
            let start = Instant::now();
            black_box(save_project(&project, &path).unwrap());
            samples.push(start.elapsed().as_secs_f64() * 1000.0);
        }
        let reopened = load_project(&path, Some(temp.path())).unwrap();
        assert_eq!(reopened.audio_sources.len(), count);
        assert_eq!(reopened.metadata.summary, "Update 8");
        samples.sort_by(f64::total_cmp);
        println!("ENCAP_SAVE sources={count} median_ms={:.5}", samples[4]);
    }
}
