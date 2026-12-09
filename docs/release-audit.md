# EnCAP release audit

Run the full loop when the release owner requests both external reviewers.
**Codex → Gemini → Codex → Copilot → Codex** is a local review procedure.
Audit results are diagnostic. Publish each verified package independently in
accordance with [repository policy](../AGENTS.md).

## 1. Codex prepares the candidate

Record the original HEAD, a unique task ID, and the original requirements in
a plain text file outside the checkout. Include the pre-existing working-tree
status. Preserve the baseline, task ID, requirements, and configured review
state directory through both audits and any corrective changes.

For a versioned release candidate, choose an unused version before verification.
Synchronize the Cargo manifest and lockfile, Qt, the staged Apple transcription
framework, and the application qualification template. Record qualified
revisions and packages only from actual release evidence.

Review the diff, including staged and unstaged edits, deletions, and nonignored
new files. Follow each change through its normal entry points and test under
the configurations it affects.

| Area | Evidence to inspect |
| --- | --- |
| Security | Trust boundaries for project files, paths, packages, subprocesses, and updates. Verify failure behavior, provenance, permissions, and signature and integrity checks. |
| Memory safety | Rust unsafe code, Rust/Swift/C++ ownership across the C ABI, buffer bounds and lengths, cancellation, callback lifetimes, and teardown. Exercise malformed inputs and repeated open/close or cancel cycles where affected. |
| Performance | Main-thread work, copying and peak memory, media I/O, repeated rendering, and startup. Compare release builds with the same fixture, settings, target, and workload. See [performance measurements](PERFORMANCE.md). |
| Native fit and finish | SwiftUI/AppKit behavior on macOS and Qt behavior on Windows/Linux. Check affected menus, shortcuts, focus, accessibility names, scaling, dialogs, lifecycle, and platform services using native tests and headless smoke checks. Record gaps that require native hardware or visual inspection. |

Run affected tests locally before external review. Record actual commands,
failures and skips. Keep native packaging, signing, and target-hardware checks
in the local results when the runner's clean source copy lacks prerequisites.

## 2. Gemini audits the candidate

Create an external JSON file listing exact repository-relative UTF-8 code
paths. Include changed code and the supporting contracts it uses. Keep the
scope within the installed runner's inline evidence limit and record any
omitted coverage. Pick repeatable `--test` commands whose inputs exist in that
scoped copy. Each command is one argument and runs without a shell.

Set `baseline`, `task_id`, `requirements`, `gemini_paths`, and `copilot_paths`
to the recorded SHA, task ID and absolute file paths before running these
commands from the checkout. The weekly packaging test below needs
`.github/scripts/test_weekly_package.py`, `.github/scripts/weekly_package.py`,
`.github/scripts/verify_weekly_windows.ps1`, and
`.github/workflows/weekly-release-smoke.yml` in the scope.

```sh
"$HOME/.local/bin/codex-review" review --repo "$PWD" --base "$baseline" \
  --task-id "$task_id" --requirements-file "$requirements" \
  --reviewer antigravity --fallback-reviewer none --model-profile gemini \
  --review-paths-file "$gemini_paths" \
  --test 'python3 -B .github/scripts/test_weekly_package.py'
```

Use the runner's fresh Antigravity session, plan mode, terminal sandbox and
source-mutation checks. The Gemini profile selects Gemini 4 Neon High. The
runner may try Gemini 4 Hydrogen High once after an explicit Neon model access,
selection, quota or capacity rejection. Keep the reviewed source stable while
the runner is active.

## 3. Codex assesses and fixes Gemini findings

Read `result.json` and `review.md` from the returned run directory. Check
scope, coverage, snapshot identity, CLI model selection, any provider-reported
identity, and actual test outcomes. Preserve findings from partial reports.
Treat unavailable, incomplete, or conflicting reports as unresolved audit
coverage. Document model attribution limits and the disposition of every
finding. Fix substantiated issues and rerun affected checks before handing the
current source to Copilot.

## 4. Copilot audits the updated candidate

Prepare a fresh scope for the post-Gemini source. Reuse the same baseline, task
ID, requirements, and review history. For example, when the scope includes
the weekly packaging files used by the same test:

```sh
"$HOME/.local/bin/codex-review" review --repo "$PWD" --base "$baseline" \
  --task-id "$task_id" --requirements-file "$requirements" \
  --reviewer copilot --fallback-reviewer none \
  --review-paths-file "$copilot_paths" \
  --test 'python3 -B .github/scripts/test_weekly_package.py'
```

The installed policy orders Copilot Fusion Standard, MAI Code 2 Max, Claude
Sonnet 5.5, and Grok 4.7. Fusion is eligible only when the runner verifies that
it excludes Gemini 3.8 Flash. Otherwise the runner skips Fusion before sending
code. Beyond that, only explicit model-specific rejection or capacity/quota
failure permits trying the next model. Accept a pinned Copilot report only
when the provider identifies the corresponding model. Gemini 3.8 Flash is
excluded from all audit stages.

The shared completed-report limit covers both providers, including completed
partial reports. Preserve the existing history and budget. If an audit cannot
finish, record the missing coverage and continue Codex checks.

## 5. Codex verifies and publishes the release

Read Copilot's `result.json` and `review.md` and check scope, snapshot, coverage,
model attribution and test outcomes as in step 3. Assess findings against the
current code, fix substantiated issues, and rerun affected checks. Read back the
final diff and record the evidence for each fix. Keep both audit snapshot hashes
distinct from the final source identity. Report the requested and selected
models, any provider-reported
identity, findings and dispositions, tests that ran, and remaining limits.
Run another external audit only for a concrete scope gap or a corrective
change that warrants independent review, within the same task's budget.

1. Confirm the synchronized version. Commit the intended source and use that
   exact clean commit for release builds. Check the remote for existing refs
   before creating a new annotated `v<VERSION>` tag. Set `tag` to the exact tag
   and verify its version and commit with
   `GITHUB_REF_NAME="$tag" bash script/verify_release_tag.sh`.
2. For each macOS target, use `./script/build_and_run.sh --package` with the
   existing Developer ID Application signing identity and notarytool Keychain
   profile. Verify linked-runtime qualification, the native final archive
   and its dependencies, Apple Accepted status, the staple and Gatekeeper
   assessment on the extracted app, and functional smoke on the target.
   Keep the checksum and exact source identity with the final bytes. See
   [macOS packaging](development.md#standard-local-macos-packaging-2026-11-09)
   and [the linked runtime prerequisites](linked-core-prerequisites.md).
3. Push the authorized release commit and annotated tag without rewriting
   refs. Create the GitHub Release for that existing tag with `gh release
   create --verify-tag --latest=false` and the independently verified assets
   and checksums. The authenticated updater reads assets through
   `releases/latest`, so reserve Latest promotion for its qualified release.
   Document available targets, missing packages, and material changes in the
   notes. Read the remote tag, release, and asset metadata back to confirm
   what shipped.
4. The next eligible Tuesday Pacific run builds native Windows and Linux
   packages for the existing stable release after its signed macOS asset and
   checksum are present. Verify each target's published assets and evidence as
   they land. Keep failed or unattempted builds visible. See
   [weekly publication](weekly-download-publication.md).

Authenticated updates use their existing separate qualification and publication
procedures. Direct-download verification alone provides no authenticated update
qualification. Missing runtime qualification, signing, notarization, or native
functional evidence leaves the affected package unpublished.
