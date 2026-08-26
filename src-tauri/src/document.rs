use crate::pdf_tools::{resolve_pdfium, resolve_qpdf, with_pdfium};
use crate::types::{JobRequest, JobResult, ProgressPayload};
use pdfium_render::prelude::*;
use serde_json::Value;
use std::ffi::OsString;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};
use std::time::Instant;
use tauri::{AppHandle, Emitter, Manager};
use zip::{ZipWriter, write::SimpleFileOptions};

fn opt<'a>(req: &'a JobRequest, key: &str, fallback: &'a str) -> &'a str {
    req.options
        .get(key)
        .and_then(Value::as_str)
        .unwrap_or(fallback)
}
fn emit(app: &AppHandle, req: &JobRequest, percent: f64, phase: &str) {
    let _ = app.emit(
        "job-progress",
        ProgressPayload {
            job_id: req.job_id.clone(),
            percent,
            processed_seconds: 0.0,
            eta_seconds: None,
            filename: req
                .inputs
                .first()
                .and_then(|p| Path::new(p).file_name())
                .and_then(|v| v.to_str())
                .unwrap_or("document")
                .into(),
            phase: phase.into(),
            downloaded_bytes: None,
            total_bytes: None,
            speed_bytes: None,
            indeterminate: false,
        },
    );
}
fn ensure_parent(path: &Path) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    Ok(())
}
fn xml(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}
fn edge_path() -> Result<PathBuf, String> {
    let candidates = [
        std::env::var("ProgramFiles(x86)")
            .ok()
            .map(|p| PathBuf::from(p).join("Microsoft/Edge/Application/msedge.exe")),
        std::env::var("ProgramFiles")
            .ok()
            .map(|p| PathBuf::from(p).join("Microsoft/Edge/Application/msedge.exe")),
    ];
    candidates
        .into_iter()
        .flatten()
        .find(|p| p.is_file())
        .ok_or_else(|| "Chromium renderer unavailable: Microsoft Edge was not found.".into())
}
fn file_url(path: &Path) -> String {
    format!("file:///{}", path.to_string_lossy().replace('\\', "/"))
}
fn edge_run(args: &[OsString]) -> Result<(), String> {
    let edge = edge_path()?;
    let mut command = Command::new(edge);
    command.args(args).stdin(Stdio::null());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x08000000);
    }
    let output = command
        .output()
        .map_err(|e| format!("Unable to start Chromium renderer: {e}"))?;
    if !output.status.success() {
        return Err(format!(
            "Chromium rendering failed: {}",
            String::from_utf8_lossy(&output.stderr)
                .lines()
                .rev()
                .take(4)
                .collect::<Vec<_>>()
                .join(" ")
        ));
    }
    Ok(())
}
fn wait_for_output(path: &Path) -> bool {
    for _ in 0..40 {
        if path.is_file() && std::fs::metadata(path).is_ok_and(|m| m.len() > 0) {
            return true;
        }
        std::thread::sleep(std::time::Duration::from_millis(250));
    }
    false
}
fn temp_dir(app: &AppHandle, req: &JobRequest) -> Result<PathBuf, String> {
    let dir = app
        .path()
        .app_cache_dir()
        .map_err(|e| e.to_string())?
        .join("creator-jobs")
        .join(req.job_id.replace(|c: char| !c.is_ascii_alphanumeric(), ""));
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    Ok(dir)
}

