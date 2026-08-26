use crate::paths::{ensure_output, tool_path, unique_output};
use crate::types::{JobRequest, JobResult, PdfInfo, ProgressPayload};
use image::{DynamicImage, ImageFormat};
use once_cell::sync::OnceCell;
use pdfium_render::prelude::*;
use printpdf::{Mm, Op, PdfDocument, PdfPage, PdfSaveOptions, Pt, RawImage, XObjectTransform};
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::ffi::OsString;
#[cfg(windows)]
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::{
    Arc, Mutex,
    atomic::{AtomicBool, Ordering},
};
use std::time::{Instant, SystemTime};
use tauri::{AppHandle, Emitter, Manager};
use tokio::io::AsyncReadExt;
use tokio::process::Command;

fn option<'a>(request: &'a JobRequest, key: &str, fallback: &'a str) -> &'a str {
    request
        .options
        .get(key)
        .and_then(Value::as_str)
        .unwrap_or(fallback)
}

pub(crate) fn resolve_qpdf(
    app: &AppHandle,
    request: Option<&JobRequest>,
    custom: &str,
) -> Result<PathBuf, String> {
    let configured = request
        .map(|r| option(r, "qpdfPath", custom))
        .unwrap_or(custom);
    tool_path(app, configured, "pdf/qpdf/qpdf.exe")
}

pub(crate) fn resolve_pdfium(
    app: &AppHandle,
    request: Option<&JobRequest>,
    custom: &str,
) -> Result<PathBuf, String> {
    let configured = request
        .map(|r| option(r, "pdfiumPath", custom))
        .unwrap_or(custom);
    tool_path(app, configured, "pdf/pdfium/pdfium.dll")
}

fn sync_command(path: &Path, args: &[OsString]) -> Result<std::process::Output, String> {
    let mut command = std::process::Command::new(path);
    command.args(args).stdin(Stdio::null());
    #[cfg(windows)]
    command.creation_flags(0x08000000);
    command
        .output()
        .map_err(|e| format!("Unable to start qpdf: {e}"))
}

fn password_arg(password: &str) -> Option<OsString> {
    (!password.is_empty() && !password.contains('\0'))
        .then(|| OsString::from(format!("--password={password}")))
}

fn qpdf_error(stderr: &[u8], fallback: &str) -> String {
    let text = String::from_utf8_lossy(stderr);
    let lower = text.to_ascii_lowercase();
    if lower.contains("invalid password") || lower.contains("password is incorrect") {
        "PASSWORD REQUIRED: The supplied PDF password is not correct.".into()
    } else if lower.contains("password") && lower.contains("required") {
        "PASSWORD REQUIRED: Enter the known password for this encrypted PDF.".into()
    } else if lower.contains("damaged")
        || lower.contains("xref")
        || lower.contains("unable to find trailer")
        || lower.contains("not a pdf")
    {
        format!(
            "CORRUPTED PDF: {}",
            text.lines()
                .rev()
                .find(|v| !v.trim().is_empty())
                .unwrap_or(fallback)
                .trim()
        )
    } else {
        format!(
            "PDF ERROR: {}",
            text.lines()
                .rev()
                .find(|v| !v.trim().is_empty())
                .unwrap_or(fallback)
                .trim()
        )
    }
}

fn inspect_pdf_sync(qpdf: &Path, path: &Path, password: &str) -> Result<PdfInfo, String> {
    if !path.is_file() {
        return Err(format!("PDF file does not exist: {}", path.display()));
    }
    let encrypted_output = sync_command(
        qpdf,
        &[
            OsString::from("--is-encrypted"),
            path.as_os_str().to_os_string(),
        ],
    )?;
    let encrypted = encrypted_output.status.success();
    if encrypted_output
        .status
        .code()
        .is_some_and(|code| code != 0 && code != 2)
    {
        return Err(qpdf_error(
            &encrypted_output.stderr,
            "Unable to inspect PDF encryption",
        ));
    }
    let mut args = Vec::new();
    if let Some(password) = password_arg(password) {
        args.push(password);
    }
    args.extend([
        OsString::from("--show-npages"),
        path.as_os_str().to_os_string(),
    ]);
    let output = sync_command(qpdf, &args)?;
    if !output.status.success() {
        if encrypted && password.is_empty() {
            return Ok(PdfInfo {
                path: path.to_string_lossy().into_owned(),
                pages: 0,
                size: std::fs::metadata(path).map(|m| m.len()).unwrap_or(0),
                encrypted: true,
                password_required: true,
            });
        }
        return Err(qpdf_error(&output.stderr, "Unable to read PDF page count"));
    }
    let pages = String::from_utf8_lossy(&output.stdout)
        .trim()
        .parse::<usize>()
        .map_err(|_| "PDF ERROR: qpdf returned an invalid page count".to_string())?;
    Ok(PdfInfo {
        path: path.to_string_lossy().into_owned(),
        pages,
        size: std::fs::metadata(path).map(|m| m.len()).unwrap_or(0),
        encrypted,
        password_required: false,
    })
}

