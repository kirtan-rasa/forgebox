<h1 align="center">ForgeBox</h1>

<p align="center">
  A local desktop toolkit for everyday file conversion.
</p>

<p align="center">
  <a href="https://github.com/kirtan-rasa/forgebox/releases">Releases</a>
  · <a href="CHANGELOG.md">Changelog</a>
  · <a href="LICENSE">GNU AGPL v3.0</a>
</p>

<p align="center">
  <strong>Stable · Linux packages available</strong>
</p>

---

ForgeBox brings common image, PDF, document, spreadsheet, and media tools into one desktop app. It processes files on your computer and uses local command-line utilities for conversion tasks.

## Features

| Area | Tools |
|---|---|
| **Images** | Convert, resize, compress, grayscale, remove backgrounds, extract EXIF, OCR, generate QR codes, create PDFs from images |
| **PDF** | Merge, split, compress, rotate, reorder pages, render pages to images, add watermarks |
| **Documents** | DOC/DOCX → PDF and text-first PDF → DOCX conversion |
| **Data** | CSV ↔ JSON, CSV ↔ XLSX, JSON ↔ XLSX |
| **Audio & video** | Convert audio between MP3, WAV, FLAC, AAC, M4A, OGG, and Opus; extract audio from video; create Telegram VP9 video stickers; convert video, create GIFs, and prepare DNxHR MOV files for DaVinci Resolve on Linux |

### A few useful details

- Batch operations support multiple input files where the tool allows it.
- Audio conversion supports bitrate selection for lossy formats; WAV uses uncompressed 16-bit PCM, while FLAC uses lossless compression. Source metadata is copied when supported.
- Video stickers include full-source playback, a looping animated preview of the selected 512 × 512 crop, and a compact trim editor. Export produces VP9 WebM within Telegram’s 256 KB limit.
- Images-to-PDF includes page previews and drag-to-reorder controls.
- Original files are never overwritten. ForgeBox chooses an unused output name.
- File dialogs and thumbnail generation run outside the UI thread.
- Conversion runs locally. ForgeBox does not upload selected files to a remote conversion service.

Background removal uses the optional `rembg` CPU backend; its model may be downloaded separately on first use. The quick installer can set it up after installation in a dedicated Python virtual environment. Russian OCR language data is also offered as an optional post-install component. LibreOffice and FFmpeg are required for document, spreadsheet, audio, and video tools. Fedora users need the full FFmpeg package from RPM Fusion Free for the H.264 encoder used by video conversion; the quick installer configures this automatically.

## Download

### Quick install

On supported x86_64 and ARM64 Linux systems, run:

```bash
curl -f https://kirtan-rasa.github.io/forgebox/install.sh | sh
```

The installer selects the newest published release with a package matching your distribution and CPU architecture, verifies the package's SHA-256 digest, and installs it through the native package manager. Fedora, Debian/Ubuntu, and Arch Linux ARM are supported on ARM64 (aarch64); standard Arch Linux packages are available for x86_64. A POSIX-compatible sh, curl, and sha256sum are required; Python 3 is installed automatically if it is missing. The installer asks for confirmation before making system package changes and requires an interactive terminal; declining makes no package changes. The package manager then runs in automatic-confirmation mode for the transaction you approved, while sudo may still ask for your password. On Fedora, the installer enables RPM Fusion Free and installs the full FFmpeg build required by ForgeBox's video converter.

On Arch Linux, keep the system fully updated before installing. The installer does not trigger a system-wide upgrade.

### Manual downloads

