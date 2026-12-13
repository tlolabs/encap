# Third-Party Notices

EnCap uses AVID Core transcription SDKs on supported Apple-silicon Macs.
Speech-recognition model weights are acquired separately at the user's request;
they are not bundled in the application.

## FFmpeg, ffprobe, and codec libraries

EnCAP links FFmpeg 9.1 through AVID Core 0.4.7. The Apple GPL profile
includes x264, x265 4.4 and zlib 1.4. The linked runtime includes the selected
specification, source archives and notices under `Contents/Resources/EnCAPLinked`
on macOS.

For audio compatibility, EnCAP packages the matched FFmpeg and ffprobe 9.0.1 runtime built from verified
sources by AVID Core, recipe 7. GPL components are enabled and nonfree components
are disabled. EnCAP invokes these programs as separate processes.

The exact Core specification, build configuration, toolchain, upstream provenance,
repeat-build and native-validation evidence, license texts and corresponding
source archive are included in the FFmpeg metadata folder
(`Contents/Resources/FFmpeg` on macOS, `ffmpeg-runtime` beside the engine elsewhere).
Runtime and source archive checksums are pinned in `runtime/core-runtime.json`.
Static codec dependencies include x264, x265, LAME and zlib at the versions in the
bundled Core `spec.json`. macOS uses system AudioToolbox and VideoToolbox frameworks.
See `docs/ffmpeg-source-runtime.md` for acquisition and packaging.

Upstream projects and licensing information:
https://ffmpeg.org/legal.html
https://www.videolan.org/developers/x264.html
https://www.videolan.org/developers/x265.html
https://lame.sourceforge.io/
https://zlib.net/

## AVID Core

EnCap Video uses `avid-core` under GPL-3.0-or-later. Its license is distributed as
`AVID_CORE_LICENSE.txt`. Canonical source: https://github.com/tlolabs/avid-core
Rust media revision: 385b976ef9a7441ac88512b8d490933dd820ddf6 (v0.4.7).
The separately vendored Swift transcription export is identified by archive
SHA-256 4d4b7c2a86e850986d9e92130b3a7352848795926c9353cf76c6d11333677c4a.
Its original GPL license is retained in vendor/avid-core-transcription/LICENSE.

## AVID Core image-codec dependencies

AVID Core 0.4.7 compiles native JPEG/PNG codecs from pinned source.
This software is based in part on the work of the Independent JPEG Group.
The full codec licenses, copyright notices, component versions and source
identities are distributed in `AVIDCoreImageLicenses` beside these notices
(`Contents/Resources/AVIDCoreImageLicenses` on macOS). They include
libjpeg-turbo/TurboJPEG, OxiPNG, libdeflate, Zopfli and the Rust PNG decoder.

## OpenAI Whisper

MIT License

Copyright (c) 2022 OpenAI

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.

Source: https://github.com/openai/whisper

## Argmax Open-Source SDK (WhisperKit)

MIT License

Copyright (c) 2024 argmax, inc.

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.

Source: https://github.com/argmaxinc/argmax-oss-swift

### swift-transformers portions used by Argmax OSS

Portions of Argmax OSS are derived from the swift-transformers project:
https://github.com/huggingface/swift-transformers

Copyright 2022 Hugging Face SAS.