#[tauri::command]
pub async fn inspect_pdf(
    app: AppHandle,
    path: String,
    password: Option<String>,
    qpdf_path: Option<String>,
) -> Result<PdfInfo, String> {
    let qpdf = resolve_qpdf(&app, None, qpdf_path.as_deref().unwrap_or(""))?;
    tauri::async_runtime::spawn_blocking(move || {
        inspect_pdf_sync(&qpdf, Path::new(&path), password.as_deref().unwrap_or(""))
    })
    .await
    .map_err(|e| e.to_string())?
}

static PDFIUM_ENGINE: OnceCell<Result<Mutex<Pdfium>, String>> = OnceCell::new();

pub(crate) fn with_pdfium<T>(
    path: &Path,
    operation: impl FnOnce(&Pdfium) -> Result<T, String>,
) -> Result<T, String> {
    let engine = PDFIUM_ENGINE.get_or_init(|| {
        Pdfium::bind_to_library(path)
            .map(Pdfium::new)
            .map(Mutex::new)
            .map_err(|e| format!("Unable to load PDFium: {e}"))
    });
    let engine = engine.as_ref().map_err(Clone::clone)?;
    let guard = engine
        .lock()
        .map_err(|_| "PDFium engine lock failed".to_string())?;
    operation(&guard)
}

