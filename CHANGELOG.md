## 0.8.0 - 2026-12-29

### Improved
- Add native Linux ARM64 CI and publish Fedora RPM, Debian/Ubuntu DEB, AppImage, and Arch Linux ARM Pacman packages for `aarch64` alongside existing x86_64 packages.

### Fixed
- Run temporary Fedora RPM signature-database operations through the privileged wrapper so RPM can create its transaction lock on RPM 6 systems.

## 0.7.0 - 2026-12-10

### Improved
- Use the ForgeBox app mark in the sidebar, replace mismatched tool glyphs, identify the DaVinci Resolve export with its brand mark, and combine GIF export with Video Converter.
- Give QR Code Generator a single responsive workspace with no wizard steps, vector-drawn content icons, grouped appearance controls, and a live preview. Hide the large title banner above the existing Video to Sticker editor without changing its layout or behaviour.
- Refine the QR Website, Wi-Fi, and SMS icons with smoother vector paths, and remove the redundant PNG label beside LIVE PREVIEW.
- Recover system clipboard access after transient errors by reconnecting arboard and retrying paste reads, while retaining the in-app clipboard fallback.
- Give Video to Sticker its own folded-sticker/play sidebar icon instead of reusing Telegram branding.

## 0.6.1 - 2026-12-08

### Fixed
- Avoid false Wayland “not responding” notifications by disabling swap-interval VSync only in Wayland sessions; X11 keeps its existing VSync behavior.
- Correct Images to PDF move-down indexing and preserve manual ordering after arrow-button reorders.
- Make wizard step buttons navigable, reset per-tool quality defaults, and trim text before generating QR codes.
- Preserve JSON object key order and completed batch outputs after later failures or cancellation; verify that converters created their expected output files.
- Detect CSV separators and decode UTF-8 or Windows-1251 exports, including Russian Excel files; warn about spreadsheet conversions that may alter inferred cell types or omit worksheets.
- Preserve animated GIFs during Resize, Compress, and Grayscale; limit GIF and multi-page TIFF inputs to one PDF page per selected source.
- Account for display-matrix rotation in Video Sticker crop geometry, derive duration from stream timing when needed, and align odd-sized H.264 frames.
- Tone-map PQ/HLG HDR video to SDR BT.709 when FFmpeg's zscale filter is available; refuse unsafe fallback conversion otherwise.
- Retain files dropped during active conversions, recursively import supported files from dropped folders without following symlinks, and resolve localized XDG Downloads paths.
- Remove inherited source metadata from ordinary media conversions; explicitly set the WebM output pixel format.
- Re-detect ImageMagick after installation and cache FFmpeg capability options only after successful detection.
- Support HEIC/HEIF inputs, safer image dimension and pixel-area limits, one-sided resizing without upscaling, lossless PNG compression controls, and auto-oriented metadata-stripped OCR.
- Stage Images to PDF workspaces on the destination filesystem and bound output-pipe draining when helper processes outlive the main command.
- Use FFprobe output flags compatible with older Ubuntu 22.04 packages in preview and sticker export.

### Improved
- Harden external conversion paths and process cleanup; add time limits where supported and preserve completed outputs when a batch fails.
- Require interactive installer consent before system package changes; validate release asset URLs and SHA-256 digests.
- Verify the Fedora RPM signing-key digest and pinned fingerprint, then verify RPM signatures before importing the public key.
- Pin the optional rembg CPU/CLI installer to version 2.0.87 and pin GitHub Actions to immutable commit SHAs.
- Keep build.sh non-mutating, update Arch package CI to avoid partial upgrades, and expand Rust and conversion regression tests.
- Validate the complete Cargo dependency graph in CI and keep Cargo.lock synchronized with enabled features.

## 0.5.1

### Fixed
- Create private temporary directories for conversion intermediates and reserve output names across concurrent ForgeBox instances.
- Stop and join background FFprobe/FFmpeg preview workers when the selected video changes or the editor closes.
- Keep natural image sorting consistent when files are imported in multiple batches, until the user manually reorders pages.
- Make the quick installer skip draft and prerelease GitHub releases and align the rembg Python version range.

### Improved
- Run Clippy in the Linux source CI job; extend image sorting, output reservation, and video-preview lifecycle coverage.

## 0.5.0

