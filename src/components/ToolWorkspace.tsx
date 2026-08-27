import { useEffect, useMemo, useState, type ReactNode } from "react";
import { convertFileSrc } from "@tauri-apps/api/core";
import { revealItemInDir } from "@tauri-apps/plugin-opener";
import safeAreas from "../data/safe-areas.json";
import socialPresets from "../data/social-presets.json";
import {
  chooseSave,
  exportPalette,
  exportSafeArea,
  extractPalette,
  inspectMedia,
  readMetadata,
  scanWebsite,
} from "../services/bridge";
import type {
  AppSettings,
  MediaInfo,
  PaletteColor,
  ToolDefinition,
  WebScanResult,
} from "../types";
import type { EnqueueSpec } from "../hooks/useQueue";
import { DropZone } from "./DropZone";
import {
  extensionOf,
  fileName,
  formatBytes,
  formatTime,
} from "../utils/format";
import { localized, t, toolDescription, toolTitle } from "../i18n";
import { PixieHelpButton } from "./PixieHelpButton";

type Options = Record<string, string | number | boolean>;
const formatOptions: Record<string, string[]> = {
  "video.convert": ["mp4", "mov", "mkv", "webm", "m4v"],
  "video.extract_audio": ["mp3", "wav", "aac", "m4a", "flac", "ogg", "opus"],
  "image.convert": ["jpg", "png", "webp", "avif", "tiff", "bmp", "gif"],
  "image.webp_avif": ["webp", "avif"],
  "audio.convert": ["mp3", "wav", "aac", "m4a", "flac", "ogg", "opus"],
  "audio.extract": ["mp3", "wav", "aac", "m4a", "flac", "ogg", "opus"],
  "subtitle.convert": ["srt", "vtt", "ass"],
  "web.image_optimizer": ["webp"],
};

function defaults(id: string): Options {
  const value: Options = {
    quality: "balanced",
    format: formatOptions[id]?.[0] || "",
    mode: "fit",
    smartCopy: true,
    hdrMode: "preserve",
  };
  if (id === "video.resize")
    Object.assign(value, { resolution: "1080p", ratio: "16:9" });
  if (id === "video.extract_frames")
    Object.assign(value, {
      frameMode: "one",
      frameFormat: "jpg",
      timestamp: "0",
      interval: 5,
      fpsSampling: 1,
    });
  if (id === "image.resize")
    Object.assign(value, {
      width: 1920,
      height: 1080,
      resizeMode: "long-edge",
    });
  if (id === "image.crop")
    Object.assign(value, {
      cropX: 0,
      cropY: 0,
      cropWidth: 800,
      cropHeight: 800,
      ratio: "1:1",
    });
  if (id === "image.metadata") value.metadataAction = "removeGps";
  if (id === "audio.normalize") value.lufs = -16;
  if (id === "audio.trim") Object.assign(value, { start: 0, end: 30 });
  if (id === "subtitle.shift") value.shiftMs = 2500;
  if (id === "subtitle.split")
    Object.assign(value, {
      splitMode: "index",
      splitIndex: 50,
      splitMs: 60000,
    });
  if (id === "subtitle.opencc") value.profile = "s2t";
  if (id === "design.social_resize")
    Object.assign(value, { preset: "instagram-square", size: "1080x1080" });
  if (id === "web.image_optimizer") value.maxWidth = 1920;
  return value;
}

function outputSpec(tool: ToolDefinition, files: string[], options: Options) {
  const source = extensionOf(files[0] || "") || "bin";
  switch (tool.id) {
    case "video.convert":
      return {
        suffix: String(options.format),
        extension: String(options.format),
      };
    case "video.compress":
      return {
        suffix: "compressed",
        extension: source === "webm" ? "webm" : "mp4",
      };
    case "video.resize":
      return {
        suffix: `${options.resolution}_${String(options.ratio).replace(":", "x")}`,
        extension: "mp4",
      };
    case "video.extract_audio":
      return { suffix: "audio", extension: String(options.format) };
    case "video.extract_frames":
      return {
        suffix: options.frameMode === "one" ? "frame" : "frames_%05d",
        extension: String(options.frameFormat),
      };
    case "video.merge":
      return { suffix: "merged", extension: "mp4" };
    case "image.convert":
      return {
        suffix: String(options.format),
        extension: String(options.format),
      };
    case "image.compress":
      return { suffix: "compressed", extension: source };
    case "image.resize":
      return {
        suffix: `${options.width}x${options.height}`,
        extension: source,
      };
    case "image.crop":
      return { suffix: "cropped", extension: source };
    case "image.webp_avif":
      return { suffix: "web", extension: String(options.format) };
    case "image.metadata":
      return { suffix: "clean", extension: source };
    case "audio.convert":
      return {
        suffix: String(options.format),
        extension: String(options.format),
      };
    case "audio.normalize":
      return {
        suffix: "normalized",
        extension: source === "wav" || source === "flac" ? source : "m4a",
      };
    case "audio.trim":
      return {
        suffix: "trimmed",
        extension: source === "wav" || source === "flac" ? source : "m4a",
      };
    case "audio.extract":
      return { suffix: "track", extension: String(options.format) };
    case "subtitle.convert":
      return {
        suffix: String(options.format),
        extension: String(options.format),
      };
    case "subtitle.shift":
      return { suffix: "shifted", extension: source };
    case "subtitle.merge":
      return { suffix: "merged", extension: source };
    case "subtitle.split":
      return { suffix: "part1", extension: source };
    case "subtitle.fix_encoding":
      return { suffix: "utf8", extension: source };
    case "subtitle.opencc":
      return { suffix: String(options.profile), extension: source };
    case "design.social_resize":
      return { suffix: String(options.preset), extension: "png" };
    case "design.svg_optimize":
      return { suffix: "optimized", extension: "svg" };
    case "web.image_optimizer":
      return { suffix: "web", extension: "webp" };
    default:
      return { suffix: "output", extension: source };
  }
}