fn preview_cache_path(
    app: &AppHandle,
    path: &Path,
    page: usize,
    width: u16,
    password: &str,
) -> Result<PathBuf, String> {
    let metadata = std::fs::metadata(path).map_err(|e| e.to_string())?;
    let modified = metadata
        .modified()
        .unwrap_or(SystemTime::UNIX_EPOCH)
        .duration_since(SystemTime::UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    let mut hasher = Sha256::new();
    hasher.update(path.to_string_lossy().as_bytes());
    hasher.update(metadata.len().to_le_bytes());
    hasher.update(modified.to_le_bytes());
    hasher.update(page.to_le_bytes());
    hasher.update(width.to_le_bytes());
    hasher.update(password.as_bytes());
    let folder = app
        .path()
        .app_cache_dir()
        .map_err(|e| e.to_string())?
        .join("pdf-previews");
    std::fs::create_dir_all(&folder).map_err(|e| e.to_string())?;
    Ok(folder.join(format!("{}.png", hex::encode(hasher.finalize()))))
}

fn render_preview_sync(
    dll: &Path,
    input: &Path,
    page: usize,
    width: u16,
    password: &str,
    output: &Path,
) -> Result<(), String> {
    if output.is_file() {
        return Ok(());
    }
    with_pdfium(dll, |pdfium| {
        let document = pdfium
            .load_pdf_from_file(input, (!password.is_empty()).then_some(password))
            .map_err(|e| format!("Unable to open PDF in PDFium: {e}"))?;
        if page == 0 || page > document.pages().len() as usize {
            return Err(format!("Page {page} is outside this PDF"));
        }
        let rendered = document
            .pages()
            .get((page - 1) as i32)
            .map_err(|e| e.to_string())?
            .render_with_config(
                &PdfRenderConfig::new()
                    .set_target_width(width.clamp(96, 1200) as i32)
                    .set_maximum_height(1800),
            )
            .map_err(|e| format!("Unable to render PDF preview: {e}"))?
            .as_image()
            .map_err(|e| e.to_string())?;
        rendered
            .save_with_format(output, ImageFormat::Png)
            .map_err(|e| format!("Unable to save PDF preview: {e}"))
    })
}

#[tauri::command]
pub async fn render_pdf_preview(
    app: AppHandle,
    path: String,
    page: usize,
    width: Option<u16>,
    password: Option<String>,
    pdfium_path: Option<String>,
) -> Result<String, String> {
    let input = PathBuf::from(path);
    let password = password.unwrap_or_default();
    let width = width.unwrap_or(260).clamp(96, 1200);
    let output = preview_cache_path(&app, &input, page, width, &password)?;
    let dll = resolve_pdfium(&app, None, pdfium_path.as_deref().unwrap_or(""))?;
    let output_clone = output.clone();
    tauri::async_runtime::spawn_blocking(move || {
        render_preview_sync(&dll, &input, page, width, &password, &output_clone)
    })
    .await
    .map_err(|e| e.to_string())??;
    Ok(output.to_string_lossy().into_owned())
}

async fn run_qpdf(
    qpdf: &Path,
    args: &[OsString],
    token: Arc<AtomicBool>,
) -> Result<String, String> {
    let mut command = Command::new(qpdf);
    command
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true);
    #[cfg(windows)]
    command.creation_flags(0x08000000);
    let mut child = command
        .spawn()
        .map_err(|e| format!("Unable to start qpdf: {e}"))?;
    let stdout = child.stdout.take().ok_or("Unable to read qpdf output")?;
    let stderr = child
        .stderr
        .take()
        .ok_or("Unable to read qpdf diagnostics")?;
    let stdout_task = tokio::spawn(async move {
        let mut bytes = Vec::new();
        let _ = stdout.take(2_000_000).read_to_end(&mut bytes).await;
        bytes
    });
    let stderr_task = tokio::spawn(async move {
        let mut bytes = Vec::new();
        let _ = stderr.take(2_000_000).read_to_end(&mut bytes).await;
        bytes
    });
    let status = loop {
        tokio::select! {
            result = child.wait() => break result.map_err(|e| format!("Unable to wait for qpdf: {e}"))?,
            _ = tokio::time::sleep(std::time::Duration::from_millis(100)) => {
                if token.load(Ordering::SeqCst) { let _ = child.kill().await; let _ = child.wait().await; return Err("Job cancelled".into()); }
            }
        }
    };
    let stdout = stdout_task.await.unwrap_or_default();
    let stderr = stderr_task.await.unwrap_or_default();
    if !status.success() {
        return Err(qpdf_error(&stderr, "qpdf could not process this document"));
    }
    Ok(String::from_utf8_lossy(&stdout).into_owned())
}

fn emit(
    app: &AppHandle,
    request: &JobRequest,
    percent: f64,
    phase: &str,
    filename: &str,
    indeterminate: bool,
) {
    let _ = app.emit(
        "job-progress",
        ProgressPayload {
            job_id: request.job_id.clone(),
            percent,
            processed_seconds: 0.0,
            eta_seconds: None,
            filename: filename.into(),
            phase: phase.into(),
            downloaded_bytes: None,
            total_bytes: None,
            speed_bytes: None,
            indeterminate,
        },
    );
}

fn add_password(args: &mut Vec<OsString>, password: &str) {
    if let Some(arg) = password_arg(password) {
        args.push(arg);
    }
}

