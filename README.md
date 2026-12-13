# EnCap — Encoder with Chapter Assembly Protocol

> Linked-library migration is in progress and is not a qualified release. Native
> hosts now use the shared EnCAP application library; chaptered Audio export and
> Qt fallback PCM decoding still require upstream Core APIs. See the
> [migration/status matrix](docs/linked-migration.md) before using older build or
> executable-runtime instructions below. See the [2.0.16 source release](docs/releases/2.0.16.md)
> and [Apple distribution assessment](docs/apple-store-readiness.md).

[![Latest release](https://img.shields.io/github/v/release/tlolabs/encap?display_name=tag)](https://github.com/tlolabs/encap/releases/latest)
[![Native builds](https://github.com/tlolabs/encap/actions/workflows/weekly-release-smoke.yml/badge.svg)](https://github.com/tlolabs/encap/actions/workflows/weekly-release-smoke.yml)
[![License: GPL v3](https://img.shields.io/badge/License-GPLv3-blue.svg)](LICENSE)

EnCap 2.0 turns a naturally ordered folder of recordings into audio, transcript,
and social-video deliverables in one portable project. Its Rust engine has
desktop interfaces for macOS, Windows, and Linux. EnCap 2.0 is the current build. The frozen
pre-2.0 Python implementation is preserved on the
[`archive/python-legacy`](https://github.com/tlolabs/encap/tree/archive/python-legacy)
branch and is not part of current development or releases.

## Architecture

EnCap has three peer application modes over one shared project format:

- **Audio** imports and validates recordings, normalizes mismatched
  sources, maintains chapter and episode metadata, and exports MP3 or AAC/M4A.
- **Transcript** uses AVID Core's shared verified model store and local engines,
  transcribes without uploading audio, edits timestamped segments and speakers,
  and exports TXT or SRT. Word timestamps are optional and persist in the project.
- **Video** selects and independently reorders chapters, previews the continuous
  timeline, and exports one H.264 or HEVC MP4 using the original source audio and
  chapter/main artwork. Social presets, custom dimensions/FPS, flips, preview
  quality, and automatic/hardware/software encoding are included.

The modes are separate Rust crates—`encap-audio`, `encap-transcript`, and
`encap-video`—so no workflow owns another. All use `encap-core` for the project model
and persistence. Both desktop interfaces call the linked `encap-app` library.
Audio uses `encap-ffmpeg` for export. Transcript delegates to Core’s Swift
packages on supported Macs, and Video delegates to the pinned Rust Core. See
[`docs/architecture.md`](docs/architecture.md).
Video's timing, encoder selection, and composition rules are documented in
[`docs/video-mode.md`](docs/video-mode.md).

The [ownership audit](docs/avid-core-audit.md) records remaining Core API gaps: audio-only
export/PCM preview decoding, sample and waveform inspection, and portable subtitle
formatting. These paths remain visible exceptions; full deduplication is unfinished.
Artwork “Optimize Copy…” uses Core’s lossless JPEG/PNG optimization and metadata
removal, preserving the original. Removing orientation/color metadata can change
how a viewer displays the copy.

## Download

**[Download the latest EnCap release](https://github.com/tlolabs/encap/releases/latest)**

| Platform | Release file | Baseline |
| --- | --- | --- |
| Apple silicon Mac | `EnCap-<version>-macos-arm64.zip` | macOS 13 |
| Intel Mac | `EnCap-<version>-macos-intel.zip` | macOS 13 |
| Windows x64 | `EnCap-<version>-windows-x64.zip` | Windows 10 1809 |
| Windows ARM64 | `EnCap-<version>-windows-arm64.zip` | Windows 10 1809 |
| Linux x64 | `EnCap-<version>-linux-x64.AppImage` | X11/XWayland, GLib/GIO, glibc 2.39+ |
| Linux ARM64 | `EnCap-<version>-linux-arm64.AppImage` | X11/XWayland, GLib/GIO, glibc 2.39+ |

Every package contains its own tested `ffmpeg` and `ffprobe`; users do not need
to install media tools. The 2.0.9 Apple silicon Mac download is Developer ID
signed and notarized. This locally built release includes only that verified
platform. See the
[2.0.9 release notes](docs/releases/2.0.9.md) before installing. New direct
downloads may be unsigned after target-platform functional verification.
Authenticated application updates remain separately signed and are not
generated for unsigned packages.

## Features

- Portable, versioned `.encap` project documents with embedded source media and
  artwork.
- Defensive project loading with traversal, link, duplicate-path, archive-size,
  and compression-ratio checks.
- Atomic project, audio, and transcript output replacement.
- Lightweight edit-state autosave and crash recovery without repeatedly copying
  embedded source media.
- WAV and AIFF inspection, natural filename sorting, and FFmpeg normalization.
- MP3 through libmp3lame and AAC/M4A through FFmpeg or Apple AudioToolbox.
- Episode metadata, artwork, chapter titles, links, and source-boundary timing.
- AVID Core local recognition and optional forced alignment on Apple silicon,
  macOS 14+. Other transcription targets await a support decision; existing
  transcripts remain editable and exportable.
- Editable transcript text, timestamps, and speaker names with TXT/SRT export.
- Hard-cut multi-chapter MP4 timelines with AVID's blurred full-canvas background,
  sharp centered artwork, horizontal/vertical flips, and capability-tested encoders.
- Responsive background operations with cancellation and owned-child cleanup.
- Native menus, dialogs, appearance, scaling, accessibility semantics, and file
  opening on each desktop platform.
- Local rotating diagnostics with no telemetry, analytics, or automatic upload.

## Local transcription and privacy

The AVID integration described here is included in the 2.0.11 source release;
the existing 2.0.9 binary download is a separate, earlier artifact. See the
[2.0.11 release notes](docs/releases/2.0.11.md).

EnCap does not bundle model weights. The shared AVID Core catalog offers full
Whisper large-v3 as the quality default, Whisper Turbo, Parakeet, Qwen recognition,
and a separate Qwen forced aligner. Model installation uses anonymous public
upstream downloads with pinned size/hash checks and resumable partial files.
Inference uses verified local files without an audio upload or network fallback.
Recognition and word-alignment language support are separate capabilities.

Models use AVID's shared cache at
`~/Library/Application Support/AVID/Transcription/Models`. Manual import must
match the exact catalog artifacts; removal affects the managed copy. Existing
EnCap GGML files and Superwhisper/MacWhisper caches are left untouched. GGML
weights cannot be relabeled as Core ML/MLX models; a replacement download or
verified compatible import is needed.

The base application still targets macOS 13 and retains its desktop platform
configuration. The new inference helper supports Apple silicon on macOS 14+;
Intel, macOS 13, Windows, and Linux transcription need an owner support decision
or additional shared backends before this replacement can ship there. This is
not a claim of six-platform transcription parity. See the
[integration and migration record](docs/transcription-avid-core.md).

## Build from source

The shared engine needs the Rust toolchain pinned by `rust-toolchain.toml`.
Cargo fetches AVID Core `v0.4.7` at immutable commit
`385b976ef9a7441ac88512b8d490933dd820ddf6`. The linked SDK uses FFmpeg 9.1
and requires CMake 4.5.1 for x265. Audio export and Qt fallback playback
still use the independently verified FFmpeg/ffprobe 9.0.1 executables. Target-scoped published runtime and corresponding-source artifacts are pinned
in `runtime/platform-runtimes.json`; `runtime/core-runtime.json` retains the
explicit legacy release pin. Acquisition verifies the Core provider attestation,
manifest, provenance, and pinned artifact bytes.
AVID Core owns both media recipes. Build-time acquisition needs
Python 3.12+, authenticated GitHub CLI, and network access; packaged tools run
offline.
See the [Core runtime packaging guide](docs/ffmpeg-source-runtime.md).
The Apple transcription helper additionally requires Swift 6.3+, Xcode's Metal
toolchain, and the immutable SDK snapshot in `vendor/`; run
`ruby script/verify_avid_snapshot.rb` to verify its archive and source identity.
Platform development prerequisites are Xcode on macOS, Qt 6.4+ with CMake and the Visual Studio C++/Windows SDK on Windows, or Qt 6.4+, CMake, X11/fontconfig and GLib development packages on Linux. First-time packaging also needs network access to
download hash-pinned open-source dependencies.

On macOS, the project run action and the shell use the same entrypoint:

```bash
./script/build_and_run.sh
```

Useful modes are `--verify`, `--debug`, `--logs`, `--telemetry`, and
`--build-development`. The script builds the Rust library, native SwiftUI app
and linked AVID transcription framework on supported hosts, then bundles the Core-built FFmpeg/ffprobe pair
at `dist/EnCap.app`. All modes use this verified pair with no production PATH
fallback. Clean qualification uses the same normal application and packaging path.

Windows/Linux use the single Qt Widgets presentation implementation in `qt/`.
The same UI is available on Apple Silicon as an **internal reference only**, via
`./script/build_and_run.sh --qt-reference` after staging the normal native
engine/media tools. It has a separate identity and recovery data, no production
updater, and a separate CI artifact. The production macOS download remains SwiftUI.
See [Qt feature parity](docs/qt-feature-parity.md) and [Qt licensing](docs/qt-licensing.md).

Shared checks:

```bash
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
./script/check_no_python.sh
```

See [`docs/development.md`](docs/development.md) for platform builds, release
artifacts, and the engine protocol. The project format is specified in
[`docs/project-format.md`](docs/project-format.md).

## Release process

Version the workspace in `Cargo.toml`, commit the release, and tag the matching
version (for example, version `2.0.11` uses `v2.0.11`). Tags and pushes do not
trigger CI or publish packages. The Tuesday-morning Pacific scheduled workflow
compiles and smoke-tests newly tagged releases on native Linux and Windows
x64/ARM64 runners once and adds independently verified downloads to the matching
stable release. Attempted builds are recorded without automatic retries. Legacy
workflows remain archived and disabled. See [`AGENTS.md`](AGENTS.md) and the
[release audit procedure](docs/release-audit.md).

Package publication is a separate deliberate operation. Verify each artifact's
packaging, dependencies, integrity and functional behavior on its target platform
before publishing it. Verified platforms may publish independently. Standard local macOS app packages must be Developer ID signed and notarized;
explicit development packages remain clearly labeled unnotarized. Other-platform
direct downloads and authenticated updater feeds retain their existing signature
and integrity requirements. The 2.0.9 download has no signed
update metadata or macOS appcasts.

The native-only policy check rejects application Python source, packaging files
and environments, including ignored leftovers. Python 3.12+ is used only for
build/provisioning tests in `script/`, following ATIV; it is not an application dependency. The macOS build runs it
before building. Third-party dependency caches are excluded from the local scan.
Historical Python work remains available from the archive branch.

## About and license

EnCap supports practical student media workflows. It is shared publicly for
transparency, reciprocity, and educational use, without warranty or guaranteed
support. Bug reports and pull requests are welcome.

GNU General Public License v3.0. See [`LICENSE`](LICENSE).

Application update architecture, release contracts, migration and unqualified platform status are documented in [docs/updater.md](docs/updater.md).
