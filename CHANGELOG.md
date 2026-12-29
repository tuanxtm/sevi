# Changelog

## 1.0.80 — 2026-12-29

- Automatic language switching now checks neighboring words before changing
  an earlier spelling. For example, switching to Vietnamese after `Pro Max`
  keeps `Max` intact.
- Sevi now recognizes English text such as `UI/UX`, `air-con`, `There's`,
  `CAST(timestamp` and `100 rows` while typing in Vietnamese mode.
- **Learn from undo this session** is off by default. Enable it in Settings
  and press Backspace twice to undo an automatic switch. After two such
  undos within 30 minutes, Sevi keeps that spelling in the same app and,
  when available, the same site. Learned preferences stay in memory.
  Turn the setting off or quit Sevi to clear them.

Windows x64 downloads include the installer, standalone executable, portable
ZIP, signed update feed, and SHA-256 checksums. This is Sevi build 37.

## 1.0.70 — 2026-12-29

- In Vietnamese mode, consecutive words like `his his` can become `hí hí`
  when the Vietnamese reading is more common. A single `his` and phrases
  such as `yes yes` still stay English.
- Frequently Used emoji retain long-term favorites and carry over existing
  rankings from earlier Sevi versions.
- The macOS keyboard event tap retries every two seconds if it fails to
  restart after an interruption.

Windows x64 downloads include the installer, standalone executable, portable
ZIP, signed update feed, and SHA-256 checksums. This is Sevi build 36.

## 1.0.60 — 2026-11-22

- Enter and keypad Enter submit the text already on screen. Space and
  punctuation still trigger typing corrections.
- After an automatic correction, the first Backspace removes the separator.
  A second consecutive Backspace restores the original word and language.
- Sped up dictionary lookups and removed unnecessary scoring from the typing
  path. On the chat benchmark, average engine time fell from 620 ns to 420 ns
  per key. The speed changes produced identical output across three test corpora.

Windows x64 downloads include the installer, standalone executable, portable
ZIP, signed update feed, and SHA-256 checksums. This is Sevi build 35.

## 1.0.50 — 2026-11-09

- Finished retiring the parallel C/C++/Objective-C++ and Swift implementations.
  The engine, native desktop hosts, shared UI and engine tools use Rust. Removed
  the transitional engine C ABI and alternative native build paths; the engine
  now unconditionally forbids unsafe code.
- Made Rust engine data authoritative. Dictionary, word-pair, English-form,
  protected-word and teencode generators write Rust's compact data formats
  directly, without C headers or an importer. Existing words and scores are
  preserved byte for byte.
- Added frozen-data SHA-256 checks, generator regression checks and a source
  audit to prevent retired implementation files from returning. Pinned checkout
  line endings so data checks remain consistent across desktop platforms.
- Simplified CMake packaging, removed superseded reference tools, and updated
  build, contribution and conversion documentation. Build artifacts and crash
  dumps remain outside source control.

Validation: 219 typing rules, 21 reported regressions, golden/syllable snapshots,
driver parity, realistic-edit safety, touch/performance limits, strict Rust lint
and the Linux release build passed. The Windows x64 cleanup test build was
cross-built and its manifest, version, static runtime and icon resources checked;
the user reported testing it without problems. Broader application compatibility,
installed update flows and native macOS acceptance remain separate checks.

Windows x64 downloads include the installer, standalone executable, portable ZIP,
signed automatic-update feed and SHA-256 checksums. This is Sevi build 34.

## 1.0.40 — 2026-11-09

- Refined the shared desktop UI with the new background, black and orange accent colors, accented title initials and Credits links, and full-width VIETNAMESE/ENGLISH controls under ACTIVE INPUT. The switch spans the emoji checkbox top through the shortcut text baseline.
- Updated About copy and its three-line Overview. CHECK FOR UPDATE turns orange on hover; update notices replace the footer version for 10 seconds before the version returns.
- Updated the Windows application icon and tray interaction: single-click switches language; double-click opens Settings without also toggling the language.
- Ported Telex literal restoration fixes for complete English spellings, identifiers and names, preserving Vietnamese modifiers and Backspace undo without rewriting preceding Vietnamese words.
- Added 18,197 SCOWL en_US word forms so words such as `resets` and `quests` stay English. Existing frequency scores and Vietnamese recognition take precedence. The data, regeneration tool and attribution are included.
- Fixed Windows/Linux hotkey handling for held modifiers, repeated keys, missed key releases, clicks and focus changes. Windows password fields receive hotkey letters unchanged; language switching remains available after an unrelated text-insertion failure.
- Windows shortcuts now dismiss the emoji picker and pass through. Media/device keys pass through while it stays open, and search translation supports AltGr using the foreground keyboard layout.
- Added decision-to-test coverage to the Rust checks, with explicit mobile exclusions and native acceptance gaps.

Validation includes 219 typing rules, both 14-case Simple Telex suites, 21 reported regressions, driver undo, unchanged syllable snapshots, and 46 native Linux typing cases. Non-timing quality measurements match upstream `79e0c50`. See [UPSTREAM_PORTS.md](UPSTREAM_PORTS.md) for detailed checks and remaining native Windows/macOS/Wayland acceptance limits.

Windows x64 downloads include the installer, standalone executable, portable ZIP, signed update feed and SHA-256 checksums. This is Sevi build 33; upstream Vikey release numbers are independent.
