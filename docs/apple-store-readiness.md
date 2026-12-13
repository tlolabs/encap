# EnCAP 2.0.16 and the Apple App Stores

**Neither App Store has a submission-ready build.** This review covers the
source, Xcode configuration and packaging scripts as of December 13, 2026.
No signed store archive has been validated in App Store Connect or submitted
to App Review.

## Mac App Store

The shared `EnCap` scheme builds `com.tlolabs.encap` for macOS 13 or later.
Its Xcode version and build number default to 2.0.16. Keep both configurations'
`ENCAP_VERSION` in sync with `Cargo.toml` when bumping versions. The packaging
script still passes the Cargo version directly. The app category is Music
for audio and podcast editing. EnCAP plays and processes imported recordings
without requesting microphone access.

Before submitting a Mac build, address these gaps.

1. **Signing and file access.** The active target has no team assigned and
   lacks App Sandbox. The similarly named `EnCAP` target has different settings
   and a different bundle ID. Configure the distribution team and sandbox for
   the active product. Test user-selected files and folders, reopening projects,
   saving exports, recovery, helper processes and model downloads inside the
   sandbox. Verify access to previously selected files across launches.
2. **Packaging and updates.** An unsigned Xcode archive built for both
   Apple silicon and Intel. Inspection confirmed it omitted the application
   library that `EngineClient.swift` loads. The direct-download script stages
   it alongside media tools and Sparkle. Create a self-contained store archive
   with the required runtime and exclude Sparkle, its startup checks and its
   menu controls. Keep authenticated updates in direct downloads. Apple
   requires sandboxing and Mac App Store updates under
   [guideline 2.4.5](https://developer.apple.com/app-store/review/guidelines/#hardware-compatibility).
3. **Runtime verification.** Exercise import, playback, audio and video export,
   transcription and cancellation on each supported Mac architecture. The
   [linked runtime](linked-migration.md) still stages development candidates.
   Developer ID signing and notarization cover direct distribution separately.

## iOS App Store

EnCAP has no iOS app target or device archive. The desktop interface uses
AppKit, including Mac windows and open/save panels. [AVID Core 0.4.7](https://github.com/tlolabs/avid-core/blob/v0.4.7/docs/linked-artifacts.md#apple-store-distribution)
offers libraries and sample hosts for integration testing. Its iOS support
does not supply an EnCAP app or qualify inference on a phone or tablet.

Build an iOS target with touch controls, document access and a linked mobile
media runtime. Select the deployment target required by the enabled libraries
and check [Apple's SDK requirements](https://developer.apple.com/support/upcoming-requirements/).
Test device and simulator builds separately, including offline use, model
removal, low storage and cancellation on physical devices.

## Privacy and final validation

EnCAP lacks an in-app privacy policy link. Provide an accessible link and
the matching App Store Connect entry under
[guideline 5.1.1](https://developer.apple.com/app-store/review/guidelines/#privacy).
Explain where optional model downloads come from, their size and what the
hosting services receive. Check the final archive's SDK manifests and
[Core privacy resources](https://github.com/tlolabs/avid-core/blob/v0.4.7/PRIVACY.md).
For iOS, inspect preferences and file timestamps for
[required reason API declarations](https://developer.apple.com/documentation/bundleresources/describing-use-of-required-reason-api).

Review distribution rights for the linked codecs, SDKs and models. Confirm
the category, build number, signing and device support against
[Apple's distribution checklist](https://developer.apple.com/documentation/xcode/preparing-your-app-for-distribution).
Then [validate each signed archive](https://developer.apple.com/documentation/xcode/distributing-your-app-for-beta-testing-and-releases)
and reconcile the privacy report with App Store Connect disclosures.
