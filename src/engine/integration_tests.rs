//! End-to-end tests for the real conversion engines used by ForgeBox.
//! The dedicated CI job installs all mandatory utilities. Local test runs skip
//! a suite when one of its external commands is unavailable.

use super::{
    execute, image_magick_program, os, pdf_page_count, run_magick_owned, temp_dir, Job,
    JobOptions, PdfCompressionProfile, PdfImageFormat, PdfRotation, ResolveProfile,
};
use crate::catalog::ToolId;
use crate::qr::QrCodeOptions;
use image::{Rgba, RgbaImage};
use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

struct Workspace(PathBuf);

impl Workspace {
    fn new(name: &str) -> Self {
        Self(temp_dir(&format!("integration-{name}")).expect("create test workspace"))
    }
    fn path(&self, name: &str) -> PathBuf {
        self.0.join(name)
    }
}
impl Drop for Workspace {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn available(command: &str) -> bool {
    Command::new("sh")
        .args(["-c", "command -v \"$1\" >/dev/null 2>&1", "forgebox-test", command])
        .status()
        .map(|status| status.success())
        .unwrap_or(false)
}

fn require(commands: &[&str], suite: &str) -> bool {
    let missing: Vec<_> = commands.iter().copied().filter(|c| !available(c)).collect();
    if missing.is_empty() {
        true
    } else {
        eprintln!("Skipping {suite} integration suite; missing: {}", missing.join(", "));
        false
    }
}

fn job(tool: ToolId, files: Vec<PathBuf>, output: PathBuf, options: JobOptions) -> Job {
    Job::new(tool, files, output, options).expect("valid integration job")
}

fn outputs(paths: &[PathBuf], count: usize) {
    assert_eq!(paths.len(), count, "unexpected output list: {paths:?}");
    for path in paths {
        let metadata = fs::metadata(path)
            .unwrap_or_else(|error| panic!("output {} missing: {error}", path.display()));
        assert!(metadata.is_file() && metadata.len() > 0, "invalid output: {}", path.display());
    }
}

fn image_fixture(path: &Path, width: u32, height: u32) {
    let image = RgbaImage::from_fn(width, height, |x, y| {
        Rgba([
            ((x * 7 + y * 3) % 255) as u8,
            ((x * 2 + y * 11) % 255) as u8,
            ((x * 13 + y) % 255) as u8,
            255,
        ])
    });
    image.save(path).expect("write image fixture");
}

fn blank_pdf(pages: u32) -> Vec<u8> {
    use std::io::Write;
    let mut objects = vec!["<< /Type /Catalog /Pages 2 0 R >>".to_string()];
    let kids = (0..pages)
        .map(|i| format!("{} 0 R", 3 + i * 2))
        .collect::<Vec<_>>()
        .join(" ");
    objects.push(format!("<< /Type /Pages /Kids [{kids}] /Count {pages} >>"));
    for i in 0..pages {
        let page = 3 + i * 2;
        objects.push(format!(
            "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 612 792] /Contents {} 0 R >>",
            page + 1
        ));
        objects.push("<< /Length 0 >>\nstream\n\nendstream".into());
    }
    let mut pdf = b"%PDF-1.4\n".to_vec();
    let mut offsets = vec![0usize];
    for (i, object) in objects.iter().enumerate() {
        offsets.push(pdf.len());
        writeln!(&mut pdf, "{} 0 obj\n{}\nendobj", i + 1, object).unwrap();
    }
    let xref = pdf.len();
    writeln!(&mut pdf, "xref\n0 {}\n0000000000 65535 f ", offsets.len()).unwrap();
    for offset in offsets.iter().skip(1) {
        writeln!(&mut pdf, "{offset:010} 00000 n ").unwrap();
    }
    writeln!(
        &mut pdf,
        "trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{xref}\n%%EOF",
        offsets.len()
    )
    .unwrap();
    pdf
}

fn write_pdf(path: &Path, pages: u32) {
    fs::write(path, blank_pdf(pages)).expect("write PDF fixture");
}

fn fixture_command(program: &str, args: Vec<OsString>) {
    let result = Command::new(program).args(args).output().expect("launch fixture command");
    assert!(
        result.status.success(),
        "{program} fixture command failed: {}",
        String::from_utf8_lossy(&result.stderr)
    );
}

fn assert_metadata_values_absent(path: &Path, sentinels: &[&str]) {
    let probe = Command::new("ffprobe")
        .args(["-v", "error", "-show_entries", "format_tags:stream_tags", "-of", "json"])
        .arg(path)
        .output()
        .expect("probe exported media metadata");
    assert!(probe.status.success(), "FFprobe failed: {}", String::from_utf8_lossy(&probe.stderr));
    let metadata: serde_json::Value =
        serde_json::from_slice(&probe.stdout).expect("parse exported media metadata");

    let has_value = |expected: &str| {
        let format_has_value = metadata
            .get("format")
            .and_then(|format| format.get("tags"))
            .and_then(serde_json::Value::as_object)
            .map(|tags| tags.values().any(|value| value.as_str() == Some(expected)))
            .unwrap_or(false);
        let stream_has_value = metadata
            .get("streams")
            .and_then(serde_json::Value::as_array)
            .map(|streams| streams.iter().any(|stream| {
                stream.get("tags")
                    .and_then(serde_json::Value::as_object)
                    .map(|tags| tags.values().any(|value| value.as_str() == Some(expected)))
                    .unwrap_or(false)
            }))
            .unwrap_or(false);
        format_has_value || stream_has_value
    };

    for sentinel in sentinels {
        assert!(
            !has_value(sentinel),
            "Output {} retained source metadata value {sentinel}: {metadata}",
            path.display()
        );
    }
}

#[test]
fn image_pdf_normalization_removes_gps_metadata_without_changing_density() {
    if !require(&["exiftool", "identify"], "image PDF metadata") {
        return;
    }

    let ws = Workspace::new("image-pdf-metadata");
    let input = ws.path("source.jpg");
    let normalized = ws.path("normalized.png");

    run_magick_owned(vec![
        os("-size"), os("100x100"), os("xc:white"),
        os("-units"), os("PixelsPerInch"), os("-density"), os("300"),
        os(&input),
    ]).expect("create a 300-DPI JPEG fixture");

    let tagged = Command::new("exiftool")
        .args([
            "-overwrite_original",
            "-GPSLatitude=52.1234",
            "-GPSLatitudeRef=N",
            "-GPSLongitude=4.5678",
            "-GPSLongitudeRef=E",
            "-Comment=Private test location",
        ])
        .arg(&input)
        .output()
        .expect("write GPS metadata to the source image");
    assert!(
        tagged.status.success(),
        "ExifTool could not write GPS metadata: {}",
        String::from_utf8_lossy(&tagged.stderr)
    );

    let source_metadata = Command::new("exiftool")
        .args(["-s3", "-GPS:all"])
        .arg(&input)
        .output()
        .expect("inspect source GPS metadata");
    assert!(source_metadata.status.success());
    assert!(
        !source_metadata.stdout.is_empty(),
        "the fixture must contain GPS metadata before normalization"
    );

    super::images::normalize_pdf_page(&input, &normalized)
        .expect("normalize image for PDF");

    let output_metadata = Command::new("exiftool")
        .args(["-s3", "-GPS:all", "-Comment"])
        .arg(&normalized)
        .output()
        .expect("inspect normalized image metadata");
    assert!(output_metadata.status.success());
    assert!(
        output_metadata.stdout.iter().all(u8::is_ascii_whitespace),
        "normalized PDF page retained location/comment metadata: {}",
        String::from_utf8_lossy(&output_metadata.stdout)
    );

    let density = Command::new("identify")
        .args(["-format", "%x %y %[units]"])
        .arg(&normalized)
        .output()
        .expect("read normalized image density");
    assert!(density.status.success());
    let density = String::from_utf8_lossy(&density.stdout);
    let fields = density.split_whitespace().collect::<Vec<_>>();
    assert_eq!(fields.len(), 3, "unexpected density output: {density}");
    let x = fields[0].parse::<f64>().expect("horizontal density");
    let y = fields[1].parse::<f64>().expect("vertical density");
    let to_dpi = match fields[2] {
        "PixelsPerInch" => 1.0,
        "PixelsPerCentimeter" => 2.54,
        unit => panic!("unexpected density unit {unit}"),
    };
    assert!((x * to_dpi - 300.0).abs() < 1.0, "horizontal DPI changed: {density}");
    assert!((y * to_dpi - 300.0).abs() < 1.0, "vertical DPI changed: {density}");
}

#[test]
fn image_tool_paths_work_with_real_imagemagick_exiftool_and_tesseract() {
    if !require(&[image_magick_program(), "img2pdf", "exiftool", "tesseract", "qpdf"], "images") {
        return;
    }
    let ws = Workspace::new("images");
    let input = ws.path("input.png");
    let second = ws.path("second.png");
    image_fixture(&input, 96, 64);
    image_fixture(&second, 80, 60);

    let converted = execute(job(
        ToolId::ImageConvert,
        vec![input.clone()],
        ws.path("convert"),
        JobOptions::ImageConvert { format: super::ImageFormat::Jpeg },
    )).expect("PNG to JPEG");
    outputs(&converted, 1);
    image::open(&converted[0]).expect("JPEG decodes");

    let resized = execute(job(
        ToolId::ImageResize,
        vec![input.clone()],
        ws.path("resize"),
        JobOptions::ImageResize { width: 32, height: 32 },
    )).expect("resize image");
    outputs(&resized, 1);
    assert_eq!(image::image_dimensions(&resized[0]).unwrap(), (32, 21));

    let compressed = execute(job(
        ToolId::ImageCompress,
        vec![input.clone()],
        ws.path("compress"),
        JobOptions::ImageCompress { quality: 55 },
    )).expect("compress image");
    outputs(&compressed, 1);
    image::open(&compressed[0]).expect("compressed image decodes");

    let gray = execute(job(
        ToolId::ImageGrayscale,
        vec![input.clone()],
        ws.path("gray"),
        JobOptions::None,
    )).expect("grayscale image");
    outputs(&gray, 1);
    assert!(image::open(&gray[0]).unwrap().to_rgba8().pixels()
        .all(|p| p[0] == p[1] && p[1] == p[2]));

    let exif = execute(job(
        ToolId::ExtractExif,
        converted.clone(),
        ws.path("exif"),
        JobOptions::None,
    )).expect("extract EXIF");
    outputs(&exif, 1);
    assert!(serde_json::from_slice::<serde_json::Value>(&fs::read(&exif[0]).unwrap())
        .unwrap().is_array());

    let ocr_image = ws.path("ocr.png");
    run_magick_owned(vec![
        os("-size"), os("900x180"), os("xc:white"), os("-font"), os("DejaVu-Sans"),
        os("-pointsize"), os("72"), os("-fill"), os("black"), os("-gravity"),
        os("center"), os("-annotate"), os("+0+0"), os("FORGEBOX OCR TEST"), os(&ocr_image),
    ]).expect("create OCR fixture");
    let ocr = execute(job(
        ToolId::ImageOcr,
        vec![ocr_image],
        ws.path("ocr"),
        JobOptions::ImageOcr { language: "eng".into() },
    )).expect("Tesseract OCR");
    outputs(&ocr, 1);
    assert!(fs::read_to_string(&ocr[0]).unwrap().to_ascii_uppercase().contains("FORGEBOX"));

    let qr = execute(job(
        ToolId::GenerateQr,
        Vec::new(),
        ws.path("qr"),
        JobOptions::GenerateQr {
            options: QrCodeOptions {
                payload: "https://example.com/forgebox".into(),
                ..QrCodeOptions::default()
            },
        },
    )).expect("generate QR");
    outputs(&qr, 1);
    image::open(&qr[0]).expect("QR is a valid PNG");

    let pdf = execute(job(
        ToolId::ImagesToPdf,
        vec![input.clone(), second.clone()],
        ws.path("images-pdf"),
        JobOptions::ImagesToPdf { combine: true, compress: false, quality: 82 },
    )).expect("images to PDF");
    outputs(&pdf, 1);
    assert_eq!(pdf_page_count(&pdf[0]).unwrap(), 2);

    let separate_pdfs = execute(job(
        ToolId::ImagesToPdf,
        vec![input.clone(), second.clone()],
        ws.path("images-pdf-separate"),
        JobOptions::ImagesToPdf { combine: false, compress: false, quality: 82 },
    )).expect("separate images to PDFs");
    outputs(&separate_pdfs, 2);
    assert!(separate_pdfs.iter().all(|path| pdf_page_count(path).unwrap() == 1));
    assert_ne!(separate_pdfs[0], separate_pdfs[1]);

    let compressed_pdf = execute(job(
        ToolId::ImagesToPdf,
        vec![input.clone()],
        ws.path("images-pdf-compressed"),
        JobOptions::ImagesToPdf { combine: true, compress: true, quality: 65 },
    )).expect("compressed images to PDF");
    outputs(&compressed_pdf, 1);
    assert_eq!(pdf_page_count(&compressed_pdf[0]).unwrap(), 1);

    let tall = ws.path("tall.png");
    image_fixture(&tall, 64, 4_000);
    let paginated = execute(job(
        ToolId::LongPngToPdf,
        vec![tall],
        ws.path("long-pdf"),
        JobOptions::None,
    )).expect("long image to PDF");
    outputs(&paginated, 1);
    assert_eq!(pdf_page_count(&paginated[0]).unwrap(), 2);
}

#[test]
fn optional_rembg_backend_reports_missing_setup_without_model_download() {
    let result = super::run_ok("rembg", vec![os("--help")]);
    if let Err(error) = result {
        assert!(
            error.contains("rembg") && error.contains("not found"),
            "missing optional backend needs an actionable error: {error}"
        );
    } else {
        eprintln!("rembg is installed; skipped model inference to avoid downloading a model in CI.");
    }
}

#[test]
fn pdf_tool_paths_produce_valid_documents_and_page_images() {
    if !require(&["qpdf", "pdfunite", "pdfseparate", "pdftoppm", "gs", "pdftk"], "PDF") {
        return;
    }
    let ws = Workspace::new("pdf");
    let source = ws.path("source.pdf");
    let second = ws.path("second.pdf");
    let watermark = ws.path("watermark.pdf");
    write_pdf(&source, 3);
    write_pdf(&second, 2);
    write_pdf(&watermark, 1);

    let merged = execute(job(ToolId::PdfMerge, vec![source.clone(), second], ws.path("merge"), JobOptions::None))
        .expect("merge PDFs");
    outputs(&merged, 1);
    assert_eq!(pdf_page_count(&merged[0]).unwrap(), 5);

    let split = execute(job(
        ToolId::PdfSplit, vec![source.clone()], ws.path("split"),
        JobOptions::PdfSplit { range: "1,last".into() },
    )).expect("split PDF");
    outputs(&split, 3);
    assert!(split.iter().all(|p| pdf_page_count(p).unwrap() == 1));

    let compressed = execute(job(
        ToolId::PdfCompress, vec![source.clone()], ws.path("compress"),
        JobOptions::PdfCompress { profile: PdfCompressionProfile::Ebook },
    )).expect("compress PDF");
    outputs(&compressed, 1);
    assert_eq!(pdf_page_count(&compressed[0]).unwrap(), 3);

    let rotated = execute(job(
        ToolId::PdfRotate, vec![source.clone()], ws.path("rotate"),
        JobOptions::PdfRotate { rotation: PdfRotation::Degrees90 },
    )).expect("rotate PDF");
    outputs(&rotated, 1);
    assert_eq!(pdf_page_count(&rotated[0]).unwrap(), 3);

    let reordered = execute(job(
        ToolId::PdfReorder, vec![source.clone()], ws.path("reorder"),
        JobOptions::PdfReorder { order: "3,1,2".into() },
    )).expect("reorder PDF pages");
    outputs(&reordered, 1);
    assert_eq!(pdf_page_count(&reordered[0]).unwrap(), 3);

    let rendered = execute(job(
        ToolId::PdfToImages, vec![source.clone()], ws.path("render"),
        JobOptions::PdfToImages { format: PdfImageFormat::Png, dpi: 72 },
    )).expect("PDF to images");
    outputs(&rendered, 3);
    assert!(rendered.iter().all(|p| image::open(p).is_ok()));

    let stamped = execute(job(
        ToolId::PdfWatermark, vec![source], ws.path("stamp"),
        JobOptions::PdfWatermark { watermark_file: watermark },
    )).expect("PDF watermark");
    outputs(&stamped, 1);
    assert_eq!(pdf_page_count(&stamped[0]).unwrap(), 3);
}

#[test]
fn document_and_spreadsheet_tools_convert_all_supported_pairs() {
    if !require(&["libreoffice", "qpdf"], "document/data") {
        return;
    }
    let ws = Workspace::new("documents-data");
    let rtf = ws.path("report.rtf");
    fs::write(
        &rtf,
        r"{\rtf1\ansi\deff0 {\fonttbl {\f0 DejaVu Sans;}}\f0\fs28 ForgeBox document integration test.}",
    ).unwrap();

    let pdf = execute(job(ToolId::DocToPdf, vec![rtf], ws.path("doc-pdf"), JobOptions::None))
        .expect("document to PDF");
    outputs(&pdf, 1);
    assert_eq!(pdf_page_count(&pdf[0]).unwrap(), 1);

    let docx = execute(job(ToolId::PdfToDoc, pdf.clone(), ws.path("pdf-docx"), JobOptions::None))
        .expect("PDF to DOCX");
    outputs(&docx, 1);
    assert_eq!(docx[0].extension().and_then(|e| e.to_str()), Some("docx"));

    let scanned_pdf = ws.path("scanned.pdf");
    write_pdf(&scanned_pdf, 1);
    let no_text_error = execute(job(
        ToolId::PdfToDoc,
        vec![scanned_pdf],
        ws.path("scanned-docx"),
        JobOptions::None,
    )).expect_err("blank/scanned PDFs must not produce an empty DOCX");
    assert!(no_text_error.contains("No selectable text"));

    let csv = ws.path("table.csv");
    let json = ws.path("table.json");
    fs::write(&csv, "name,score\nAda,10\nGrace,20\n").unwrap();
    fs::write(&json, r#"[{"name":"Ada","score":10},{"name":"Grace","score":20}]"#).unwrap();

    let csv_json = execute(job(
        ToolId::DataConvert, vec![csv.clone()], ws.path("csv-json"),
        JobOptions::DataConvert { format: super::DataFormat::Json },
    )).expect("CSV to JSON");
    outputs(&csv_json, 1);
    let parsed: serde_json::Value = serde_json::from_slice(&fs::read(&csv_json[0]).unwrap()).unwrap();
    assert_eq!(parsed[1]["name"], "Grace");

    let json_csv = execute(job(
        ToolId::DataConvert, vec![json.clone()], ws.path("json-csv"),
        JobOptions::DataConvert { format: super::DataFormat::Csv },
    )).expect("JSON to CSV");
    outputs(&json_csv, 1);
    assert!(fs::read_to_string(&json_csv[0]).unwrap().contains("Grace,20"));

    let csv_xlsx = execute(job(
        ToolId::DataConvert, vec![csv], ws.path("csv-xlsx"),
        JobOptions::DataConvert { format: super::DataFormat::Xlsx },
    )).expect("CSV to XLSX");
    outputs(&csv_xlsx, 1);

    let xlsx_csv = execute(job(
        ToolId::DataConvert, csv_xlsx.clone(), ws.path("xlsx-csv"),
        JobOptions::DataConvert { format: super::DataFormat::Csv },
    )).expect("XLSX to CSV");
    outputs(&xlsx_csv, 1);

    let json_xlsx = execute(job(
        ToolId::DataConvert, vec![json], ws.path("json-xlsx"),
        JobOptions::DataConvert { format: super::DataFormat::Xlsx },
    )).expect("JSON to XLSX");
    outputs(&json_xlsx, 1);

    let xlsx_json = execute(job(
        ToolId::DataConvert, csv_xlsx, ws.path("xlsx-json"),
        JobOptions::DataConvert { format: super::DataFormat::Json },
    )).expect("XLSX to JSON");
    outputs(&xlsx_json, 1);
    assert!(serde_json::from_slice::<serde_json::Value>(&fs::read(&xlsx_json[0]).unwrap())
        .unwrap().is_array());
}

#[test]
fn audio_and_video_tools_extract_convert_and_generate_gif() {
    if !require(&["ffmpeg"], "audio/video") {
        return;
    }
    let ws = Workspace::new("media");
    let source = ws.path("sample.mkv");
    fixture_command("ffmpeg", vec![
        os("-y"), os("-hide_banner"), os("-loglevel"), os("error"),
        os("-f"), os("lavfi"), os("-i"), os("color=c=blue:s=160x120:r=10:d=1"),
        os("-f"), os("lavfi"), os("-i"), os("sine=frequency=880:duration=1"),
        os("-shortest"), os("-c:v"), os("libx264"), os("-pix_fmt"), os("yuv420p"),
        os("-c:a"), os("aac"),
        os("-metadata"), os("title=ForgeBox private global title sentinel"),
        os("-metadata"), os("comment=ForgeBox private global comment sentinel"),
        os("-metadata:s:v:0"), os("title=ForgeBox private video stream sentinel"),
        os("-metadata:s:a:0"), os("title=ForgeBox private audio stream sentinel"),
        source.as_os_str().to_os_string(),
    ]);

    let source_probe = Command::new("ffprobe")
        .args(["-v", "error", "-show_entries", "format_tags:stream_tags", "-of", "json"])
        .arg(&source)
        .output()
        .expect("probe source metadata");
    assert!(source_probe.status.success(), "FFprobe failed to inspect source metadata");
    let source_metadata: serde_json::Value =
        serde_json::from_slice(&source_probe.stdout).expect("parse source metadata");
    let private_metadata_sentinels = [
        "ForgeBox private global title sentinel",
        "ForgeBox private global comment sentinel",
        "ForgeBox private video stream sentinel",
        "ForgeBox private audio stream sentinel",
    ];
    let source_metadata_text = source_metadata.to_string();
    for sentinel in &private_metadata_sentinels {
        assert!(
            source_metadata_text.contains(sentinel),
            "The source fixture is missing expected metadata value {sentinel}: {source_metadata}"
        );
    }

    let audio = execute(job(
        ToolId::ExtractAudio, vec![source.clone()], ws.path("audio"),
        JobOptions::ExtractAudio { format: super::AudioFormat::Mp3 },
    )).expect("extract audio");
    outputs(&audio, 1);
    assert_eq!(audio[0].extension().and_then(|e| e.to_str()), Some("mp3"));
    assert_metadata_values_absent(&audio[0], &private_metadata_sentinels);

    for (format, expected_codec) in [
        (super::AudioFormat::Mp3, "mp3"),
        (super::AudioFormat::Wav, "pcm_s16le"),
        (super::AudioFormat::Flac, "flac"),
        (super::AudioFormat::Aac, "aac"),
        (super::AudioFormat::M4a, "aac"),
        (super::AudioFormat::Ogg, "vorbis"),
        (super::AudioFormat::Opus, "opus"),
    ] {
        let converted = execute(job(
            ToolId::AudioConvert,
            vec![source.clone()],
            ws.path(&format!("audio-{}", format.as_str())),
            JobOptions::AudioConvert { format, bitrate: 192 },
        )).unwrap_or_else(|error| panic!("{} audio conversion failed: {error}", format.as_str()));
        outputs(&converted, 1);
        assert_metadata_values_absent(&converted[0], &private_metadata_sentinels);
        assert_eq!(
            converted[0].extension().and_then(|ext| ext.to_str()),
            Some(format.as_str())
        );

        let probe = Command::new("ffprobe")
            .args(["-v", "error", "-show_entries", "stream=codec_type,codec_name", "-of", "json"])
            .arg(&converted[0])
            .output()
            .expect("probe converted audio");
        assert!(probe.status.success(), "FFprobe failed: {}", String::from_utf8_lossy(&probe.stderr));
        let metadata: serde_json::Value = serde_json::from_slice(&probe.stdout).expect("parse audio metadata");
        let streams = metadata["streams"].as_array().expect("audio stream list");
        assert_eq!(streams.len(), 1, "audio conversion should not retain video streams");
        assert_eq!(streams[0]["codec_type"], "audio");
        assert_eq!(streams[0]["codec_name"], expected_codec);
    }

    let video = execute(job(
        ToolId::VideoConvert, vec![source.clone()], ws.path("video"),
        JobOptions::VideoConvert {
            format: super::VideoFormat::Webm,
            preset: super::VideoPreset::Fast,
            quality: 28,
        },
    )).expect("convert video to WebM");
    outputs(&video, 1);
    assert_metadata_values_absent(&video[0], &private_metadata_sentinels);

    let sticker = execute(job(
        ToolId::VideoSticker,
        vec![source.clone()],
        ws.path("sticker"),
        JobOptions::VideoSticker {
            start_ms: 100,
            end_ms: 900,
            fit: super::VideoStickerFit::Crop,
            crop_left: 500,
            crop_top: 500,
            zoom_milli: 1_000,
        },
    )).expect("create Telegram video sticker");
    outputs(&sticker, 1);
    assert_metadata_values_absent(&sticker[0], &private_metadata_sentinels);
    assert_eq!(sticker[0].extension().and_then(|ext| ext.to_str()), Some("webm"));
    assert!(fs::metadata(&sticker[0]).unwrap().len() <= 256 * 1024);
    let sticker_probe = Command::new("ffprobe")
        .args(["-v", "error", "-show_entries", "stream=codec_type,codec_name,width,height:format=duration", "-of", "json"])
        .arg(&sticker[0])
        .output().expect("probe video sticker");
    assert!(sticker_probe.status.success());
    let sticker_info: serde_json::Value = serde_json::from_slice(&sticker_probe.stdout).unwrap();
    let sticker_streams = sticker_info["streams"].as_array().unwrap();
    assert_eq!(sticker_streams.len(), 1);
    assert_eq!(sticker_streams[0]["codec_name"], "vp9");
    assert_eq!(sticker_streams[0]["width"], 512);
    assert_eq!(sticker_streams[0]["height"], 512);
    let sticker_duration: f64 = sticker_info["format"]["duration"].as_str().unwrap().parse().unwrap();
    assert!(sticker_duration <= 3.0);

    let fitted_sticker = execute(job(
        ToolId::VideoSticker,
        vec![source.clone()],
        ws.path("sticker-fit"),
        JobOptions::VideoSticker {
            start_ms: 0,
            end_ms: 900,
            fit: super::VideoStickerFit::Fit,
            crop_left: 500,
            crop_top: 500,
            zoom_milli: 1_000,
        },
    )).expect("create fit-mode Telegram video sticker");
    outputs(&fitted_sticker, 1);
    assert_metadata_values_absent(&fitted_sticker[0], &private_metadata_sentinels);
    assert!(fs::metadata(&fitted_sticker[0]).unwrap().len() <= 256 * 1024);

    let gif = execute(job(
        ToolId::VideoToGif, vec![source], ws.path("gif"),
        JobOptions::VideoToGif { width: 128, fps: 6 },
    )).expect("video to GIF");
    outputs(&gif, 1);
    assert_metadata_values_absent(&gif[0], &private_metadata_sentinels);
    let decoded = image::ImageReader::open(&gif[0]).unwrap()
        .with_guessed_format().unwrap().decode().unwrap();
    assert_eq!(decoded.width(), 128);
}


#[test]
fn davinci_resolve_profile_creates_verified_dnxhr_mov_with_pcm_audio() {
    if !require(&["ffmpeg", "ffprobe"], "DaVinci Resolve") {
        return;
    }

    let encoder_list = Command::new("ffmpeg")
        .args(["-hide_banner", "-encoders"])
        .output()
        .expect("query FFmpeg encoders");
    let encoder_text = format!("{}{}", String::from_utf8_lossy(&encoder_list.stdout), String::from_utf8_lossy(&encoder_list.stderr));
    if !encoder_text.contains("dnxhd") {
        eprintln!("Skipping DaVinci Resolve integration test: this FFmpeg build has no DNxHR encoder.");
        return;
    }

    let ws = Workspace::new("davinci-resolve");
    let input = ws.path("source.mkv");
    fixture_command("ffmpeg", vec![
        os("-y"), os("-hide_banner"), os("-loglevel"), os("error"),
        os("-f"), os("lavfi"), os("-i"), os("testsrc2=size=320x240:rate=25:duration=1"),
        os("-f"), os("lavfi"), os("-i"), os("sine=frequency=1000:sample_rate=48000:duration=1"),
        os("-c:v"), os("mpeg4"), os("-q:v"), os("5"), os("-pix_fmt"), os("yuv420p"),
        os("-c:a"), os("pcm_s16le"), os("-shortest"),
        os("-metadata"), os("title=ForgeBox DaVinci private global sentinel"),
        os("-metadata:s:v:0"), os("title=ForgeBox DaVinci private video stream sentinel"),
        os("-metadata:s:a:0"), os("title=ForgeBox DaVinci private audio stream sentinel"),
        os(&input),
    ]);

    let result = execute(job(
        ToolId::DavinciResolve,
        vec![input],
        ws.path("resolve-output"),
        JobOptions::DavinciResolve { profile: ResolveProfile::Auto },
    )).expect("DaVinci Resolve export should succeed");
    outputs(&result, 1);
    assert_metadata_values_absent(
        &result[0],
        &[
            "ForgeBox DaVinci private global sentinel",
            "ForgeBox DaVinci private video stream sentinel",
            "ForgeBox DaVinci private audio stream sentinel",
        ],
    );
    assert_eq!(result[0].extension().and_then(|ext| ext.to_str()), Some("mov"));

    let probe = Command::new("ffprobe")
        .args([
            "-v", "error",
            "-show_entries", "stream=codec_type,codec_name,profile,pix_fmt,sample_rate",
            "-of", "json",
        ])
        .arg(&result[0])
        .output()
        .expect("probe exported MOV");
    assert!(probe.status.success(), "FFprobe failed: {}", String::from_utf8_lossy(&probe.stderr));
    let metadata: serde_json::Value = serde_json::from_slice(&probe.stdout).expect("parse output metadata");
    let streams = metadata["streams"].as_array().expect("output stream list");
    let video = streams.iter().find(|stream| stream["codec_type"] == "video").expect("video stream");
    assert_eq!(video["codec_name"], "dnxhd");
    assert!(video["profile"].as_str().map(|profile| profile.eq_ignore_ascii_case("DNxHR HQ")).unwrap_or(false), "unexpected DNxHR profile: {}", video["profile"]);
    assert_eq!(video["pix_fmt"], "yuv422p");
    let audio = streams.iter().find(|stream| stream["codec_type"] == "audio").expect("audio stream");
    assert_eq!(audio["codec_name"], "pcm_s24le");
    assert_eq!(audio["sample_rate"], "48000");

    // Exercise the real 10-bit and 4:4:4 encoder paths as well as the common HQ path above.
    for (fixture_name, pixel_format, expected_profile, expected_pix_fmt) in [
        ("source-10bit.mkv", "yuv420p10le", "DNxHR HQX", "yuv422p10le"),
        ("source-444.mkv", "yuv444p10le", "DNxHR 444", "yuv444p10le"),
        ("source-rgb.mkv", "gbrp10le", "DNxHR 444", "gbrp10le"),
    ] {
        let source = ws.path(fixture_name);
        fixture_command("ffmpeg", vec![
            os("-y"), os("-hide_banner"), os("-loglevel"), os("error"),
            os("-f"), os("lavfi"), os("-i"), os("testsrc=size=320x240:rate=25:duration=1"),
            os("-vf"), os(&format!("format={pixel_format}")),
            os("-c:v"), os("ffv1"), os("-level"), os("3"), os(&source),
        ]);

        let encoded = execute(job(
            ToolId::DavinciResolve,
            vec![source],
            ws.path(if pixel_format == "yuv420p10le" { "resolve-hqx" } else { "resolve-444" }),
            JobOptions::DavinciResolve { profile: ResolveProfile::Auto },
        )).unwrap_or_else(|error| panic!("automatic {expected_profile} export failed: {error}"));
        outputs(&encoded, 1);

        let probe = Command::new("ffprobe")
            .args([
                "-v", "error",
                "-show_entries", "stream=codec_type,codec_name,profile,pix_fmt",
                "-of", "json",
            ])
            .arg(&encoded[0])
            .output()
            .expect("probe DNxHR test output");
        assert!(probe.status.success(), "FFprobe failed: {}", String::from_utf8_lossy(&probe.stderr));
        let metadata: serde_json::Value = serde_json::from_slice(&probe.stdout).expect("parse DNxHR output metadata");
        let streams = metadata["streams"].as_array().expect("DNxHR output streams");
        let video = streams.iter().find(|stream| stream["codec_type"] == "video").expect("DNxHR video stream");
        assert_eq!(video["codec_name"], "dnxhd");
        assert!(
            video["profile"].as_str().map(|profile| profile.eq_ignore_ascii_case(expected_profile)).unwrap_or(false),
            "expected {expected_profile}, got {}",
            video["profile"]
        );
        assert_eq!(video["pix_fmt"], expected_pix_fmt, "unexpected pixel format for {fixture_name}");
    }

}