fn html_source(req: &JobRequest, temp: &Path) -> Result<String, String> {
    let value = req
        .inputs
        .first()
        .ok_or("No HTML file or URL was provided")?;
    if value.starts_with("https://") || value.starts_with("http://") {
        return Ok(value.clone());
    }
    let path = Path::new(value);
    if !path.is_file() {
        return Err(format!("HTML file is missing: {value}"));
    }
    let mut content =
        std::fs::read_to_string(path).map_err(|e| format!("Unable to read HTML: {e}"))?;
    let size = opt(req, "paper", "A4");
    let orientation = opt(req, "orientation", "portrait");
    let margin = opt(req, "margin", "12mm");
    let style = format!(
        "<style>@page{{size:{size} {orientation};margin:{margin}}}html{{-webkit-print-color-adjust:exact;print-color-adjust:exact}}</style>"
    );
    content = if content.contains("</head>") {
        content.replace("</head>", &format!("{style}</head>"))
    } else {
        format!("{style}{content}")
    };
    let staged = temp.join("render.html");
    std::fs::write(&staged, content).map_err(|e| e.to_string())?;
    Ok(file_url(&staged))
}
fn render_html_pdf(app: &AppHandle, req: &JobRequest, output: &Path) -> Result<String, String> {
    let temp = temp_dir(app, req)?;
    let source = html_source(req, &temp)?;
    ensure_parent(output)?;
    let profile = temp.join("edge-profile");
    let mut args = vec![
        OsString::from("--headless=new"),
        OsString::from("--disable-gpu"),
        OsString::from("--run-all-compositor-stages-before-draw"),
        OsString::from("--virtual-time-budget=4000"),
        OsString::from(format!("--user-data-dir={}", profile.display())),
        OsString::from(format!("--print-to-pdf={}", output.display())),
    ];
    if !req
        .options
        .get("headerFooter")
        .and_then(Value::as_bool)
        .unwrap_or(false)
    {
        args.push(OsString::from("--no-pdf-header-footer"));
    }
    args.push(OsString::from(source));
    edge_run(&args)?;
    if !wait_for_output(output) {
        return Err("Chromium did not create the PDF output.".into());
    }
    Ok("Rendered HTML with the local Chromium engine".into())
}
fn render_html_png(app: &AppHandle, req: &JobRequest, output: &Path) -> Result<String, String> {
    let temp = temp_dir(app, req)?;
    let source = html_source(req, &temp)?;
    ensure_parent(output)?;
    let wants_jpeg = output
        .extension()
        .and_then(|v| v.to_str())
        .is_some_and(|v| v.eq_ignore_ascii_case("jpg") || v.eq_ignore_ascii_case("jpeg"));
    let capture = if wants_jpeg {
        temp.join("html-capture.png")
    } else {
        output.to_path_buf()
    };
    let profile = temp.join("edge-profile-image");
    let args = vec![
        OsString::from("--headless=new"),
        OsString::from("--disable-gpu"),
        OsString::from("--hide-scrollbars"),
        OsString::from("--run-all-compositor-stages-before-draw"),
        OsString::from("--virtual-time-budget=4000"),
        OsString::from(format!("--user-data-dir={}", profile.display())),
        OsString::from(format!("--screenshot={}", capture.display())),
        OsString::from(format!(
            "--window-size={}",
            opt(req, "viewport", "1920,1080")
        )),
        OsString::from(source),
    ];
    edge_run(&args)?;
    if !wait_for_output(&capture) {
        return Err("Chromium did not create the image output.".into());
    }
    if wants_jpeg {
        image::open(&capture)
            .map_err(|e| format!("Unable to open rendered image: {e}"))?
            .to_rgb8()
            .save_with_format(output, image::ImageFormat::Jpeg)
            .map_err(|e| format!("Unable to save JPEG output: {e}"))?;
    }
    Ok(format!(
        "Rendered HTML to {} with the local Chromium engine",
        if wants_jpeg { "JPEG" } else { "PNG" }
    ))
}

fn render_pdf_pages(
    app: &AppHandle,
    req: &JobRequest,
    temp: &Path,
) -> Result<(Vec<PathBuf>, Vec<String>), String> {
    let dll = resolve_pdfium(app, Some(req), "")?;
    let input = Path::new(req.inputs.first().ok_or("No PDF selected")?);
    with_pdfium(&dll, |pdfium| {
        let document = pdfium
            .load_pdf_from_file(input, None)
            .map_err(|e| format!("Unable to open PDF: {e}"))?;
        let count = document.pages().len() as usize;
        let mut images = Vec::new();
        let mut texts = Vec::new();
        for (index, page) in document.pages().iter().enumerate() {
            let rendered = page
                .render_with_config(
                    &PdfRenderConfig::new()
                        .set_target_width(1920)
                        .set_maximum_height(2400),
                )
                .map_err(|e| e.to_string())?
                .as_image()
                .map_err(|e| e.to_string())?;
            let path = temp.join(format!("page-{:04}.png", index + 1));
            rendered.save(&path).map_err(|e| e.to_string())?;
            images.push(path);
            texts.push(page.text().map(|v| v.all()).unwrap_or_default());
        }
        if count == 0 {
            return Err("PDF has no pages".into());
        }
        Ok((images, texts))
    })
}