function Segments({
  value,
  values,
  onChange,
}: {
  value: string;
  values: { id: string; label: string }[];
  onChange: (value: string) => void;
}) {
  return (
    <div className="segments">
      {values.map((item) => (
        <button
          key={item.id}
          className={value === item.id ? "selected" : ""}
          onClick={() => onChange(item.id)}
        >
          {item.label}
        </button>
      ))}
    </div>
  );
}

function SelectField({
  label,
  value,
  values,
  onChange,
}: {
  label: ReactNode;
  value: string;
  values: (string | { id: string; label: string })[];
  onChange: (value: string) => void;
}) {
  return (
    <label className="control">
      <span>{label}</span>
      <select value={value} onChange={(e) => onChange(e.target.value)}>
        {values.map((entry) =>
          typeof entry === "string" ? (
            <option key={entry} value={entry}>
              {entry.toUpperCase()}
            </option>
          ) : (
            <option key={entry.id} value={entry.id}>
              {entry.label}
            </option>
          ),
        )}
      </select>
    </label>
  );
}

function ColorTool() {
  const [hex, setHex] = useState("#78FFBB");
  const rgb = useMemo(() => {
    const v = hex.slice(1);
    return [
      parseInt(v.slice(0, 2), 16),
      parseInt(v.slice(2, 4), 16),
      parseInt(v.slice(4, 6), 16),
    ];
  }, [hex]);
  const hsl = useMemo(() => {
    const [r, g, b] = rgb.map((v) => v / 255);
    const max = Math.max(r, g, b),
      min = Math.min(r, g, b);
    let h = 0;
    const l = (max + min) / 2;
    const d = max - min;
    const s = d === 0 ? 0 : d / (1 - Math.abs(2 * l - 1));
    if (d) {
      if (max === r) h = 60 * (((g - b) / d) % 6);
      else if (max === g) h = 60 * ((b - r) / d + 2);
      else h = 60 * ((r - g) / d + 4);
    }
    return [
      Math.round((h + 360) % 360),
      Math.round(s * 100),
      Math.round(l * 100),
    ];
  }, [rgb]);
  const values = [
    { name: "HEX", value: hex.toUpperCase() },
    { name: "RGB", value: `rgb(${rgb.join(", ")})` },
    { name: "HSL", value: `hsl(${hsl[0]}, ${hsl[1]}%, ${hsl[2]}%)` },
  ];
  return (
    <div className="special-tool color-tool">
      <div className="color-stage" style={{ backgroundColor: hex }}>
        <input
          aria-label="Choose color"
          type="color"
          value={hex}
          onChange={(e) => setHex(e.target.value)}
        />
        <span>CLICK TO PICK</span>
      </div>
      <div className="color-values">
        {values.map((item) => (
          <div key={item.name}>
            <small>{item.name}</small>
            <code>{item.value}</code>
            <button onClick={() => navigator.clipboard.writeText(item.value)}>
              COPY
            </button>
          </div>
        ))}
      </div>
    </div>
  );
}