### Improved
- Run conversions immediately by default; make multi-task queueing an explicit optional mode.
- Detect the installed FFmpeg frame-sync options, preferring `-fps_mode passthrough` on newer builds and retaining `-vsync 0` for older builds.
- Open the actual output directory through the freedesktop FileManager1 D-Bus interface, with direct file-manager fallbacks instead of default file-opening handlers.

### Added
- Add a Telegram video sticker editor with trim handles, movable square framing, Crop/Fit modes, and VP9 WebM export under the 256 KB limit.
- Add an audio converter for MP3, WAV, FLAC, AAC, M4A, OGG, and Opus with selectable lossy-output bitrates.
- Add a DaVinci Resolve Linux export tool that creates DNxHR MOV files with 24-bit Linear PCM audio.
- Add separate-PDF export for Images to PDF, natural filename sorting, and manual drag-to-reorder.
- Automatically select DNxHR HQ, HQX, or 444 from the source pixel format and bit depth.
- Verify exported DNxHR profile, pixel format, and PCM audio with FFprobe.
- Warn when subtitles, alpha, data streams, attachments, or additional video tracks are not preserved.

### Improved
- Document DaVinci Resolve export profiles, Linux requirements, and media-preservation limits.
- Exercise DNxHR HQ, HQX, YUV 4:4:4, and RGB 4:4:4 encoding in conversion integration tests.

## 0.4.1

### Added
- Offer optional setup of the rembg CPU backend and Russian Tesseract language data from the post-install flow.

### Improved
- Require FFmpeg for audio, video, and GIF features across RPM, DEB, and Arch packages.
- Configure RPM Fusion Free automatically on Fedora and switch from ffmpeg-free to the full FFmpeg build when needed.
- Keep public GitHub Releases focused on installable packages and the RPM verification key; retain intermediate build outputs only as CI artifacts.
- Validate the exact public release asset set before publishing.

## 0.4.0

### Added
- Add a one-command POSIX shell installer for Linux, deployed through GitHub Pages.

### Improved
- Refactor the application UI and conversion engine into focused modules.
- Strengthen conversion integration tests and improve Linux packaging.
- Improve Fedora dependency setup and release build infrastructure.


## 0.3.0-beta.1

### Fixed

- Validate PDF page ranges against the actual page count before splitting or reordering.
- Rotate every page in a multi-page PDF and preserve page counts during PDF operations.
- Treat recoverable qpdf warnings as warnings instead of false conversion failures.
- Isolate LibreOffice conversions from active desktop sessions and other conversions.

### Improved

- Add Fedora dependency setup for OCR and an isolated optional rembg CPU environment.
- Improve native Wayland drag-and-drop compatibility across compositors.
- Validate dropped file types, improve output-directory selection, and reduce thumbnail queue overhead.
- Remove obsolete platform packaging and setup paths and simplify the project around Linux releases.

- Improve native Wayland file-drop compatibility by refreshing `text/uri-list` acceptance during pointer motion and flushing receive requests.
- Avoid restarting copy-action negotiation during an active drag.

## 0.2.0-beta.2

### Added

- Native Wayland external-file drag and drop through a pinned compatibility patch for `winit 0.30.13`.
- Live drag-to-reorder for Images-to-PDF pages, with a visible insertion slot and Escape to cancel.

### Improved

- Enable Wayland and X11 backends together; the desktop entry prefers native Wayland when available.
- Keep an explicit XWayland launcher as a fallback.
- Unify the wizard steps, connecting arrows, and Back/Next controls in one responsive navigation bar.
- Use one dynamic status area in the Save card instead of a separate results panel and duplicate running labels.
- Slightly enlarge body/help typography, correct visible step numbering when Parameters is skipped, and use font-independent vector icons for reorder controls.

## 0.2.0-beta.1

### Added

- Video conversion to MP4, WebM, MKV and MOV using the installed FFmpeg codecs.
- Video quality control and three speed/size presets, with a low-CPU preset selected by default.
- Video-input filtering for conversion and GIF tools, including drag-and-drop validation.

### Improved

- Audio extraction now selects an encoder appropriate to MP3, WAV, AAC, OGG, FLAC or M4A instead of applying one bitrate option to every format.
- GIF export uses a generated palette for cleaner colors and limits processing to two threads.
- Removed nested vertical scroll areas from file lists and image-page previews so mouse-wheel/touchpad behavior is more predictable.
- Reduced release-build work by disabling full LTO and allowing multiple codegen units; the build script no longer builds check/test profiles on every normal release build.
- Tightened page padding and labeled the application as beta.