struct Slide {
    image: Option<PathBuf>,
    text: String,
}
fn add_zip_file(zip: &mut ZipWriter<std::fs::File>, name: &str, data: &[u8]) -> Result<(), String> {
    zip.start_file(
        name,
        SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated),
    )
    .map_err(|e| e.to_string())?;
    zip.write_all(data).map_err(|e| e.to_string())
}
fn write_pptx(output: &Path, slides: &[Slide]) -> Result<(), String> {
    ensure_parent(output)?;
    let file = std::fs::File::create(output).map_err(|e| e.to_string())?;
    let mut z = ZipWriter::new(file);
    let mut overrides = String::new();
    for i in 1..=slides.len() {
        overrides.push_str(&format!("<Override PartName=\"/ppt/slides/slide{i}.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.presentationml.slide+xml\"/>"));
    }
    add_zip_file(&mut z,"[Content_Types].xml",format!(r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Default Extension="xml" ContentType="application/xml"/><Default Extension="png" ContentType="image/png"/><Override PartName="/ppt/presentation.xml" ContentType="application/vnd.openxmlformats-officedocument.presentationml.presentation.main+xml"/><Override PartName="/ppt/slideMasters/slideMaster1.xml" ContentType="application/vnd.openxmlformats-officedocument.presentationml.slideMaster+xml"/><Override PartName="/ppt/slideLayouts/slideLayout1.xml" ContentType="application/vnd.openxmlformats-officedocument.presentationml.slideLayout+xml"/><Override PartName="/ppt/theme/theme1.xml" ContentType="application/vnd.openxmlformats-officedocument.theme+xml"/>{overrides}</Types>"#).as_bytes())?;
    add_zip_file(&mut z,"_rels/.rels",br#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="ppt/presentation.xml"/></Relationships>"#)?;
    let mut ids = String::new();
    let mut rels = String::new();
    for i in 1..=slides.len() {
        ids.push_str(&format!(
            "<p:sldId id=\"{}\" r:id=\"rId{}\"/>",
            255 + i,
            i + 1
        ));
        rels.push_str(&format!("<Relationship Id=\"rId{}\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/slide\" Target=\"slides/slide{}.xml\"/>",i+1,i));
    }
    add_zip_file(&mut z,"ppt/presentation.xml",format!(r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><p:presentation xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships" xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main"><p:sldMasterIdLst><p:sldMasterId id="2147483648" r:id="rId1"/></p:sldMasterIdLst><p:sldIdLst>{ids}</p:sldIdLst><p:sldSz cx="12192000" cy="6858000" type="screen16x9"/><p:notesSz cx="6858000" cy="9144000"/></p:presentation>"#).as_bytes())?;
    add_zip_file(&mut z,"ppt/_rels/presentation.xml.rels",format!(r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/slideMaster" Target="slideMasters/slideMaster1.xml"/>{rels}</Relationships>"#).as_bytes())?;
    add_zip_file(&mut z,"ppt/slideMasters/slideMaster1.xml",br#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><p:sldMaster xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships" xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main"><p:cSld><p:spTree><p:nvGrpSpPr><p:cNvPr id="1" name=""/><p:cNvGrpSpPr/><p:nvPr/></p:nvGrpSpPr><p:grpSpPr/></p:spTree></p:cSld><p:sldLayoutIdLst><p:sldLayoutId id="1" r:id="rId1"/></p:sldLayoutIdLst><p:txStyles><p:titleStyle/><p:bodyStyle/><p:otherStyle/></p:txStyles></p:sldMaster>"#)?;
    add_zip_file(&mut z,"ppt/slideMasters/_rels/slideMaster1.xml.rels",br#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/slideLayout" Target="../slideLayouts/slideLayout1.xml"/><Relationship Id="rId2" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/theme" Target="../theme/theme1.xml"/></Relationships>"#)?;
    add_zip_file(&mut z,"ppt/slideLayouts/slideLayout1.xml",br#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><p:sldLayout xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships" xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" type="blank"><p:cSld name="Blank"><p:spTree><p:nvGrpSpPr><p:cNvPr id="1" name=""/><p:cNvGrpSpPr/><p:nvPr/></p:nvGrpSpPr><p:grpSpPr/></p:spTree></p:cSld></p:sldLayout>"#)?;
    add_zip_file(&mut z,"ppt/slideLayouts/_rels/slideLayout1.xml.rels",br#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/slideMaster" Target="../slideMasters/slideMaster1.xml"/></Relationships>"#)?;
    add_zip_file(&mut z,"ppt/theme/theme1.xml",br#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><a:theme xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" name="Pixel Media"><a:themeElements><a:clrScheme name="Pixel"><a:dk1><a:srgbClr val="111827"/></a:dk1><a:lt1><a:srgbClr val="FFFFFF"/></a:lt1><a:dk2><a:srgbClr val="1F2937"/></a:dk2><a:lt2><a:srgbClr val="F3F4F6"/></a:lt2><a:accent1><a:srgbClr val="10B981"/></a:accent1><a:accent2><a:srgbClr val="3B82F6"/></a:accent2><a:accent3><a:srgbClr val="F59E0B"/></a:accent3><a:accent4><a:srgbClr val="EF4444"/></a:accent4><a:accent5><a:srgbClr val="8B5CF6"/></a:accent5><a:accent6><a:srgbClr val="EC4899"/></a:accent6><a:hlink><a:srgbClr val="2563EB"/></a:hlink><a:folHlink><a:srgbClr val="7C3AED"/></a:folHlink></a:clrScheme><a:fontScheme name="System"><a:majorFont><a:latin typeface="Segoe UI"/><a:ea typeface="Microsoft JhengHei"/><a:cs typeface="Arial"/></a:majorFont><a:minorFont><a:latin typeface="Segoe UI"/><a:ea typeface="Microsoft JhengHei"/><a:cs typeface="Arial"/></a:minorFont></a:fontScheme><a:fmtScheme name="Pixel"><a:fillStyleLst/><a:lnStyleLst/><a:effectStyleLst/><a:bgFillStyleLst/></a:fmtScheme></a:themeElements></a:theme>"#)?;
    for (i, slide) in slides.iter().enumerate() {
        let n = i + 1;
        let mut shapes = String::new();
        let mut srels = String::from(
            "<Relationship Id=\"rId1\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/slideLayout\" Target=\"../slideLayouts/slideLayout1.xml\"/>",
        );
        if let Some(image) = &slide.image {
            let bytes = std::fs::read(image).map_err(|e| e.to_string())?;
            add_zip_file(&mut z, &format!("ppt/media/image{n}.png"), &bytes)?;
            srels.push_str(&format!("<Relationship Id=\"rId2\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/image\" Target=\"../media/image{n}.png\"/>"));
            shapes.push_str("<p:pic><p:nvPicPr><p:cNvPr id=\"2\" name=\"Page image\"/><p:cNvPicPr/><p:nvPr/></p:nvPicPr><p:blipFill><a:blip r:embed=\"rId2\"/><a:stretch><a:fillRect/></a:stretch></p:blipFill><p:spPr><a:xfrm><a:off x=\"0\" y=\"0\"/><a:ext cx=\"12192000\" cy=\"6858000\"/></a:xfrm><a:prstGeom prst=\"rect\"><a:avLst/></a:prstGeom></p:spPr></p:pic>");
        }
        if !slide.text.trim().is_empty() {
            shapes.push_str(&format!("<p:sp><p:nvSpPr><p:cNvPr id=\"3\" name=\"Editable text\"/><p:cNvSpPr txBox=\"1\"/><p:nvPr/></p:nvSpPr><p:spPr><a:xfrm><a:off x=\"457200\" y=\"457200\"/><a:ext cx=\"11277600\" cy=\"5943600\"/></a:xfrm><a:solidFill><a:srgbClr val=\"FFFFFF\"><a:alpha val=\"94000\"/></a:srgbClr></a:solidFill><a:prstGeom prst=\"rect\"><a:avLst/></a:prstGeom></p:spPr><p:txBody><a:bodyPr wrap=\"square\"/><a:lstStyle/><a:p><a:r><a:rPr lang=\"en-US\" sz=\"1800\"/><a:t>{}</a:t></a:r><a:endParaRPr lang=\"en-US\"/></a:p></p:txBody></p:sp>",xml(&slide.text)))
        }
        let slide_xml = format!(
            r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><p:sld xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships" xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main"><p:cSld><p:spTree><p:nvGrpSpPr><p:cNvPr id="1" name=""/><p:cNvGrpSpPr/><p:nvPr/></p:nvGrpSpPr><p:grpSpPr/>{shapes}</p:spTree></p:cSld><p:clrMapOvr><a:masterClrMapping/></p:clrMapOvr></p:sld>"#
        );
        add_zip_file(
            &mut z,
            &format!("ppt/slides/slide{n}.xml"),
            slide_xml.as_bytes(),
        )?;
        add_zip_file(&mut z,&format!("ppt/slides/_rels/slide{n}.xml.rels"),format!("<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?><Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\">{srels}</Relationships>").as_bytes())?;
    }
    z.finish().map_err(|e| e.to_string())?;
    Ok(())
}

fn markdown_html(source: &str) -> String {
    let mut out = String::from(
        "<!doctype html><meta charset=\"utf-8\"><style>body{font:16px system-ui;max-width:900px;margin:48px auto;line-height:1.6}h1,h2,h3{margin-top:1.5em}code{background:#eef;padding:.15em .3em}</style>",
    );
    for line in source.lines() {
        let escaped = xml(line);
        if let Some(v) = escaped.strip_prefix("### ") {
            out.push_str(&format!("<h3>{v}</h3>"))
        } else if let Some(v) = escaped.strip_prefix("## ") {
            out.push_str(&format!("<h2>{v}</h2>"))
        } else if let Some(v) = escaped.strip_prefix("# ") {
            out.push_str(&format!("<h1>{v}</h1>"))
        } else if let Some(v) = escaped.strip_prefix("- ") {
            out.push_str(&format!("<li>{v}</li>"))
        } else if !escaped.trim().is_empty() {
            out.push_str(&format!("<p>{escaped}</p>"))
        }
    }
    out
}

fn html_slide_inputs(req: &JobRequest, temp: &Path) -> Result<Vec<(String, String)>, String> {
    let source = req
        .inputs
        .first()
        .ok_or("No HTML file or URL was provided")?;
    if source.starts_with("https://") || source.starts_with("http://") {
        return Ok(vec![(source.clone(), String::new())]);
    }
    let content = std::fs::read_to_string(source)
        .map_err(|e| format!("Unable to read HTML for slides: {e}"))?;
    let document = scraper::Html::parse_document(&content);
    let selector = scraper::Selector::parse("section.slide").map_err(|e| e.to_string())?;
    let sections = document.select(&selector).collect::<Vec<_>>();
    if sections.is_empty() {
        return Ok(vec![(
            source.clone(),
            document.root_element().text().collect::<Vec<_>>().join(" "),
        )]);
    }
    let texts = sections
        .iter()
        .map(|section| section.text().collect::<Vec<_>>().join(" "))
        .collect::<Vec<_>>();
    let mut results = Vec::new();
    for (index, text) in texts.into_iter().enumerate() {
        let script = format!(
            r#"<script>addEventListener('DOMContentLoaded',()=>{{document.querySelectorAll('section.slide').forEach((node,i)=>{{node.style.display=i==={index}?'block':'none';}});}});</script>"#
        );
        let staged_content = if content.contains("</head>") {
            content.replace("</head>", &format!("{script}</head>"))
        } else {
            format!("{script}{content}")
        };
        let staged = temp.join(format!("html-slide-source-{}.html", index + 1));
        std::fs::write(&staged, staged_content).map_err(|e| e.to_string())?;
        results.push((staged.to_string_lossy().into_owned(), text));
    }
    Ok(results)
}

fn tesseract_path(app: &AppHandle) -> Result<PathBuf, String> {
    let p = app
        .path()
        .resource_dir()
        .map_err(|e| e.to_string())?
        .join("tools/ocr/tesseract.exe");
    if p.is_file() {
        Ok(p)
    } else {
        Err("Local OCR engine is missing from the application resources.".into())
    }
}
fn run_tesseract(
    app: &AppHandle,
    input: &Path,
    output_base: &Path,
    language: &str,
    format: &str,
) -> Result<PathBuf, String> {
    let exe = tesseract_path(app)?;
    let data = exe.parent().unwrap().join("tessdata");
    let mut command = Command::new(exe);
    command
        .arg(input)
        .arg(output_base)
        .args(["-l", language, "--tessdata-dir"])
        .arg(data)
        .args(["--psm", "1"]);
    if format == "pdf" {
        command.arg("pdf");
    }
    let output = command
        .output()
        .map_err(|e| format!("Unable to start local OCR: {e}"))?;
    if !output.status.success() {
        return Err(format!(
            "Local OCR failed: {}",
            String::from_utf8_lossy(&output.stderr)
                .lines()
                .rev()
                .take(5)
                .collect::<Vec<_>>()
                .join(" ")
        ));
    }
    Ok(output_base.with_extension(format))
}
fn ocr_job(
    app: &AppHandle,
    req: &JobRequest,
    output: &Path,
    token: Arc<AtomicBool>,
) -> Result<String, String> {
    let temp = temp_dir(app, req)?;
    let language = match opt(req, "language", "chi_tra+eng+jpn") {
        "zh" => "chi_tra+eng",
        "en" => "eng",
        "ja" => "jpn+eng",
        v => v,
    };
    let searchable = opt(req, "ocrOutput", "txt") == "searchable-pdf";
    let mut pages = Vec::new();
    let input = Path::new(req.inputs.first().ok_or("No document selected")?);
    if input
        .extension()
        .and_then(|v| v.to_str())
        .is_some_and(|v| v.eq_ignore_ascii_case("pdf"))
    {
        pages = render_pdf_pages(app, req, &temp)?.0
    } else {
        pages.push(input.to_path_buf())
    }
    let mut texts = String::new();
    let mut pdfs = Vec::new();
    for (index, page) in pages.iter().enumerate() {
        if token.load(Ordering::SeqCst) {
            return Err("Job cancelled".into());
        }
        let base = temp.join(format!("ocr-{:04}", index + 1));
        let result = run_tesseract(
            app,
            page,
            &base,
            language,
            if searchable { "pdf" } else { "txt" },
        )?;
        if searchable {
            pdfs.push(result)
        } else {
            texts.push_str(&std::fs::read_to_string(result).map_err(|e| e.to_string())?);
            texts.push_str("\n\n")
        }
        emit(
            app,
            req,
            (index + 1) as f64 / pages.len() as f64 * 95.0,
            "local OCR",
        );
    }
    ensure_parent(output)?;
    if searchable {
        let qpdf = resolve_qpdf(app, Some(req), "")?;
        let mut args = vec![OsString::from("--empty"), OsString::from("--pages")];
        args.extend(pdfs.iter().map(|p| p.as_os_str().to_os_string()));
        args.push(OsString::from("--"));
        args.push(output.as_os_str().to_os_string());
        let result = Command::new(qpdf)
            .args(args)
            .output()
            .map_err(|e| e.to_string())?;
        if !result.status.success() {
            return Err(format!(
                "Unable to assemble searchable PDF: {}",
                String::from_utf8_lossy(&result.stderr)
            ));
        }
    } else {
        std::fs::write(output, texts).map_err(|e| e.to_string())?;
    }
    Ok(format!(
        "Local OCR completed for {} page(s) using {language}",
        pages.len()
    ))
}

pub async fn process(
    app: &AppHandle,
    req: &JobRequest,
    token: Arc<AtomicBool>,
) -> Result<JobResult, String> {
    let started = Instant::now();
    let output = PathBuf::from(req.output.as_ref().ok_or("No output path was provided")?);
    let original = req
        .inputs
        .iter()
        .filter_map(|p| std::fs::metadata(p).ok().map(|m| m.len()))
        .sum();
    let app2 = app.clone();
    let req2 = req.clone();
    let token2 = token.clone();
    let output2 = output.clone();
    let details = tauri::async_runtime::spawn_blocking(move || -> Result<String, String> {
        match req2.action.as_str() {
            "document.html_to_pdf" => render_html_pdf(&app2, &req2, &output2),
            "document.html_to_image" => render_html_png(&app2, &req2, &output2),
            "document.markdown" => {
                let source =
                    std::fs::read_to_string(req2.inputs.first().ok_or("No Markdown selected")?)
                        .map_err(|e| e.to_string())?;
                let html = markdown_html(&source);
                if output2
                    .extension()
                    .and_then(|v| v.to_str())
                    .is_some_and(|v| v.eq_ignore_ascii_case("html"))
                {
                    ensure_parent(&output2)?;
                    std::fs::write(&output2, html).map_err(|e| e.to_string())?;
                    Ok("Converted Markdown to semantic HTML".into())
                } else {
                    let temp = temp_dir(&app2, &req2)?;
                    let staged = temp.join("markdown.html");
                    std::fs::write(&staged, html).map_err(|e| e.to_string())?;
                    let mut updated = req2.clone();
                    updated.inputs = vec![staged.to_string_lossy().into_owned()];
                    render_html_pdf(&app2, &updated, &output2)
                }
            }
            "document.pdf_to_pptx" => {
                let temp = temp_dir(&app2, &req2)?;
                let (images, texts) = render_pdf_pages(&app2, &req2, &temp)?;
                let editable = opt(&req2, "mode", "visual") == "editable";
                let slides = images
                    .into_iter()
                    .zip(texts)
                    .map(|(image, text)| Slide {
                        image: Some(image),
                        text: if editable { text } else { String::new() },
                    })
                    .collect::<Vec<_>>();
                write_pptx(&output2, &slides)?;
                Ok(format!(
                    "Created {} PowerPoint slide(s) in {} mode",
                    slides.len(),
                    if editable {
                        "editable best-effort"
                    } else {
                        "visual fidelity"
                    }
                ))
            }
            "document.html_to_pptx" => {
                let temp = temp_dir(&app2, &req2)?;
                let editable = opt(&req2, "mode", "visual") == "editable";
                let sources = html_slide_inputs(&req2, &temp)?;
                let mut slides = Vec::new();
                for (index, (source, text)) in sources.into_iter().enumerate() {
                    let shot = temp.join(format!("html-slide-{}.png", index + 1));
                    let mut updated = req2.clone();
                    updated.inputs = vec![source];
                    updated.output = Some(shot.to_string_lossy().into_owned());
                    render_html_png(&app2, &updated, &shot)?;
                    slides.push(Slide {
                        image: Some(shot),
                        text: if editable { text } else { String::new() },
                    });
                }
                write_pptx(&output2, &slides)?;
                Ok(format!(
                    "Created {} HTML PowerPoint slide(s) in {} mode",
                    slides.len(),
                    if editable {
                        "editable best-effort"
                    } else {
                        "visual fidelity"
                    }
                ))
            }
            "document.ocr" => ocr_job(&app2, &req2, &output2, token2),
            _ => Err(format!("Unknown document operation: {}", req2.action)),
        }
    })
    .await
    .map_err(|e| e.to_string())??;
    emit(app, req, 100.0, "done");
    let result_bytes = std::fs::metadata(&output).map(|m| m.len()).unwrap_or(0);
    Ok(JobResult {
        job_id: req.job_id.clone(),
        output: output.to_string_lossy().into_owned(),
        original_bytes: original,
        result_bytes,
        duration_ms: started.elapsed().as_millis(),
        details,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Read;
    #[test]
    fn markdown_has_headings() {
        assert!(markdown_html("# Hello\nText").contains("<h1>Hello</h1>"));
    }
    #[test]
    fn xml_escapes() {
        assert_eq!(xml("a&b"), "a&amp;b");
    }
    #[test]
    fn pptx_contains_openxml_slide_and_media() {
        let dir = tempfile::tempdir().unwrap();
        let image = dir.path().join("page.png");
        image::RgbImage::from_pixel(16, 9, image::Rgb([16, 185, 129]))
            .save(&image)
            .unwrap();
        let output = dir.path().join("deck.pptx");
        write_pptx(
            &output,
            &[Slide {
                image: Some(image),
                text: "Editable text".into(),
            }],
        )
        .unwrap();
        let mut archive = zip::ZipArchive::new(std::fs::File::open(output).unwrap()).unwrap();
        assert!(archive.by_name("[Content_Types].xml").is_ok());
        assert!(archive.by_name("ppt/media/image1.png").is_ok());
        let mut slide = String::new();
        archive
            .by_name("ppt/slides/slide1.xml")
            .unwrap()
            .read_to_string(&mut slide)
            .unwrap();
        assert!(slide.contains("Editable text"));
    }
    #[test]
    fn html_slide_sections_become_individual_inputs() {
        let dir = tempfile::tempdir().unwrap();
        let source = dir.path().join("slides.html");
        std::fs::write(
            &source,
            "<section class=\"slide\"><h1>One</h1></section><section class=\"slide\"><h1>Two</h1></section>",
        )
        .unwrap();
        let req = JobRequest {
            job_id: "html-slides".into(),
            action: "document.html_to_pptx".into(),
            inputs: vec![source.to_string_lossy().into_owned()],
            output: Some(dir.path().join("deck.pptx").to_string_lossy().into_owned()),
            options: serde_json::json!({}),
        };
        let slides = html_slide_inputs(&req, dir.path()).unwrap();
        assert_eq!(slides.len(), 2);
        assert!(slides[0].1.contains("One"));
        assert!(slides[1].1.contains("Two"));
    }
}