function SafeAreaTool() {
  const [preset, setPreset] = useState(safeAreas[2]);
  const [message, setMessage] = useState("");
  const exportGuide = async () => {
    const output = await chooseSave(`${preset.id}-safe-area.png`, [
      { name: "PNG Image", extensions: ["png"] },
    ]);
    if (!output) return;
    const path = await exportSafeArea(preset.id, output);
    setMessage(path);
  };
  const s = preset.safe;
  return (
    <div className="special-tool safe-tool">
      <div className="safe-controls">
        <SelectField
          label="PLATFORM PRESET"
          value={preset.id}
          values={safeAreas.map((p) => ({ id: p.id, label: p.label }))}
          onChange={(id) =>
            setPreset(safeAreas.find((p) => p.id === id) || preset)
          }
        />
        <div className="legend">
          <span>
            <i className="safe" /> TEXT SAFE
          </span>
          <span>
            <i className="blocked" /> UI OVERLAY AREA
          </span>
        </div>
        <button className="pixel-button primary" onClick={exportGuide}>
          EXPORT GUIDE IMAGE
        </button>
        {message && (
          <button
            className="output-link"
            onClick={() => revealItemInDir(message)}
          >
            SAVED — OPEN FOLDER
          </button>
        )}
      </div>
      <div
        className="phone-preview"
        style={{ aspectRatio: `${preset.width}/${preset.height}` }}
      >
        <div
          className="blocked top"
          style={{ height: `${(s.top / preset.height) * 100}%` }}
        />
        <div
          className="blocked bottom"
          style={{ height: `${(s.bottom / preset.height) * 100}%` }}
        />
        <div
          className="blocked left"
          style={{
            width: `${(s.left / preset.width) * 100}%`,
            top: `${(s.top / preset.height) * 100}%`,
            bottom: `${(s.bottom / preset.height) * 100}%`,
          }}
        />
        <div
          className="blocked right"
          style={{
            width: `${(s.right / preset.width) * 100}%`,
            top: `${(s.top / preset.height) * 100}%`,
            bottom: `${(s.bottom / preset.height) * 100}%`,
          }}
        />
        <div
          className="safe-frame"
          style={{
            left: `${(s.left / preset.width) * 100}%`,
            right: `${(s.right / preset.width) * 100}%`,
            top: `${(s.top / preset.height) * 100}%`,
            bottom: `${(s.bottom / preset.height) * 100}%`,
          }}
        >
          TEXT SAFE
        </div>
      </div>
    </div>
  );
}

function PaletteTool({
  files,
  onFiles,
}: {
  files: string[];
  onFiles: (files: string[]) => void;
}) {
  const [count, setCount] = useState(6);
  const [colors, setColors] = useState<PaletteColor[]>([]);
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState("");
  const extract = async () => {
    if (!files[0]) return;
    setLoading(true);
    setError("");
    try {
      setColors(await extractPalette(files[0], count));
    } catch (e) {
      setError(String(e));
    } finally {
      setLoading(false);
    }
  };
  const exportFile = async (format: "png" | "json") => {
    const output = await chooseSave(`palette.${format}`, [
      { name: format.toUpperCase(), extensions: [format] },
    ]);
    if (output) await exportPalette(colors, output);
  };
  return (
    <div className="special-tool palette-tool">
      <DropZone files={files} onFiles={onFiles} compact multi={false} />
      <div className="inline-controls">
        <label>
          COLORS{" "}
          <input
            type="range"
            min="5"
            max="8"
            value={count}
            onChange={(e) => setCount(Number(e.target.value))}
          />
          <b>{count}</b>
        </label>
        <button
          className="pixel-button primary"
          disabled={!files.length || loading}
          onClick={extract}
        >
          {loading ? "QUANTIZING..." : "EXTRACT PALETTE"}
        </button>
      </div>
      {error && <div className="notice error">{error}</div>}
      {!!colors.length && (
        <>
          <div className="palette-swatches">
            {colors.map((color) => (
              <button
                key={color.hex}
                style={{ backgroundColor: color.hex }}
                onClick={() => navigator.clipboard.writeText(color.hex)}
              >
                <span>{color.hex}</span>
                <small>COPY</small>
              </button>
            ))}
          </div>
          <div className="export-row">
            <button onClick={() => exportFile("png")}>EXPORT PNG</button>
            <button onClick={() => exportFile("json")}>EXPORT JSON</button>
          </div>
        </>
      )}
    </div>
  );
}