Get individual packages from [GitHub Releases](https://github.com/kirtan-rasa/forgebox/releases).

| Linux distribution | Package | Install |
|---|---|---|
| Fedora and RPM-based systems (x86_64 / ARM64) | `.rpm` | `sudo dnf install ./forgebox-*.rpm` |
| Debian and Ubuntu (amd64 / arm64) | `.deb` | `sudo apt install ./forgebox_*.deb` |
| Arch Linux (x86_64) and Arch Linux ARM (aarch64) | `.pkg.tar.zst` | `sudo pacman -U ./forgebox-*.pkg.tar.zst` |
| Compatible x86_64 and ARM64 distributions | `.AppImage` | `chmod +x ./forgebox*.AppImage && ./forgebox*.AppImage` |

AppImage is built for x86_64 and ARM64. Pacman packages are built for Arch Linux x86_64 and Arch Linux ARM aarch64. The AppImage contains the ForgeBox application and its packaged shared libraries, but not every conversion engine. Install the external utilities required by the tools you use. RPM, DEB, and Arch packages declare the dependencies available in their respective package repositories.

For package details and RPM signature verification, see [Linux packages](docs/LINUX-PACKAGES.md). For DNxHR profiles, Linux requirements, and export limitations, see [DaVinci Resolve export](docs/DAVINCI-RESOLVE.md).

## Dependencies

ForgeBox uses external tools only for the features that need them.

| Utility | Used for |
|---|---|
| ImageMagick | Image conversion, resizing, compression, and grayscale |
| img2pdf | Assemble image pages into PDFs without relying on ImageMagick's PDF coder |
| Poppler | PDF merge, split, and page rendering |
| Ghostscript, qpdf, pdftk | PDF compression, page operations, and watermarking |
| LibreOffice | Office document and spreadsheet conversion |
| Tesseract OCR | Extracting text from images |
| ExifTool | Reading EXIF metadata |
| FFmpeg | Video conversion, audio extraction, GIF creation, and DNxHR encoding |
| FFprobe | Source inspection and output verification for DaVinci Resolve export |
| `rembg` | Background removal |

QR generation is built into ForgeBox and does not require a separate QR command-line tool. HEIC/HEIF support depends on the ImageMagick build and its format delegates. Video format support still depends on the codecs available in the installed FFmpeg build. FFprobe is normally distributed alongside FFmpeg.

## Build from source

You need stable Rust and Cargo, plus the native development libraries used by `eframe` and `winit`.

On Fedora, install the project dependencies from the repository root:

```bash
bash scripts/install-deps-fedora.sh
```

Then build the release binary:

```bash
bash scripts/build.sh
```

The build script runs `cargo fmt` and `cargo build --release`. To run checks and tests before building:

```bash
FORGEBOX_RUN_CHECKS=1 bash scripts/build.sh
```

The resulting executable is `target/release/forgebox`. The release profile is configured to reduce link time on lower-powered CPUs.

## Wayland drag and drop

ForgeBox currently uses the `eframe 0.29` / `winit 0.30` stack. Its native Wayland backend does not provide the external file-drop events used by the app, so the repository includes a pinned compatibility patch for `winit 0.30.13`.

The patch receives local `text/uri-list` offers through `wl_data_device`, reads them asynchronously, and forwards the paths to the existing egui import flow. It refreshes MIME acceptance while a drag moves over the window for compositor compatibility, while negotiating copy-only actions once per drag.

Implementation notes and the pinned source revision are documented in [Wayland drag and drop](docs/WAYLAND-DRAG-AND-DROP.md). The current integration remains a compatibility patch until the eframe/egui-winit stack can adopt a suitable upstream winit API.

## Documentation

- [Linux packages and RPM signature verification](docs/LINUX-PACKAGES.md)
- [Fedora runtime dependencies](docs/FEDORA-RUNTIME-DEPENDENCIES.md)
- [Wayland drag-and-drop implementation](docs/WAYLAND-DRAG-AND-DROP.md)
- [Changelog](CHANGELOG.md)

The automated release workflow builds and publishes Linux packages.

## Known limitations

- PDF → DOCX extracts selectable text with Poppler and creates an editable DOCX with LibreOffice. It does not preserve page layout or embedded images; scanned PDFs need OCR first.
- Tall-image PDF export currently uses a fixed page-fragment height; paper size and page overlap are not configurable.
- OCR quality depends on the installed Tesseract language data.
- Background removal requires a separately configured `rembg` environment and model.
- External utilities retain their own format restrictions and security policies.

## License

ForgeBox's own code is distributed under the [GNU Affero General Public License v3.0 only](LICENSE) (SPDX identifier: `AGPL-3.0-only`).

Third-party components, including the vendored `winit` and `egui-winit` sources, remain under their respective licenses. See their license files and Cargo manifests.
