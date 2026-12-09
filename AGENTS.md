# Repository development and CI/CD policy

This repository follows a nonblocking development and CI/CD model. Automated
tests, builds, security scans, and compatibility checks provide diagnostic
information but must not prevent commits, pushes, merges, or unrelated
development. No manual approvals, required reviews, or mandatory status checks
are permitted. Only verified working artifacts may be published. Failures must
remain visible until resolved. Future development must not reintroduce blocking
gates without explicit authorization from the repository owner.

The owner's CI policy, updated 2026-11-30, is one scheduled check on Tuesday
morning Pacific time. Build only newly tagged version releases, on native Linux
and Windows x64 and ARM64 runners, and perform basic compilation and startup
smoke checks. Do not run CI on pushes, pull requests, or tag creation, and do not
automatically retry previously attempted releases. Do not run macOS CI, full
regression suites, signing, attestation, publishing, or release creation from
this weekly workflow. Legacy workflows retained for reference must remain
disabled unless the owner changes this policy. A smoke pass is not package,
media-processing, or authenticated-update qualification.

Functional verification is a per-artifact publication condition. Verify
compilation/packaging, integrity, required dependencies, and launch or an
equivalent functional smoke test on the target platform. A failed platform
must not prevent another verified platform from publishing. Never publish an
unverified or nonfunctional artifact.

Standard local macOS app distributions require Developer ID signing and
notarization. Explicit development/test packages remain unnotarized; other
platforms are best effort. Preserve runtime update-signature,
appcast, Authenticode, artifact-integrity, and provenance checks. Do not put an
unsigned package on an authenticated update feed. DCO sign-offs remain a
convention, not an enforced gate.

## Archived legacy automation

The former custom workflows are preserved, inactive, under `.github/workflow-archive/2026-11-08/`, with original paths and hashes recorded in its manifest. This archive supersedes older descriptions of automatic builds, retries, reporting, and release publishing. Do not move them back to `.github/workflows/`, enable, or dispatch them without a new explicit owner instruction. GitHub-managed security services remain separate and enabled.

## Local macOS notarization (owner update, 2026-11-09)

Standard local distributable macOS app packages require Developer ID Application
signing, Apple notarization acceptance, stapling, and signature/Gatekeeper checks
of the final extracted app. Missing credentials stop that packaging path before
building; they never silently select an unsigned download. Use an existing
Keychain notarytool profile and keep credentials out of source control.
Ordinary debug/test runs and explicitly named development/reference artifacts
remain local and unnotarized. This supersedes older optional-notarization wording
for macOS app distribution only. Windows/Linux policy, authenticated updates,
DCO conventions, and the restricted weekly CI schedule are unchanged.

## Weekly publication clarification (owner update, 2026-11-12)

The weekly Tuesday Windows/Linux job now packages and publishes independently
verified native downloads from new unattempted version tags to their existing
GitHub Release. This supersedes the earlier weekly no-packaging/no-publication
restriction only. Keep basic final-package smoke scope, immutable tags, native
platform validation, existing macOS requirements, no automatic retries and
no push/PR/tag-event/manual triggers. Do not create a release, change Latest,
overwrite release assets or update authenticated feeds from this workflow.
See docs/weekly-download-publication.md for the workflow and remaining limits.

## Platform support and direct downloads

macOS is the primary supported platform. Windows and Linux are best effort.
The Windows weekly path produces portable ZIP direct downloads with checksum
evidence. Identity, runtime integrity and native final-package smoke checks
remain mandatory, and successful smoke and publication must match the same
target. Direct downloads do not enter authenticated update feeds. Local macOS
signing, notarization and scheduling policies are unchanged.

## Gemini code audits

When a Gemini code audit is called for, review code only. Use Gemini 4 Neon High (`gemini-4-neon-high`) first. Use Gemini 4 Hydrogen High (`gemini-4-hydrogen-high`) only when Neon is explicitly unavailable (for example, a model-specific access, capacity, or quota error). If neither can run, record the audit as incomplete; don't substitute another model or provider. Record the model actually used.

Never use Gemini 3.8 Flash High (`gemini-3.8-flash-high`) for a code audit, including manual invocations or fallback.

Use the installed read-only Antigravity review runner on the review host: `codex-review review --repo . --base <baseline-commit> --task-id <task-id> --requirements-file <requirements-file> --reviewer antigravity --fallback-reviewer none --model-profile gemini`. The runner selects Neon before Hydrogen; `--fallback-reviewer none` disables fallback to a different reviewer, not the Hydrogen model. This policy does not add a required review or CI gate.

## Copilot code audits

When a Copilot code audit is explicitly called for, start with Copilot Fusion Standard. If the selected model is explicitly unavailable, try MAI Code 2 Max, then Claude Sonnet 5.5, then Grok 4.7. Stop after a successful audit; if no approved model can run, record the audit as incomplete. Record the model actually used. A Copilot audit is code-only, does not replace a Gemini audit, and is not added to Gemini-only workflows.

Fusion routes models internally. If the audit runner cannot verify that Fusion excludes Gemini 3.8 Flash, treat Fusion as unavailable and proceed to MAI Code 2 Max without sending code to Fusion. Reject any audit that reports an unauthorized model.

Use the installed read-only Copilot review runner on the review host: `codex-review review --repo . --base <baseline-commit> --task-id <task-id> --requirements-file <requirements-file> --reviewer copilot --fallback-reviewer none`. The runner enforces the listed model order; `--fallback-reviewer none` prevents switching providers.