These files have been modified by Argmax, Inc. and are licensed under the
Apache License, Version 2.0.

                                 Apache License
                           Version 2.0, January 2004
                        http://www.apache.org/licenses/

   TERMS AND CONDITIONS FOR USE, REPRODUCTION, AND DISTRIBUTION

   1. Definitions.

      "License" shall mean the terms and conditions for use, reproduction,
      and distribution as defined by Sections 1 through 9 of this document.

      "Licensor" shall mean the copyright owner or entity authorized by
      the copyright owner that is granting the License.

      "Legal Entity" shall mean the union of the acting entity and all
      other entities that control, are controlled by, or are under common
      control with that entity. For the purposes of this definition,
      "control" means (i) the power, direct or indirect, to cause the
      direction or management of such entity, whether by contract or
      otherwise, or (ii) ownership of fifty percent (50%) or more of the
      outstanding shares, or (iii) beneficial ownership of such entity.

      "You" (or "Your") shall mean an individual or Legal Entity
      exercising permissions granted by this License.

      "Source" form shall mean the preferred form for making modifications,
      including but not limited to software source code, documentation
      source, and configuration files.

      "Object" form shall mean any form resulting from mechanical
      transformation or translation of a Source form, including but
      not limited to compiled object code, generated documentation,
      and conversions to other media types.

      "Work" shall mean the work of authorship, whether in Source or
      Object form, made available under the License, as indicated by a
      copyright notice that is included in or attached to the work.

      "Derivative Works" shall mean any work, whether in Source or Object
      form, that is based on (or derived from) the Work and for which the
      editorial revisions, annotations, elaborations, or other modifications
      represent, as a whole, an original work of authorship. For the purposes
      of this License, Derivative Works shall not include works that remain
      separable from, or merely link (or bind by name) to the interfaces of,
      the Work and Derivative Works thereof.

      "Contribution" shall mean any work of authorship, including
      the original version of the Work and any modifications or additions
      to that Work or Derivative Works thereof, that is intentionally
      submitted to Licensor for inclusion in the Work by the copyright owner
      or by an individual or Legal Entity authorized to submit on behalf of
      the copyright owner. For the purposes of this definition, "submitted"
      means any form of electronic, verbal, or written communication sent
      to the Licensor or its representatives, including but not limited to
      communication on electronic mailing lists, source code control systems,
      and issue tracking systems that are managed by, or on behalf of, the
      Licensor for the purpose of discussing and improving the Work, but
      excluding communication that is conspicuously marked or otherwise
      designated in writing by the copyright owner as "Not a Contribution."

      "Contributor" shall mean Licensor and any individual or Legal Entity
      on behalf of whom a Contribution has been received by Licensor and
      subsequently incorporated within the Work.

   2. Grant of Copyright License. Subject to the terms and conditions of
      this License, each Contributor hereby grants to You a perpetual,
      worldwide, non-exclusive, no-charge, royalty-free, irrevocable
      copyright license to reproduce, prepare Derivative Works of,
      publicly display, publicly perform, sublicense, and distribute the
      Work and such Derivative Works in Source or Object form.

   3. Grant of Patent License. Subject to the terms and conditions of
      this License, each Contributor hereby grants to You a perpetual,
      worldwide, non-exclusive, no-charge, royalty-free, irrevocable
      (except as stated in this section) patent license to make, have made,
      use, offer to sell, sell, import, and otherwise transfer the Work,
      where such license applies only to those patent claims licensable
      by such Contributor that are necessarily infringed by their
      Contribution(s) alone or by combination of their Contribution(s)
      with the Work to which such Contribution(s) was submitted. If You
      institute patent litigation against any entity (including a
      cross-claim or counterclaim in a lawsuit) alleging that the Work
      or a Contribution incorporated within the Work constitutes direct
      or contributory patent infringement, then any patent licenses
      granted to You under this License for that Work shall terminate
      as of the date such litigation is filed.

   4. Redistribution. You may reproduce and distribute copies of the
      Work or Derivative Works thereof in any medium, with or without
      modifications, and in Source or Object form, provided that You
      meet the following conditions:

      (a) You must give any other recipients of the Work or
          Derivative Works a copy of this License; and

      (b) You must cause any modified files to carry prominent notices
          stating that You changed the files; and

      (c) You must retain, in the Source form of any Derivative Works
          that You distribute, all copyright, patent, trademark, and
          attribution notices from the Source form of the Work,
          excluding those notices that do not pertain to any part of
          the Derivative Works; and

      (d) If the Work includes a "NOTICE" text file as part of its
          distribution, then any Derivative Works that You distribute must
          include a readable copy of the attribution notices contained
          within such NOTICE file, excluding those notices that do not
          pertain to any part of the Derivative Works, in at least one
          of the following places: within a NOTICE text file distributed
          as part of the Derivative Works; within the Source form or
          documentation, if provided along with the Derivative Works; or,
          within a display generated by the Derivative Works, if and
          wherever such third-party notices normally appear. The contents
          of the NOTICE file are for informational purposes only and
          do not modify the License. You may add Your own attribution
          notices within Derivative Works that You distribute, alongside
          or as an addendum to the NOTICE text from the Work, provided
          that such additional attribution notices cannot be construed
          as modifying the License.

      You may add Your own copyright statement to Your modifications and
      may provide additional or different license terms and conditions
      for use, reproduction, or distribution of Your modifications, or
      for any such Derivative Works as a whole, provided Your use,
      reproduction, and distribution of the Work otherwise complies with
      the conditions stated in this License.

   5. Submission of Contributions. Unless You explicitly state otherwise,
      any Contribution intentionally submitted for inclusion in the Work
      by You to the Licensor shall be under the terms and conditions of
      this License, without any additional terms or conditions.
      Notwithstanding the above, nothing herein shall supersede or modify
      the terms of any separate license agreement you may have executed
      with Licensor regarding such Contributions.

   6. Trademarks. This License does not grant permission to use the trade
      names, trademarks, service marks, or product names of the Licensor,
      except as required for reasonable and customary use in describing the
      origin of the Work and reproducing the content of the NOTICE file.

   7. Disclaimer of Warranty. Unless required by applicable law or
      agreed to in writing, Licensor provides the Work (and each
      Contributor provides its Contributions) on an "AS IS" BASIS,
      WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or
      implied, including, without limitation, any warranties or conditions
      of TITLE, NON-INFRINGEMENT, MERCHANTABILITY, or FITNESS FOR A
      PARTICULAR PURPOSE. You are solely responsible for determining the
      appropriateness of using or redistributing the Work and assume any
      risks associated with Your exercise of permissions under this License.

   8. Limitation of Liability. In no event and under no legal theory,
      whether in tort (including negligence), contract, or otherwise,
      unless required by applicable law (such as deliberate and grossly
      negligent acts) or agreed to in writing, shall any Contributor be
      liable to You for damages, including any direct, indirect, special,
      incidental, or consequential damages of any character arising as a
      result of this License or out of the use or inability to use the
      Work (including but not limited to damages for loss of goodwill,
      work stoppage, computer failure or malfunction, or any and all
      other commercial damages or losses), even if such Contributor
      has been advised of the possibility of such damages.

   9. Accepting Warranty or Additional Liability. While redistributing
      the Work or Derivative Works thereof, You may choose to offer,
      and charge a fee for, acceptance of support, warranty, indemnity,
      or other liability obligations and/or rights consistent with this
      License. However, in accepting such obligations, You may act only
      on Your own behalf and on Your sole responsibility, not on behalf
      of any other Contributor, and only if You agree to indemnify,
      defend, and hold each Contributor harmless for any liability
      incurred by, or claims asserted against, such Contributor by reason
      of your accepting any such warranty or additional liability.

   END OF TERMS AND CONDITIONS