fn page_groups(mode: &str, spec: &str, every: usize, pages: usize) -> Result<Vec<String>, String> {
    if pages == 0 {
        return Err("PDF has no pages".into());
    }
    match mode {
        "every" => Ok((1..=pages).map(|p| p.to_string()).collect()),
        "everyN" => {
            let every = every.clamp(1, pages);
            Ok((1..=pages)
                .step_by(every)
                .map(|start| format!("{start}-{}", (start + every - 1).min(pages)))
                .collect())
        }
        _ => {
            let mut groups = Vec::new();
            for part in spec.split(',').map(str::trim).filter(|v| !v.is_empty()) {
                let normalized = if let Some((a, b)) = part.split_once('-') {
                    let start = a
                        .trim()
                        .parse::<usize>()
                        .map_err(|_| format!("Invalid page range: {part}"))?;
                    let end = b
                        .trim()
                        .parse::<usize>()
                        .map_err(|_| format!("Invalid page range: {part}"))?;
                    if start == 0 || end < start || end > pages {
                        return Err(format!("Page range is outside 1-{pages}: {part}"));
                    }
                    format!("{start}-{end}")
                } else {
                    let page = part
                        .parse::<usize>()
                        .map_err(|_| format!("Invalid page number: {part}"))?;
                    if page == 0 || page > pages {
                        return Err(format!("Page is outside 1-{pages}: {page}"));
                    }
                    page.to_string()
                };
                groups.push(normalized);
            }
            if groups.is_empty() {
                Err("Enter at least one page or range".into())
            } else {
                Ok(groups)
            }
        }
    }
}

fn numbered_output(base: &Path, index: usize, extension: &str) -> PathBuf {
    let parent = base.parent().unwrap_or_else(|| Path::new("."));
    let stem = base
        .file_stem()
        .and_then(|v| v.to_str())
        .unwrap_or("output");
    unique_output(&parent.join(format!("{stem}_{index:03}.{extension}")))
}

async fn qpdf_operation(
    app: &AppHandle,
    request: &JobRequest,
    token: Arc<AtomicBool>,
) -> Result<(PathBuf, u64, String), String> {
    let qpdf = resolve_qpdf(app, Some(request), "")?;
    let output = ensure_output(Path::new(
        request
            .output
            .as_ref()
            .ok_or("No output path was provided")?,
    ))?;
    let password = option(request, "password", "");
    let filename = output.file_name().and_then(|v| v.to_str()).unwrap_or("PDF");
    emit(app, request, 0.0, "processing PDF", filename, true);
    match request.action.as_str() {
        "pdf.merge" => {
            if request.inputs.len() < 2 {
                return Err("MERGE PDF requires at least two files".into());
            }
            let mut args = vec![OsString::from("--empty"), OsString::from("--pages")];
            for input in &request.inputs {
                if !Path::new(input).is_file() {
                    return Err(format!("PDF file is missing: {input}"));
                }
                args.push(OsString::from(input));
                add_password(&mut args, password);
                args.push(OsString::from("1-z"));
            }
            args.extend([OsString::from("--"), output.as_os_str().to_os_string()]);
            run_qpdf(&qpdf, &args, token).await?;
            let bytes = std::fs::metadata(&output).map(|m| m.len()).unwrap_or(0);
            Ok((
                output,
                bytes,
                format!("Merged {} PDFs in the selected order", request.inputs.len()),
            ))
        }
        "pdf.compress" => {
            let input = Path::new(request.inputs.first().ok_or("No PDF selected")?);
            let quality = match option(request, "compression", "balanced") {
                "light" => "85",
                "strong" => "48",
                _ => "68",
            };
            let mut args = Vec::new();
            add_password(&mut args, password);
            args.push(input.as_os_str().to_os_string());
            args.extend([
                OsString::from("--object-streams=generate"),
                OsString::from("--stream-data=compress"),
                OsString::from("--recompress-flate"),
                OsString::from("--compression-level=9"),
                OsString::from("--remove-unreferenced-resources=auto"),
                OsString::from("--optimize-images"),
                OsString::from(format!("--jpeg-quality={quality}")),
                output.as_os_str().to_os_string(),
            ]);
            run_qpdf(&qpdf, &args, token).await?;
            let bytes = std::fs::metadata(&output).map(|m| m.len()).unwrap_or(0);
            Ok((
                output,
                bytes,
                format!(
                    "Real qpdf stream and image optimization completed at JPEG quality {quality}; vector text was preserved"
                ),
            ))
        }
        "pdf.reorder" => {
            let input = Path::new(request.inputs.first().ok_or("No PDF selected")?);
            let pages = request
                .options
                .get("pages")
                .and_then(Value::as_array)
                .ok_or("No page order was supplied")?;
            if pages.is_empty() {
                return Err("Keep at least one PDF page".into());
            }
            let mut order = Vec::new();
            let mut rotations = Vec::new();
            for (position, entry) in pages.iter().enumerate() {
                let page = entry
                    .get("page")
                    .and_then(Value::as_u64)
                    .ok_or("Invalid page order")?;
                if page == 0 || page > 100_000 {
                    return Err("Invalid PDF page number".into());
                }
                order.push(page.to_string());
                let rotation = entry
                    .get("rotation")
                    .and_then(Value::as_i64)
                    .unwrap_or(0)
                    .rem_euclid(360);
                if rotation != 0 {
                    rotations.push(format!("--rotate=+{rotation}:{}", position + 1));
                }
            }
            let mut args = vec![
                OsString::from("--empty"),
                OsString::from("--pages"),
                input.as_os_str().to_os_string(),
            ];
            add_password(&mut args, password);
            args.extend([OsString::from(order.join(",")), OsString::from("--")]);
            args.extend(rotations.into_iter().map(OsString::from));
            args.push(output.as_os_str().to_os_string());
            run_qpdf(&qpdf, &args, token).await?;
            let bytes = std::fs::metadata(&output).map(|m| m.len()).unwrap_or(0);
            Ok((
                output,
                bytes,
                "Reordered, rotated and/or removed PDF pages".into(),
            ))
        }
        "pdf.split" => {
            let input = Path::new(request.inputs.first().ok_or("No PDF selected")?);
            let info = inspect_pdf_sync(&qpdf, input, password)?;
            if info.password_required {
                return Err("PASSWORD REQUIRED: Enter the known password for this PDF.".into());
            }
            let groups = page_groups(
                option(request, "splitMode", "every"),
                option(request, "ranges", ""),
                request
                    .options
                    .get("everyN")
                    .and_then(Value::as_u64)
                    .unwrap_or(1) as usize,
                info.pages,
            )?;
            let mut total = 0;
            let mut first = None;
            for (index, range) in groups.iter().enumerate() {
                if token.load(Ordering::SeqCst) {
                    return Err("Job cancelled".into());
                }
                let target = numbered_output(&output, index + 1, "pdf");
                let mut args = vec![
                    OsString::from("--empty"),
                    OsString::from("--pages"),
                    input.as_os_str().to_os_string(),
                ];
                add_password(&mut args, password);
                args.extend([
                    OsString::from(range),
                    OsString::from("--"),
                    target.as_os_str().to_os_string(),
                ]);
                run_qpdf(&qpdf, &args, token.clone()).await?;
                total += std::fs::metadata(&target).map(|m| m.len()).unwrap_or(0);
                if first.is_none() {
                    first = Some(target);
                }
                emit(
                    app,
                    request,
                    (index + 1) as f64 / groups.len() as f64 * 99.5,
                    "splitting PDF",
                    filename,
                    false,
                );
            }
            Ok((
                first.ok_or("No split files were created")?,
                total,
                format!("Created {} PDF files", groups.len()),
            ))
        }
        _ => Err(format!("Unknown qpdf operation: {}", request.action)),
    }
}

