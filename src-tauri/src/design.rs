use image::{DynamicImage, ImageBuffer, Rgba};
use regex::Regex;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::Path;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PaletteColor {
    pub hex: String,
    pub rgb: [u8; 3],
    pub population: u64,
}

#[derive(Debug, Deserialize)]
struct SafePreset {
    id: String,
    width: u32,
    height: u32,
    left: u32,
    top: u32,
    right: u32,
    bottom: u32,
}

#[tauri::command]
pub async fn extract_palette(path: String, count: usize) -> Result<Vec<PaletteColor>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        extract_palette_sync(Path::new(&path), count.clamp(5, 8))
    })
    .await
    .map_err(|e| e.to_string())?
}

pub fn extract_palette_sync(path: &Path, count: usize) -> Result<Vec<PaletteColor>, String> {
    let image = image::open(path).map_err(|e| format!("Unable to decode image: {e}"))?;
    let sample = image.thumbnail(256, 256).to_rgb8();
    let mut buckets: HashMap<u16, (u64, u64, u64, u64)> = HashMap::new();
    for pixel in sample.pixels() {
        let [r, g, b] = pixel.0;
        let key = ((r as u16 >> 3) << 10) | ((g as u16 >> 3) << 5) | (b as u16 >> 3);
        let entry = buckets.entry(key).or_insert((0, 0, 0, 0));
        entry.0 += r as u64;
        entry.1 += g as u64;
        entry.2 += b as u64;
        entry.3 += 1;
    }
    let mut values: Vec<_> = buckets.into_values().collect();
    values.sort_by_key(|v| std::cmp::Reverse(v.3));
    let mut colors: Vec<PaletteColor> = Vec::new();
    for (rs, gs, bs, population) in values {
        let rgb = [
            (rs / population) as u8,
            (gs / population) as u8,
            (bs / population) as u8,
        ];
        if colors
            .iter()
            .any(|existing| color_distance(existing.rgb, rgb) < 28.0)
        {
            continue;
        }
        colors.push(PaletteColor {
            hex: format!("#{:02X}{:02X}{:02X}", rgb[0], rgb[1], rgb[2]),
            rgb,
            population,
        });
        if colors.len() >= count {
            break;
        }
    }
    Ok(colors)
}

fn color_distance(a: [u8; 3], b: [u8; 3]) -> f64 {
    let dr = a[0] as f64 - b[0] as f64;
    let dg = a[1] as f64 - b[1] as f64;
    let db = a[2] as f64 - b[2] as f64;
    (dr * dr + dg * dg + db * db).sqrt()
}

#[tauri::command]
pub fn export_palette(colors: Vec<PaletteColor>, output: String) -> Result<String, String> {
    let path = crate::paths::ensure_output(Path::new(&output))?;
    match path
        .extension()
        .and_then(|s| s.to_str())
        .unwrap_or("")
        .to_ascii_lowercase()
        .as_str()
    {
        "json" => std::fs::write(
            &path,
            serde_json::to_vec_pretty(&colors).map_err(|e| e.to_string())?,
        )
        .map_err(|e| e.to_string())?,
        "png" => {
            let width = 180u32.saturating_mul(colors.len() as u32).max(180);
            let mut image = ImageBuffer::<Rgba<u8>, Vec<u8>>::new(width, 220);
            for (index, color) in colors.iter().enumerate() {
                for x in (index as u32 * 180)..((index as u32 + 1) * 180).min(width) {
                    for y in 0..220 {
                        image.put_pixel(
                            x,
                            y,
                            Rgba([color.rgb[0], color.rgb[1], color.rgb[2], 255]),
                        );
                    }
                }
            }
            DynamicImage::ImageRgba8(image)
                .save(&path)
                .map_err(|e| e.to_string())?;
        }
        _ => return Err("Palette export must be PNG or JSON".into()),
    }
    Ok(path.to_string_lossy().into_owned())
}

pub fn optimize_svg(input: &Path, output: &Path) -> Result<(), String> {
    let source = std::fs::read_to_string(input).map_err(|e| format!("Unable to read SVG: {e}"))?;
    if !source.to_ascii_lowercase().contains("<svg") {
        return Err("The selected file is not a valid SVG document".into());
    }
    let comments = Regex::new(r"(?s)<!--.*?-->").unwrap();
    let between = Regex::new(r">\s+<").unwrap();
    let spaces = Regex::new(r"[ \t]{2,}").unwrap();
    let mut result = comments.replace_all(&source, "").into_owned();
    result = between.replace_all(&result, "><").into_owned();
    result = spaces.replace_all(&result, " ").into_owned();
    result = result.replace("<?xml version=\"1.0\" encoding=\"UTF-8\"?>", "");
    std::fs::write(output, result.trim()).map_err(|e| format!("Unable to save SVG: {e}"))
}

pub fn safe_area_guide(preset: &str, output: &Path) -> Result<(), String> {
    let presets: Vec<SafePreset> =
        serde_json::from_str(include_str!("../resources/config/safe-areas.json"))
            .map_err(|e| format!("Invalid safe-area config: {e}"))?;
    let selected = presets
        .into_iter()
        .find(|p| p.id == preset)
        .ok_or("Unknown safe-area preset")?;
    let (width, height, left, top, right, bottom) = (
        selected.width,
        selected.height,
        selected.left,
        selected.top,
        selected.right,
        selected.bottom,
    );
    let mut image =
        ImageBuffer::<Rgba<u8>, Vec<u8>>::from_pixel(width, height, Rgba([18, 20, 28, 70]));
    let x2 = width - right;
    let y2 = height - bottom;
    for x in left..=x2 {
        for y in [top, top + 1, y2.saturating_sub(1), y2] {
            image.put_pixel(x, y, Rgba([120, 255, 187, 230]));
        }
    }
    for y in top..=y2 {
        for x in [left, left + 1, x2.saturating_sub(1), x2] {
            image.put_pixel(x, y, Rgba([120, 255, 187, 230]));
        }
    }
    for x in 0..width {
        for y in 0..top {
            image.put_pixel(x, y, Rgba([255, 91, 109, 95]));
        }
    }
    for x in 0..width {
        for y in y2..height {
            image.put_pixel(x, y, Rgba([255, 91, 109, 95]));
        }
    }
    for x in 0..left {
        for y in top..y2 {
            image.put_pixel(x, y, Rgba([255, 91, 109, 70]));
        }
    }
    for x in x2..width {
        for y in top..y2 {
            image.put_pixel(x, y, Rgba([255, 91, 109, 70]));
        }
    }
    DynamicImage::ImageRgba8(image)
        .save(output)
        .map_err(|e| format!("Unable to export guide PNG: {e}"))
}

#[tauri::command]
pub async fn export_safe_area(preset: String, output: String) -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let path = crate::paths::ensure_output(Path::new(&output))?;
        safe_area_guide(&preset, &path)?;
        Ok(path.to_string_lossy().into_owned())
    })
    .await
    .map_err(|e| e.to_string())?
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn svg_optimizer_removes_comments_without_removing_svg() {
        let dir = tempdir().unwrap();
        let input = dir.path().join("a.svg");
        let output = dir.path().join("b.svg");
        std::fs::write(&input, "<!-- comment --><svg>  <path d=\"M0 0\"/> </svg>").unwrap();
        optimize_svg(&input, &output).unwrap();
        let result = std::fs::read_to_string(output).unwrap();
        assert!(!result.contains("comment"));
        assert!(result.contains("<svg>"));
    }
}