## Sparkle

EnCap's macOS application includes the Sparkle 2.11.0 update framework.

Copyright (c) 2006-2013 Andy Matuschak.
Copyright (c) 2009-2013 Elgato Systems GmbH.
Copyright (c) 2011-2014 Kornel Lesiński.
Copyright (c) 2015-2017 Mayur Pawashe.
Copyright (c) 2014 C.W. Betts.
Copyright (c) 2014 Petroules Corporation.
Copyright (c) 2014 Big Nerd Ranch.
All rights reserved.

Permission is hereby granted, free of charge, to any person obtaining a copy of
this software and associated documentation files (the "Software"), to deal in
the Software without restriction, including without limitation the rights to
use, copy, modify, merge, publish, distribute, sublicense, and/or sell copies of
the Software, and to permit persons to whom the Software is furnished to do so,
subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.

Source and additional component notices:
https://github.com/sparkle-project/Sparkle

## Desktop updater

The independent vendored `tlo-updater` component is GPL-3.0-or-later and has no AVID Core dependency. Its file hashes are recorded in `updater/SNAPSHOT.json`. It uses ring (ISC/MIT/OpenSSL), reqwest (MIT OR Apache-2.0), semver (MIT OR Apache-2.0), fs2 (MIT OR Apache-2.0), serde/serde_json (MIT OR Apache-2.0), base64 (MIT OR Apache-2.0), hex and sha2 (MIT OR Apache-2.0), and tempfile (MIT OR Apache-2.0), with resolved versions in Cargo.lock. Sparkle retains its existing license and distribution notices. Python cryptography is build/release tooling, not a desktop runtime dependency.