fn images_to_pdf_sync(
    app: Option<&AppHandle>,
    request: &JobRequest,
    token: Arc<AtomicBool>,
    output: &Path,
) -> Result<(u64, String), String> {
    if request.inputs.is_empty() {
        return Err("Select at least one image".into());
    }
    if request.inputs.len() > 500 {
        return Err("Images to PDF is limited to 500 images per job for memory safety".into());
    }
    let total_input_bytes: u64 = request
        .inputs
        .iter()
        .filter_map(|path| std::fs::metadata(path).ok().map(|meta| meta.len()))
        .sum();
    if total_input_bytes > 1024 * 1024 * 1024 {
        return Err("Images to PDF source data exceeds the 1 GB per-job safety limit".into());
    }
    let page_mode = option(request, "pageSize", "a4");
    let fit_mode = option(request, "imageMode", "fit");
    let mut document = PdfDocument::new("Pixel Media Toolbox image collection");
    let mut pages = Vec::new();
    for (index, input) in request.inputs.iter().enumerate() {
        if token.load(Ordering::SeqCst) {
            return Err("Job cancelled".into());
        }
        let bytes = std::fs::read(input)
            .map_err(|e| format!("Unable to read image {}: {e}", Path::new(input).display()))?;
        if bytes.len() > 200 * 1024 * 1024 {
            return Err("An image exceeds the 200 MB safety limit".into());
        }
        let mut warnings = Vec::new();
        let raw = RawImage::decode_from_bytes(&bytes, &mut warnings)
            .map_err(|e| format!("Unable to decode image {}: {e}", Path::new(input).display()))?;
        let (page_w_mm, page_h_mm, margin_mm) = if page_mode == "original" {
            (
                raw.width as f32 / 96.0 * 25.4,
                raw.height as f32 / 96.0 * 25.4,
                0.0,
            )
        } else {
            (210.0, 297.0, 10.0)
        };
        let page_w_pt = page_w_mm * 72.0 / 25.4;
        let page_h_pt = page_h_mm * 72.0 / 25.4;
        let margin_pt = margin_mm * 72.0 / 25.4;
        let image_w_pt = raw.width as f32 * 72.0 / 300.0;
        let image_h_pt = raw.height as f32 * 72.0 / 300.0;
        let scale = if page_mode == "original" {
            96.0 / 300.0
        } else {
            let x = (page_w_pt - margin_pt * 2.0) / image_w_pt;
            let y = (page_h_pt - margin_pt * 2.0) / image_h_pt;
            if fit_mode == "fill" {
                x.max(y)
            } else {
                x.min(y)
            }
        };
        let rendered_w = image_w_pt * scale;
        let rendered_h = image_h_pt * scale;
        let image_id = document.add_image(&raw);
        pages.push(PdfPage::new(
            Mm(page_w_mm),
            Mm(page_h_mm),
            vec![Op::UseXobject {
                id: image_id,
                transform: XObjectTransform {
                    translate_x: Some(Pt((page_w_pt - rendered_w) / 2.0)),
                    translate_y: Some(Pt((page_h_pt - rendered_h) / 2.0)),
                    scale_x: Some(scale),
                    scale_y: Some(scale),
                    dpi: Some(300.0),
                    ..Default::default()
                },
            }],
        ));
        if let Some(app) = app {
            emit(
                app,
                request,
                (index + 1) as f64 / request.inputs.len() as f64 * 90.0,
                "building PDF",
                output.file_name().and_then(|v| v.to_str()).unwrap_or("PDF"),
                false,
            );
        }
    }
    let bytes = document
        .with_pages(pages)
        .save(&PdfSaveOptions::default(), &mut Vec::new());
    std::fs::write(output, &bytes).map_err(|e| format!("Unable to save PDF: {e}"))?;
    Ok((
        bytes.len() as u64,
        format!(
            "Created a {}-page PDF from ordered images",
            request.inputs.len()
        ),
    ))
}