function WebAudit({ kind }: { kind: "alt" | "sitemap" | "broken" }) {
  const [url, setUrl] = useState(
    kind === "sitemap"
      ? "https://example.com/sitemap.xml"
      : "https://example.com",
  );
  const [result, setResult] = useState<WebScanResult>();
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState("");
  const scan = async () => {
    setLoading(true);
    setError("");
    setResult(undefined);
    try {
      setResult(await scanWebsite(kind, url));
    } catch (e) {
      setError(String(e));
    } finally {
      setLoading(false);
    }
  };
  const columns = result?.rows[0]
    ? Object.keys(result.rows[0]).slice(0, 6)
    : [];
  return (
    <div className="special-tool web-audit">
      <div className="url-entry">
        <span>URL</span>
        <input
          value={url}
          onChange={(e) => setUrl(e.target.value)}
          spellCheck={false}
        />
        <button
          className="pixel-button primary"
          onClick={scan}
          disabled={loading}
        >
          {loading ? "SCANNING..." : "CHECK"}
        </button>
      </div>
      <p className="safety-copy">
        HTTP/HTTPS only · public addresses · max 10 pages / 100 links · 12s
        timeout
      </p>
      {error && (
        <div className="notice error">
          <strong>UNABLE TO SCAN</strong>
          {error}
        </div>
      )}
      {result && (
        <>
          <div className="summary-grid">
            {Object.entries(result.summary).map(([key, value]) => (
              <div key={key}>
                <small>{key.replace(/([A-Z])/g, " $1")}</small>
                <strong>{String(value)}</strong>
              </div>
            ))}
          </div>
          <div className="audit-table-wrap">
            <table>
              <thead>
                <tr>
                  {columns.map((column) => (
                    <th key={column}>{column}</th>
                  ))}
                </tr>
              </thead>
              <tbody>
                {result.rows.map((row, index) => (
                  <tr key={index}>
                    {columns.map((column) => (
                      <td key={column} title={String(row[column] ?? "")}>
                        {String(row[column] ?? "")}
                      </td>
                    ))}
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        </>
      )}
    </div>
  );
}

export function ToolWorkspace({
  tool,
  files,
  onFiles,
  settings,
  enqueue,
  onBack,
}: {
  tool: ToolDefinition;
  files: string[];
  onFiles: (paths: string[]) => void;
  settings: AppSettings;
  enqueue: (spec: EnqueueSpec) => Promise<void>;
  onBack: () => void;
}) {
  const [options, setOptions] = useState<Options>(() => defaults(tool.id));
  const [advanced, setAdvanced] = useState(settings.advancedMode);
  const [media, setMedia] = useState<MediaInfo>();
  const [metadata, setMetadata] = useState<Record<string, unknown>>();
  const [error, setError] = useState("");
  const [queued, setQueued] = useState(false);
  const [dragging, setDragging] = useState<number>();
  const set = (key: string, value: string | number | boolean) =>
    setOptions((current) => ({ ...current, [key]: value }));
  useEffect(() => {
    setOptions(defaults(tool.id));
    setMetadata(undefined);
    setMedia(undefined);
    setError("");
  }, [tool.id]);
  useEffect(() => {
    if (!files[0]) return;
    inspectMedia(files[0], settings.ffprobePath)
      .then((info) => {
        setMedia(info);
        if (tool.id === "audio.trim") set("end", Math.max(0.01, info.duration));
        if (tool.id === "image.crop" && info.width && info.height) {
          const width = info.width,
            height = info.height;
          setOptions((o) => ({ ...o, cropWidth: width, cropHeight: height }));
        }
      })
      .catch(() => undefined);
    if (tool.id === "image.metadata")
      readMetadata(files[0], settings.exiftoolPath)
        .then(setMetadata)
        .catch((e) => setError(String(e)));
  }, [files[0], tool.id, settings.ffprobePath, settings.exiftoolPath]);
  if (tool.id === "design.color_picker")
    return (
      <WorkspaceShell tool={tool} onBack={onBack} language={settings.language}>
        <ColorTool />
      </WorkspaceShell>
    );
  if (tool.id === "design.safe_area")
    return (
      <WorkspaceShell tool={tool} onBack={onBack} language={settings.language}>
        <SafeAreaTool />
      </WorkspaceShell>
    );
  if (tool.id === "design.palette")
    return (
      <WorkspaceShell tool={tool} onBack={onBack} language={settings.language}>
        <PaletteTool files={files} onFiles={onFiles} />
      </WorkspaceShell>
    );
  if (["web.alt", "web.sitemap", "web.broken"].includes(tool.id))
    return (
      <WorkspaceShell tool={tool} onBack={onBack} language={settings.language}>
        <WebAudit
          kind={tool.id.split(".")[1] as "alt" | "sitemap" | "broken"}
        />
      </WorkspaceShell>
    );

  const start = async () => {
    setError("");
    setQueued(false);
    if (!files.length) {
      setError("Select at least one supported file.");
      return;
    }
    if (tool.multiRequired && files.length < 2) {
      setError("This operation needs at least two files.");
      return;
    }
    try {
      const output = outputSpec(tool, files, options);
      await enqueue({
        action: tool.id,
        title: tool.title,
        inputs: files,
        options,
        suffix: output.suffix,
        extension: output.extension,
        group: tool.multiRequired,
      });
      setQueued(true);
    } catch (e) {
      setError(String(e));
    }
  };
  const formats = formatOptions[tool.id];
  const isQuality = [
    "video.convert",
    "video.compress",
    "image.convert",
    "image.compress",
    "image.webp_avif",
    "web.image_optimizer",
  ].includes(tool.id);
  const metaValue = (names: string[]) => {
    const entry = Object.entries(metadata || {}).find(([key]) =>
      names.some((name) => key.toLowerCase().endsWith(name.toLowerCase())),
    );
    return entry?.[1];
  };
  return (
    <WorkspaceShell tool={tool} onBack={onBack} language={settings.language}>
      <div className="workbench-grid">
        <div className="workbench-input">
          <div className="step-label">
            <b>1</b>
            <span>{t(settings.language, "common.input")}</span>
          </div>
          <DropZone
            files={files}
            onFiles={onFiles}
            compact
            multi={tool.batch || tool.multiRequired}
            hint={tool.accepts.join(" · ").toUpperCase()}
            language={settings.language}
          />
          {tool.multiRequired && files.length > 0 && (
            <div className="reorder-list">
              {files.map((path, index) => (
                <div
                  key={`${path}-${index}`}
                  draggable
                  onDragStart={() => setDragging(index)}
                  onDragOver={(e) => e.preventDefault()}
                  onDrop={() => {
                    if (dragging == null || dragging === index) return;
                    const next = [...files];
                    const [item] = next.splice(dragging, 1);
                    next.splice(index, 0, item);
                    onFiles(next);
                    setDragging(undefined);
                  }}
                >
                  <span>≡</span>
                  <b>{index + 1}</b>
                  <strong>{fileName(path)}</strong>
                  <button
                    onClick={() => {
                      const next = [...files];
                      const [item] = next.splice(index, 1);
                      next.splice(Math.max(0, index - 1), 0, item);
                      onFiles(next);
                    }}
                  >
                    ↑
                  </button>
                  <button
                    onClick={() => {
                      const next = [...files];
                      const [item] = next.splice(index, 1);
                      next.splice(
                        Math.min(files.length - 1, index + 1),
                        0,
                        item,
                      );
                      onFiles(next);
                    }}
                  >
                    ↓
                  </button>
                </div>
              ))}
            </div>
          )}
          {media && (
            <div className="media-strip">
              <span>
                {media.width && media.height
                  ? `${media.width}×${media.height}`
                  : formatTime(media.duration)}
              </span>
              <span>
                {media.videoCodec || media.audioCodec || media.container}
                {media.profile ? ` · ${media.profile}` : ""}
                {media.bitDepth ? ` · ${media.bitDepth}-BIT` : ""}
                {media.hdrKind ? ` · ${media.hdrKind}` : ""}
              </span>
              <span>{formatBytes(media.size)}</span>
            </div>
          )}
          {tool.id === "audio.trim" && files[0] && (
            <audio
              className="audio-preview"
              controls
              src={convertFileSrc(files[0])}
            />
          )}
          {tool.id === "image.crop" && files[0] && (
            <div className="crop-preview">
              <img src={convertFileSrc(files[0])} alt="Crop preview" />
              <div
                style={{
                  left: `${(Number(options.cropX) / (media?.width || 1)) * 100}%`,
                  top: `${(Number(options.cropY) / (media?.height || 1)) * 100}%`,
                  width: `${(Number(options.cropWidth) / (media?.width || 1)) * 100}%`,
                  height: `${(Number(options.cropHeight) / (media?.height || 1)) * 100}%`,
                }}
              />
            </div>
          )}
        </div>
        <div className="workbench-options">
          <div className="step-label">
            <b>2</b>
            <span>{t(settings.language, "common.options")}</span>
          </div>
          <div className="controls-panel">
            {formats && (
              <SelectField
                label="OUTPUT FORMAT"
                value={String(options.format)}
                values={formats}
                onChange={(value) => set("format", value)}
              />
            )}
            {isQuality && (
              <div className="control">
                <span>QUALITY</span>
                <Segments
                  value={String(options.quality)}
                  onChange={(value) => set("quality", value)}
                  values={[
                    { id: "small", label: "SMALLER" },
                    { id: "balanced", label: "BALANCED" },
                    { id: "high", label: "HIGH QUALITY" },
                  ]}
                />
              </div>
            )}
            {tool.id === "video.resize" && (
              <>
                <SelectField
                  label="RESOLUTION"
                  value={String(options.resolution)}
                  values={["4k", "1440p", "1080p", "720p"]}
                  onChange={(value) => set("resolution", value)}
                />
                <SelectField
                  label="SOCIAL RATIO"
                  value={String(options.ratio)}
                  values={["16:9", "9:16", "1:1", "4:5", "3:4"]}
                  onChange={(value) => set("ratio", value)}
                />
                <div className="control"><span>FRAME FIT <PixieHelpButton optionId={String(options.mode) === "fill" ? "fill" : "fit"} label="FRAME FIT"/></span><Segments
                  value={String(options.mode)}
                  onChange={(value) => set("mode", value)}
                  values={[
                    { id: "fit", label: "FIT" },
                    { id: "fill", label: "FILL" },
                    { id: "crop", label: "CROP" },
                  ]}
                /></div>
              </>
            )}
            {tool.id === "video.extract_frames" && (
              <>
                <SelectField
                  label="CAPTURE MODE"
                  value={String(options.frameMode)}
                  values={[
                    { id: "one", label: "One Frame" },
                    { id: "seconds", label: "Every X Seconds" },
                    { id: "frames", label: "Every X Frames" },
                    { id: "fps", label: "FPS Sampling" },
                  ]}
                  onChange={(value) => set("frameMode", value)}
                />
                <SelectField
                  label="IMAGE FORMAT"
                  value={String(options.frameFormat)}
                  values={["jpg", "png", "webp"]}
                  onChange={(value) => set("frameFormat", value)}
                />
                {options.frameMode === "one" ? (
                  <NumberField
                    label="TIMESTAMP (SECONDS)"
                    value={Number(options.timestamp)}
                    onChange={(v) => set("timestamp", v)}
                  />
                ) : (
                  <NumberField
                    label={
                      options.frameMode === "fps"
                        ? "FRAMES PER SECOND"
                        : "INTERVAL"
                    }
                    value={Number(
                      options.frameMode === "fps"
                        ? options.fpsSampling
                        : options.interval,
                    )}
                    min={0.01}
                    onChange={(v) =>
                      set(
                        options.frameMode === "fps"
                          ? "fpsSampling"
                          : "interval",
                        v,
                      )
                    }
                  />
                )}
              </>
            )}
            {tool.id === "image.resize" && (
              <>
                <div className="dual-fields">
                  <NumberField
                    label="WIDTH"
                    value={Number(options.width)}
                    onChange={(v) => set("width", v)}
                  />
                  <NumberField
                    label="HEIGHT"
                    value={Number(options.height)}
                    onChange={(v) => set("height", v)}
                  />
                </div>
                <p className="control-note">
                  Aspect ratio is preserved. Transparent padding is used where
                  needed.
                </p>
              </>
            )}
            {tool.id === "image.crop" && (
              <>
                <SelectField
                  label="CROP RATIO"
                  value={String(options.ratio)}
                  values={["free", "16:9", "9:16", "1:1", "4:5", "3:4"]}
                  onChange={(value) => set("ratio", value)}
                />
                <div className="dual-fields">
                  <NumberField
                    label="X"
                    value={Number(options.cropX)}
                    onChange={(v) => set("cropX", v)}
                  />
                  <NumberField
                    label="Y"
                    value={Number(options.cropY)}
                    onChange={(v) => set("cropY", v)}
                  />
                  <NumberField
                    label="WIDTH"
                    value={Number(options.cropWidth)}
                    onChange={(v) => set("cropWidth", v)}
                  />
                  <NumberField
                    label="HEIGHT"
                    value={Number(options.cropHeight)}
                    onChange={(v) => set("cropHeight", v)}
                  />
                </div>
              </>
            )}
            {tool.id === "image.metadata" && (
              <>
                <SelectField
                  label="SAFE OPERATION"
                  value={String(options.metadataAction)}
                  values={[
                    { id: "removeGps", label: "Remove GPS" },
                    { id: "removeAll", label: "Remove All Metadata" },
                    {
                      id: "keepCopyright",
                      label: "Keep Copyright + Remove Other",
                    },
                  ]}
                  onChange={(value) => set("metadataAction", value)}
                />
                <div className="metadata-card">
                  {[
                    ["CAMERA", [":model"]],
                    ["LENS", [":lensmodel", ":lens"]],
                    ["DATE", [":datetimeoriginal"]],
                    ["DIMENSIONS", [":imagesize"]],
                    ["GPS", [":gpsposition", ":gpslatitude"]],
                    ["COPYRIGHT", [":copyright"]],
                    ["SOFTWARE", [":software"]],
                    ["COLOR SPACE", [":colorspace"]],
                  ].map(([label, keys]) => (
                    <div key={String(label)}>
                      <small>{String(label)}</small>
                      <span>{String(metaValue(keys as string[]) ?? "—")}</span>
                    </div>
                  ))}
                </div>
                <p className="warning-copy">
                  The original file is never overwritten. Metadata changes are
                  applied to a new output copy.
                </p>
              </>
            )}
            {tool.id === "audio.normalize" && (
              <NumberField
                label="TARGET LUFS"
                value={Number(options.lufs)}
                min={-30}
                max={-5}
                onChange={(v) => set("lufs", v)}
              />
            )}
            {tool.id === "audio.trim" && (
              <>
                <div className="dual-fields">
                  <NumberField
                    label="START (SEC)"
                    value={Number(options.start)}
                    min={0}
                    max={media?.duration}
                    onChange={(v) => set("start", v)}
                  />
                  <NumberField
                    label="END (SEC)"
                    value={Number(options.end)}
                    min={0.01}
                    max={media?.duration}
                    onChange={(v) => set("end", v)}
                  />
                </div>
                {media?.duration && (
                  <div className="trim-timeline">
                    <label>
                      START
                      <input
                        type="range"
                        min="0"
                        max={media.duration}
                        step="0.01"
                        value={Number(options.start)}
                        onChange={(e) =>
                          set(
                            "start",
                            Math.min(
                              Number(e.target.value),
                              Number(options.end),
                            ),
                          )
                        }
                      />
                    </label>
                    <label>
                      END
                      <input
                        type="range"
                        min="0"
                        max={media.duration}
                        step="0.01"
                        value={Number(options.end)}
                        onChange={(e) =>
                          set(
                            "end",
                            Math.max(
                              Number(e.target.value),
                              Number(options.start),
                            ),
                          )
                        }
                      />
                    </label>
                  </div>
                )}
              </>
            )}
            {tool.id === "audio.extract" && media?.audioStreams && (
              <SelectField
                label="AUDIO TRACK"
                value={String(options.streamIndex || 0)}
                values={media.audioStreams.map((stream, i) => ({
                  id: String(i),
                  label: `Track ${i + 1} · ${stream.codec} ${stream.language || ""}`,
                }))}
                onChange={(value) => set("streamIndex", Number(value))}
              />
            )}
            {tool.id === "subtitle.shift" && (
              <>
                <NumberField
                  label="SHIFT (MILLISECONDS)"
                  value={Number(options.shiftMs)}
                  min={-86_400_000}
                  onChange={(v) => set("shiftMs", v)}
                />
                <div className="quick-shifts">
                  {[-1000, -500, -100, 100, 500, 1000].map((value) => (
                    <button
                      key={value}
                      onClick={() =>
                        set("shiftMs", Number(options.shiftMs) + value)
                      }
                    >
                      {value > 0 ? "+" : ""}
                      {value / 1000}
                    </button>
                  ))}
                </div>
              </>
            )}
            {tool.id === "subtitle.split" && (
              <>
                <Segments
                  value={String(options.splitMode)}
                  onChange={(value) => set("splitMode", value)}
                  values={[
                    { id: "index", label: "CUE INDEX" },
                    { id: "time", label: "TIMESTAMP" },
                  ]}
                />
                <NumberField
                  label={
                    options.splitMode === "index"
                      ? "SPLIT BEFORE CUE"
                      : "SPLIT AT (MS)"
                  }
                  value={Number(
                    options.splitMode === "index"
                      ? options.splitIndex
                      : options.splitMs,
                  )}
                  onChange={(v) =>
                    set(
                      options.splitMode === "index" ? "splitIndex" : "splitMs",
                      v,
                    )
                  }
                />
              </>
            )}
            {tool.id === "subtitle.opencc" && (
              <SelectField
                label="CONVERSION"
                value={String(options.profile)}
                values={[
                  { id: "s2t", label: "簡體 → 繁體" },
                  { id: "t2s", label: "繁體 → 簡體" },
                  { id: "s2hk", label: "簡體 → 香港繁體" },
                  { id: "s2tw", label: "簡體 → 台灣繁體" },
                  { id: "t2hk", label: "繁體 → 香港繁體" },
                  { id: "t2tw", label: "繁體 → 台灣繁體" },
                ]}
                onChange={(value) => set("profile", value)}
              />
            )}
            {tool.id === "design.social_resize" && (
              <>
                <SelectField
                  label="PLATFORM PRESET"
                  value={String(options.preset)}
                  values={socialPresets.map((p) => ({
                    id: p.id,
                    label: `${p.platform} · ${p.label} (${p.width}×${p.height})`,
                  }))}
                  onChange={(value) => {
                    const p = socialPresets.find(
                      (entry) => entry.id === value,
                    )!;
                    setOptions((o) => ({
                      ...o,
                      preset: value,
                      size: `${p.width}x${p.height}`,
                    }));
                  }}
                />
                <Segments
                  value={String(options.mode)}
                  onChange={(value) => set("mode", value)}
                  values={[
                    { id: "fit", label: "FIT" },
                    { id: "fill", label: "FILL" },
                    { id: "crop", label: "CROP" },
                  ]}
                />
              </>
            )}
            {tool.id === "web.image_optimizer" && (
              <NumberField
                label="MAX WIDTH"
                value={Number(options.maxWidth)}
                min={320}
                max={8000}
                onChange={(v) => set("maxWidth", v)}
              />
            )}
            {tool.id.startsWith("video.") &&
              ![
                "video.extract_audio",
                "video.extract_frames",
                "video.merge",
              ].includes(tool.id) && (
                <div className="advanced-box">
                  <button onClick={() => setAdvanced(!advanced)}>
                    ADVANCED SETTINGS <span>{advanced ? "−" : "+"}</span>
                  </button>
                  {advanced && (
                    <div>
                      <SelectField
                        label={<>CODEC <PixieHelpButton optionId={String(options.codec || "auto") === "hevc" ? "hevc" : "codec"} label="VIDEO CODEC"/></>}
                        value={String(options.codec || "auto")}
                        values={["auto", "h264", "hevc", "av1", "vp9"]}
                        onChange={(value) => set("codec", value)}
                      />
                      <SelectField
                        label={<>{localized(
                          settings.language,
                          "HDR 處理",
                          "HDR HANDLING",
                          "HDR 処理",
                        )} <PixieHelpButton optionId="hdr-sdr" label="HDR → SDR"/></>}
                        value={String(options.hdrMode || "preserve")}
                        values={[
                          {
                            id: "preserve",
                            label: localized(
                              settings.language,
                              "保留 HDR",
                              "PRESERVE HDR",
                              "HDR を維持",
                            ),
                          },
                          {
                            id: "sdr",
                            label: localized(
                              settings.language,
                              "HDR → SDR 相容模式",
                              "HDR → SDR COMPATIBILITY",
                              "HDR → SDR 互換モード",
                            ),
                          },
                        ]}
                        onChange={(value) => set("hdrMode", value)}
                      />
                      <label className="option-checks">
                        <input
                          type="checkbox"
                          checked={Boolean(options.smartCopy)}
                          onChange={(event) =>
                            set("smartCopy", event.target.checked)
                          }
                        />
                        {localized(
                          settings.language,
                          "最快速安全串流複製／重新封裝",
                          "FASTEST SAFE STREAM COPY / REMUX",
                          "最速の安全なストリームコピー／再多重化",
                        )}
                      </label>
                      <NumberField
                        label="CRF"
                        value={Number(options.crf || 23)}
                        min={0}
                        max={51}
                        onChange={(v) => set("crf", v)}
                      />
                      <label className="control">
                        <span>VIDEO BITRATE (OPTIONAL)</span>
                        <input
                          value={String(options.videoBitrate || "")}
                          placeholder="e.g. 4M"
                          onChange={(e) => set("videoBitrate", e.target.value)}
                        />
                      </label>
                      <SelectField
                        label="RESOLUTION"
                        value={String(options.advancedResolution || "keep")}
                        values={["keep", "2160p", "1440p", "1080p", "720p"]}
                        onChange={(value) => set("advancedResolution", value)}
                      />
                      <NumberField
                        label="FPS (0 = KEEP)"
                        value={Number(options.fps || 0)}
                        min={0}
                        max={120}
                        onChange={(v) => set("fps", v)}
                      />
                      <SelectField
                        label="AUDIO BITRATE"
                        value={String(options.audioBitrate || "160k")}
                        values={["96k", "128k", "160k", "192k", "256k", "320k"]}
                        onChange={(value) => set("audioBitrate", value)}
                      />
                      <NumberField
                        label="THREADS (0 = AUTO)"
                        value={Number(options.threads || 0)}
                        min={0}
                        max={64}
                        onChange={(v) => set("threads", v)}
                      />
                    </div>
                  )}
                </div>
              )}
          </div>
          <div className="step-label start">
            <b>3</b>
            <span>{t(settings.language, "common.start")}</span>
          </div>
          <button
            className="pixel-button primary start-button"
            disabled={!files.length}
            onClick={start}
          >
            {toolTitle(settings.language, tool.id, tool.title)}
          </button>
          {queued && (
            <div className="notice success">
              ✓{" "}
              {localized(
                settings.language,
                "已加入處理佇列",
                "ADDED TO PROCESSING QUEUE",
                "処理キューに追加しました",
              )}
            </div>
          )}
          {error && <div className="notice error">{error}</div>}
        </div>
      </div>
    </WorkspaceShell>
  );
}

function NumberField({
  label,
  value,
  onChange,
  min = 0,
  max,
}: {
  label: string;
  value: number;
  onChange: (value: number) => void;
  min?: number;
  max?: number;
}) {
  return (
    <label className="control">
      <span>{label}</span>
      <input
        type="number"
        value={Number.isFinite(value) ? value : 0}
        min={min}
        max={max}
        step="any"
        onChange={(e) => onChange(Number(e.target.value))}
      />
    </label>
  );
}
function WorkspaceShell({
  tool,
  onBack,
  children,
  language,
}: {
  tool: ToolDefinition;
  onBack: () => void;
  children: React.ReactNode;
  language: string;
}) {
  return (
    <div className="page workspace-page">
      <button className="back-button" onClick={onBack}>
        ‹ {t(language, "common.back")}
      </button>
      <header className="workspace-header">
        <span className="tool-icon large">{tool.icon}</span>
        <div>
          <div className="eyebrow">
            <span /> {t(language, "app.local")}
          </div>
          <h1>{toolTitle(language, tool.id, tool.title)}</h1>
          <p>{toolDescription(language, tool.id, tool.description)}</p>
        </div>
      </header>
      {children}
    </div>
  );
}