## Shared Qt desktop frontend

Windows/Linux and the internal Apple Silicon reference link Qt 6 **Core, Gui,
and Widgets** dynamically. Windows CI uses Qt **6.12.1** (minimum supported 6.4); other hosts record
their installed Qt version at package qualification. The application chooses
Qt's **GPL-3.0-only** option, compatible with EnCap's GPL-3.0-or-later source.
Distributed Qt platform, style, image-format, and optional Linux integration
plugins are inventoried in `qt/dependency-inventory.json`; each package is
checked for its actual copied libraries and plugins before publication. No
commercial Qt module or license is used.

Qt and its deployed plugins retain their own copyright notices and source
availability obligations. The exact Qt build and plugin provenance must travel
with each verified package; see `docs/qt-licensing.md` for the corresponding
source procedure and third-party plugin dependencies. Upstream source and
license terms: <https://code.qt.io/cgit/qt/qtbase.git/> and
<https://www.qt.io/licensing/open-source-lgpl-obligations>.

The preview device adapter vendors miniaudio **0.11.26** from the upstream tag:
<https://github.com/mackron/miniaudio/tree/0.11.26>. We select its MIT-0 option
(the upstream file calls it “MIT No Attribution”); the complete dual-license text
is retained in `desktop/vendor/miniaudio.LICENSE` and distributed with the app.
The unmodified upstream header SHA-256 is
`6b376c7fbb1352ba1e0e432ab66069b335ea9405e45cb6c30b97ef0f3c9c3e0e`.
The vendored header at `desktop/vendor/miniaudio.h` retains local overflow
checks for buffer sizes and frame counts. The playback adapter defines
`MA_NO_ENCODING` before including it. The vendored header SHA-256 is
`9764a730cdf1c4486ddb70b4d43224afcba257f022323630460b6b61977a39f0`.

Linux media-session integration dynamically links the system GLib/GIO libraries
under LGPL-2.1-or-later. No GTK, libadwaita, GStreamer or WinUI runtime remains.
Windows media-session integration uses the operating system Windows SDK APIs.

## Shared AVID transcription SDK and model notices

The exact source snapshot and SDK pins are recorded in `vendor/README.md` and
`vendor/AVID_CORE_TRANSCRIPTION_SOURCE_MANIFEST.json`. Direct engine pins:

- Argmax OSS / WhisperKit: `9f99b5cb6a907730543823ad271b82532782a899` (MIT).
- FluidAudio: `a4a2679591e9c9c2fa73c417f60c5cdc1930bdfb` (Apache-2.0).
- MLX Audio Swift: `ea001a1087a813abd1d73d7267fb9f807bddb319` (MIT).
- MLX Swift: exact `0.33.1` (MIT), resolved revision retained in Package.resolved.

Complete SDK attributions, including the adapted Whisper tokenizer, are retained
in `vendor/avid-core-transcription/apple/AVIDTranscriptionEngines/THIRD_PARTY_NOTICES.md`.
Model publisher, artifact, revision and license details are retained in
`vendor/avid-core-transcription/apple/AVIDTranscription/MODEL_NOTICES.md` and
the bundled catalog. Qwen recognition/alignment, Parakeet, and Whisper model
licenses are separate from their SDK licenses. Preserve these notices with
packaged helper resources and obtain exact dependency license texts from the
resolved source checkouts when redistributing SDK binaries.