fn save_rendered_image(image: DynamicImage, output: &Path, format: &str) -> Result<(), String> {
    match format {
        "jpg" | "jpeg" => {
            let file = std::fs::File::create(output).map_err(|e| e.to_string())?;
            let mut encoder = image::codecs::jpeg::JpegEncoder::new_with_quality(
                std::io::BufWriter::new(file),
                92,
            );
            encoder.encode_image(&image).map_err(|e| e.to_string())
        }
        "webp" => image
            .save_with_format(output, ImageFormat::WebP)
            .map_err(|e| e.to_string()),
        _ => image
            .save_with_format(output, ImageFormat::Png)
            .map_err(|e| e.to_string()),
    }
}

fn pdf_to_images_sync(
    app: Option<&AppHandle>,
    request: &JobRequest,
    token: Arc<AtomicBool>,
    dll: &Path,
    output: &Path,
) -> Result<(PathBuf, u64, String), String> {
    let input = Path::new(request.inputs.first().ok_or("No PDF selected")?);
    let password = option(request, "password", "");
    let format = match option(request, "imageFormat", "png") {
        "jpg" | "jpeg" => "jpg",
        "webp" => "webp",
        _ => "png",
    };
    let dpi = match option(request, "dpi", "screen") {
        "print" => 150.0,
        "high" => 300.0,
        _ => 72.0,
    };
    with_pdfium(dll, |pdfium| {
        let document = pdfium
            .load_pdf_from_file(input, (!password.is_empty()).then_some(password))
            .map_err(|e| format!("Unable to open PDF in PDFium: {e}"))?;
        let count = document.pages().len() as usize;
        if count == 0 {
            return Err("PDF has no pages".into());
        }
        let mut first = None;
        let mut total = 0;
        for (index, page) in document.pages().iter().enumerate() {
            if token.load(Ordering::SeqCst) {
                return Err("Job cancelled".into());
            }
            let width = (page.width().value * dpi / 72.0)
                .round()
                .clamp(1.0, 12_000.0) as i32;
            let height = (page.height().value * dpi / 72.0)
                .round()
                .clamp(1.0, 12_000.0) as i32;
            if width as u64 * height as u64 > 120_000_000 {
                return Err("Rendered page would exceed the 120 megapixel memory limit".into());
            }
            let rendered = page
                .render_with_config(&PdfRenderConfig::new().set_target_size(width, height))
                .map_err(|e| format!("Unable to render page {}: {e}", index + 1))?
                .as_image()
                .map_err(|e| e.to_string())?;
            let target = numbered_output(output, index + 1, format);
            save_rendered_image(rendered, &target, format)?;
            total += std::fs::metadata(&target).map(|m| m.len()).unwrap_or(0);
            if first.is_none() {
                first = Some(target);
            }
            if let Some(app) = app {
                emit(
                    app,
                    request,
                    (index + 1) as f64 / count as f64 * 99.5,
                    "rendering PDF pages",
                    output.file_name().and_then(|v| v.to_str()).unwrap_or("PDF"),
                    false,
                );
            }
        }
        Ok((
            first.ok_or("No page images were created")?,
            total,
            format!(
                "Rendered {count} pages at {dpi:.0} DPI as {}",
                format.to_ascii_uppercase()
            ),
        ))
    })
}

pub async fn process_pdf(
    app: &AppHandle,
    request: &JobRequest,
    token: Arc<AtomicBool>,
) -> Result<JobResult, String> {
    let started = Instant::now();
    for input in &request.inputs {
        if !Path::new(input).is_file() {
            return Err(format!("Input file is missing: {input}"));
        }
    }
    let original_bytes = request
        .inputs
        .iter()
        .filter_map(|p| std::fs::metadata(p).ok().map(|m| m.len()))
        .sum();
    let (output, result_bytes, details) = match request.action.as_str() {
        "pdf.merge" | "pdf.compress" | "pdf.split" | "pdf.reorder" => {
            qpdf_operation(app, request, token.clone()).await?
        }
        "pdf.images_to_pdf" => {
            let output = ensure_output(Path::new(
                request
                    .output
                    .as_ref()
                    .ok_or("No output path was provided")?,
            ))?;
            let app_clone = app.clone();
            let request_clone = request.clone();
            let token_clone = token.clone();
            let output_clone = output.clone();
            let (bytes, detail) = tauri::async_runtime::spawn_blocking(move || {
                images_to_pdf_sync(Some(&app_clone), &request_clone, token_clone, &output_clone)
            })
            .await
            .map_err(|e| e.to_string())??;
            (output, bytes, detail)
        }
        "pdf.to_images" => {
            let output = ensure_output(Path::new(
                request
                    .output
                    .as_ref()
                    .ok_or("No output path was provided")?,
            ))?;
            let dll = resolve_pdfium(app, Some(request), "")?;
            let app_clone = app.clone();
            let request_clone = request.clone();
            let token_clone = token.clone();
            let output_clone = output.clone();
            tauri::async_runtime::spawn_blocking(move || {
                pdf_to_images_sync(
                    Some(&app_clone),
                    &request_clone,
                    token_clone,
                    &dll,
                    &output_clone,
                )
            })
            .await
            .map_err(|e| e.to_string())??
        }
        _ => return Err(format!("Unknown PDF operation: {}", request.action)),
    };
    if token.load(Ordering::SeqCst) {
        return Err("Job cancelled".into());
    }
    emit(
        app,
        request,
        100.0,
        "done",
        output.file_name().and_then(|v| v.to_str()).unwrap_or("PDF"),
        false,
    );
    Ok(JobResult {
        job_id: request.job_id.clone(),
        output: output.to_string_lossy().into_owned(),
        original_bytes,
        result_bytes,
        duration_ms: started.elapsed().as_millis(),
        details,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn parses_page_groups_with_bounds() {
        assert_eq!(
            page_groups("ranges", "1-3,5,8-10", 1, 10).unwrap(),
            vec!["1-3", "5", "8-10"]
        );
        assert_eq!(
            page_groups("everyN", "", 3, 8).unwrap(),
            vec!["1-3", "4-6", "7-8"]
        );
        assert!(page_groups("ranges", "0-2", 1, 4).is_err());
        assert!(page_groups("ranges", "2-8", 1, 4).is_err());
    }

    #[test]
    #[ignore = "requires generated tmp/pdfs fixtures and fetched PDF engine binaries"]
    fn acceptance_pdfium_printpdf_encryption_and_corruption() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .unwrap()
            .to_path_buf();
        let fixtures = root.join("tmp/pdfs/fixtures");
        let smoke = root.join("tmp/pdfs/smoke-rust");
        if smoke.exists() {
            std::fs::remove_dir_all(&smoke).unwrap();
        }
        std::fs::create_dir_all(&smoke).unwrap();
        let qpdf = root.join("src-tauri/resources/tools/pdf/qpdf/qpdf.exe");
        let pdfium = root.join("src-tauri/resources/tools/pdf/pdfium/pdfium.dll");
        assert_eq!(
            inspect_pdf_sync(&qpdf, &fixtures.join("normal-2-pages.pdf"), "")
                .unwrap()
                .pages,
            2
        );
        assert_eq!(
            inspect_pdf_sync(&qpdf, &fixtures.join("normal-10-pages.pdf"), "")
                .unwrap()
                .pages,
            10
        );
        assert!(
            inspect_pdf_sync(&qpdf, &fixtures.join("encrypted-pixel123.pdf"), "")
                .unwrap()
                .password_required
        );
        assert_eq!(
            inspect_pdf_sync(&qpdf, &fixtures.join("encrypted-pixel123.pdf"), "pixel123")
                .unwrap()
                .pages,
            2
        );
        assert!(inspect_pdf_sync(&qpdf, &fixtures.join("corrupted.pdf"), "").is_err());
        render_preview_sync(
            &pdfium,
            &fixtures.join("normal-10-pages.pdf"),
            7,
            320,
            "",
            &smoke.join("preview-page-7.png"),
        )
        .unwrap();
        let token = Arc::new(AtomicBool::new(false));
        let image_request = JobRequest {
            job_id: "images-smoke".into(),
            action: "pdf.images_to_pdf".into(),
            inputs: vec![
                fixtures.join("image-a.png").to_string_lossy().into_owned(),
                fixtures.join("image-b.png").to_string_lossy().into_owned(),
            ],
            output: Some(
                smoke
                    .join("images-to-pdf.pdf")
                    .to_string_lossy()
                    .into_owned(),
            ),
            options: json!({"pageSize":"a4","imageMode":"fit"}),
        };
        images_to_pdf_sync(
            None,
            &image_request,
            token.clone(),
            &smoke.join("images-to-pdf.pdf"),
        )
        .unwrap();
        assert_eq!(
            inspect_pdf_sync(&qpdf, &smoke.join("images-to-pdf.pdf"), "")
                .unwrap()
                .pages,
            2
        );
        let render_request = JobRequest {
            job_id: "render-smoke".into(),
            action: "pdf.to_images".into(),
            inputs: vec![
                fixtures
                    .join("normal-2-pages.pdf")
                    .to_string_lossy()
                    .into_owned(),
            ],
            output: Some(smoke.join("to-images.png").to_string_lossy().into_owned()),
            options: json!({"imageFormat":"png","dpi":"screen"}),
        };
        let (_, _, details) = pdf_to_images_sync(
            None,
            &render_request,
            token,
            &pdfium,
            &smoke.join("to-images.png"),
        )
        .unwrap();
        assert!(details.contains("Rendered 2 pages"));
        assert!(smoke.join("to-images_001.png").is_file());
        assert!(smoke.join("to-images_002.png").is_file());
    }
}
