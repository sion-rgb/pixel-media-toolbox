import { useMemo, useState } from "react";
import { convertFileSrc } from "@tauri-apps/api/core";
import {
  analyzeDuplicates,
  chooseFiles,
  chooseFolder,
  deleteDuplicate,
  inspectMedia,
  moveDuplicate,
  readMetadata,
} from "../services/bridge";
import type { AppSettings, DuplicateItem, ToolDefinition } from "../types";
import type { EnqueueSpec } from "../hooks/useQueue";
import { DropZone } from "./DropZone";
import { fileName } from "../utils/format";
import { localized, t, toolDescription, toolTitle } from "../i18n";
import { SmartMontageWorkspace } from "./SmartMontageWorkspace";
import { PixieHelpButton } from "./PixieHelpButton";

type Props = {
  tool: ToolDefinition;
  files: string[];
  onFiles: (files: string[]) => void;
  settings: AppSettings;
  enqueue: (spec: EnqueueSpec) => Promise<void>;
  onBack: () => void;
};
const imageExt = (path: string) =>
  /[.](jpe?g|png|webp|avif|heic|heif|hif|tiff?|bmp|gif)$/i.test(path);
const audioExt = (path: string) =>
  /[.](mp3|wav|m4a|aac|flac|ogg|opus|aiff?|alac|wma|ac3|eac3|ape|mka)$/i.test(
    path,
  );
const extensionFor = (
  id: string,
  options: Record<string, unknown>,
  source = "",
) =>
  id === "document.ocr"
    ? options.ocrOutput === "searchable-pdf"
      ? "pdf"
      : "txt"
    : id.includes("pptx")
      ? "pptx"
      : id === "document.html_to_pdf" ||
          (id === "document.markdown" && options.markdownOutput === "pdf")
        ? "pdf"
        : id === "document.markdown"
          ? "html"
          : id === "document.html_to_image"
            ? String(options.imageFormat || "png")
            : id === "subtitle.qc"
              ? "txt"
              : id === "subtitle.burn"
                ? "mp4"
                : id === "subtitle.fps" ||
                    id === "subtitle.reflow" ||
                    id === "image.privacy_clean"
                  ? source.split(".").pop()?.toLowerCase() ||
                    (id.startsWith("subtitle.") ? "srt" : "png")
                  : id === "video.photo_video"
                    ? "mp4"
                    : id === "video.quick_edit"
                      ? options.operation === "gif"
                        ? "gif"
                        : options.operation === "animated-webp"
                          ? "webp"
                          : ["thumbnail", "contact-sheet"].includes(
                                String(options.operation),
                              )
                            ? "jpg"
                            : "mp4"
                      : "bin";

function Segments({
  value,
  values,
  onChange,
}: {
  value: string;
  values: [string, string][];
  onChange: (value: string) => void;
}) {
  return (
    <div className="segments">
      {values.map(([id, label]) => (
        <button
          key={id}
          className={value === id ? "selected" : ""}
          onClick={() => onChange(id)}
        >
          {label}
        </button>
      ))}
    </div>
  );
}
function CreatorWorkflowWorkspace({
  tool,
  files,
  onFiles,
  settings,
  enqueue,
  onBack,
}: Props) {
  const l = (zh: string, en: string, ja: string) =>
    localized(settings.language, zh, en, ja);
  const [options, setOptions] = useState<Record<string, unknown>>({
    quality: "balanced",
    mode: "visual",
    paper: "A4",
    orientation: "portrait",
    margin: "12mm",
    ocrOutput: "txt",
    language: "chi_tra+eng+jpn",
    transition: "fade",
    fit: "blur",
    size: "1920x1080",
    slideDuration: 3,
    transitionDuration: 0.5,
    kenBurns: "none",
    operation: "trim",
    start: 0,
    end: 30,
    cropWidth: 1280,
    cropHeight: 720,
    cropX: 0,
    cropY: 0,
    speed: 1,
    fadeDuration: 1,
    timestamp: 0,
    markdownOutput: "html",
    imageFormat: "png",
    maxChars: 42,
    sourceFps: 24,
    targetFps: 25,
  });
  const patch = (value: Record<string, unknown>) =>
    setOptions((current) => ({ ...current, ...value }));
  const [music, setMusic] = useState<string[]>([]);
  const [url, setUrl] = useState("");
  const [metadata, setMetadata] = useState<Record<string, unknown>>();
  const [duplicates, setDuplicates] = useState<DuplicateItem[]>([]);
  const [busy, setBusy] = useState(false);
  const [message, setMessage] = useState("");
  const [advanced, setAdvanced] = useState(false);
  const images = useMemo(() => files.filter(imageExt), [files]);
  const canStart = tool.id.startsWith("document.html")
    ? !!(files[0] || url.trim())
    : tool.id.startsWith("workflow.")
      ? true
      : files.length > 0;
  const addMusic = async () => {
    const picked = await chooseFiles(true);
    setMusic((current) => [...current, ...picked.filter(audioExt)]);
  };
  const addExtra = async (key: string) => {
    const picked = await chooseFiles(false);
    if (picked[0]) patch({ [key]: picked[0] });
  };
  const autoFit = async () => {
    if (!music.length || !images.length) return;
    const infos = await Promise.all(
      music.map((path) => inspectMedia(path, settings.ffprobePath)),
    );
    const total = infos.reduce((sum, item) => sum + item.duration, 0);
    patch({ slideDuration: Math.max(0.3, total / images.length) });
    setMessage(
      l(
        `已配合音樂長度：每張約 ${(total / images.length).toFixed(2)} 秒`,
        `Matched music: about ${(total / images.length).toFixed(2)} seconds per image`,
        `音楽に合わせて1枚約 ${(total / images.length).toFixed(2)} 秒に設定しました`,
      ),
    );
  };
  const inspectPrivacy = async () => {
    if (!files[0]) return;
    setBusy(true);
    try {
      setMetadata(await readMetadata(files[0], settings.exiftoolPath));
    } finally {
      setBusy(false);
    }
  };
  const findDuplicates = async () => {
    setBusy(true);
    try {
      setDuplicates(await analyzeDuplicates(files));
      setMessage(
        l(
          "分析完成。只有在你明確按下動作時才會移動或刪除。",
          "Scan complete. Files move or delete only after an explicit action.",
          "解析完了。明示的に操作した場合のみ移動・削除します。",
        ),
      );
    } finally {
      setBusy(false);
    }
  };
  const move = async (path: string) => {
    const folder = await chooseFolder();
    if (folder) {
      await moveDuplicate(path, folder);
      setDuplicates((v) => v.filter((item) => item.path !== path));
    }
  };
  const remove = async (path: string) => {
    if (
      !confirm(
        l(
          "確定刪除此重複檔案？此動作無法復原。",
          "Delete this duplicate? This cannot be undone.",
          "この重複ファイルを削除しますか？元に戻せません。",
        ),
      )
    )
      return;
    await deleteDuplicate(path);
    setDuplicates((v) => v.filter((item) => item.path !== path));
  };
  const start = async () => {
    let inputs = [...files];
    let group = true;
    if (tool.id === "video.photo_video") {
      inputs = [...images, ...music];
      patch({ imageCount: images.length });
    }
    if (tool.id.startsWith("document.html")) {
      inputs = [url.trim() || files[0]];
    }
    if (tool.id === "image.privacy_clean") group = false;
    const ext = extensionFor(tool.id, options, inputs[0]);
    await enqueue({
      action: tool.id,
      title: tool.title,
      inputs,
      options: { ...options, imageCount: images.length },
      suffix: tool.id.split(".").pop() || "output",
      extension: ext,
      group,
      outputTitle: tool.id.replace(".", "-"),
    });
    setMessage(
      l(
        "已加入任務佇列。",
        "Added to the task queue.",
        "タスクキューに追加しました。",
      ),
    );
  };
  const header = (
    <>
      <button className="back-button" onClick={onBack}>
        ← {t(settings.language, "common.back")}
      </button>
      <header className="workspace-header">
        <span className="tool-icon large">{tool.icon}</span>
        <div>
          <div className="eyebrow">
            <span />
            01 · 02 · 03
          </div>
          <h1>{toolTitle(settings.language, tool.id, tool.title)}</h1>
          <p>{toolDescription(settings.language, tool.id, tool.description)}</p>
        </div>
      </header>
    </>
  );
  if (tool.id === "image.duplicates")
    return (
      <div className="page workspace-page">
        {header}
        <div className="creator-flow">
          <section>
            <div className="step-label">
              <b>1</b>
              <span>{t(settings.language, "common.input")}</span>
            </div>
            <DropZone
              files={files}
              onFiles={onFiles}
              hint={l(
                "選擇圖片或資料夾",
                "Choose images or a folder",
                "画像またはフォルダーを選択",
              )}
              language={settings.language}
            />
            <button
              className="pixel-button secondary"
              onClick={async () => {
                const folder = await chooseFolder();
                if (folder) onFiles([folder]);
              }}
            >
              {t(settings.language, "common.addFolder")}
            </button>
          </section>
          <section>
            <div className="step-label">
              <b>2</b>
              <span>{t(settings.language, "common.analyze")}</span>
            </div>
            <button
              className="pixel-button primary start-button"
              disabled={!files.length || busy}
              onClick={findDuplicates}
            >
              {busy
                ? l("分析中…", "ANALYZING…", "解析中…")
                : t(settings.language, "common.analyze")}
            </button>
            {message && <p className="notice success">{message}</p>}
          </section>
        </div>
        <div className="duplicate-groups">
          {duplicates.map((item) => (
            <article key={item.path}>
              <span>#{item.group}</span>
              <div>
                <strong>{fileName(item.path)}</strong>
                <small>
                  {item.similarity.toUpperCase()} · {item.path}
                </small>
              </div>
              <button onClick={() => move(item.path)}>
                {l("移動重複檔", "MOVE DUPLICATE", "重複を移動")}
              </button>
              <button className="danger" onClick={() => remove(item.path)}>
                {t(settings.language, "common.delete")}
              </button>
            </article>
          ))}
        </div>
      </div>
    );
  return (
    <div className="page workspace-page creator-workspace">
      {header}
      <div className="creator-flow">
        <section>
          <div className="step-label">
            <b>1</b>
            <span>{t(settings.language, "common.input")}</span>
          </div>
          {tool.id.startsWith("document.html") && (
            <label className="control">
              <span>HTML / URL</span>
              <input
                value={url}
                onChange={(e) => setUrl(e.target.value)}
                placeholder={l(
                  "貼上網址，或在下方加入 HTML 檔案",
                  "Paste a URL or add an HTML file below",
                  "URLを貼り付けるかHTMLファイルを追加",
                )}
              />
            </label>
          )}
          <DropZone
            files={files}
            onFiles={onFiles}
            multi={tool.id !== "video.quick_edit"}
            language={settings.language}
          />
          {tool.id === "video.photo_video" && (
            <>
              <div className="image-strip">
                {images.map((path, index) => (
                  <article
                    key={path}
                    draggable
                    onDragStart={(e) =>
                      e.dataTransfer.setData("index", String(index))
                    }
                    onDragOver={(e) => e.preventDefault()}
                    onDrop={(e) => {
                      const from = Number(e.dataTransfer.getData("index"));
                      const next = [...images];
                      const [moved] = next.splice(from, 1);
                      next.splice(index, 0, moved);
                      onFiles(next);
                    }}
                  >
                    <img src={convertFileSrc(path)} alt="" />
                    <span>{index + 1}</span>
                    <small>{fileName(path)}</small>
                    <input
                      aria-label="Slide duration"
                      type="number"
                      min=".3"
                      step=".1"
                      value={Number(options.slideDuration)}
                      onChange={(e) =>
                        patch({ slideDuration: Number(e.target.value) })
                      }
                    />
                  </article>
                ))}
              </div>
              <div className="strip-actions">
                <button
                  onClick={() =>
                    onFiles(
                      [...images].sort((a, b) =>
                        fileName(a).localeCompare(fileName(b)),
                      ),
                    )
                  }
                >
                  {l("依檔名排序", "SORT BY FILENAME", "ファイル名順")}
                </button>
                <button onClick={() => onFiles([...images].reverse())}>
                  {l("反轉次序", "REVERSE", "逆順")}
                </button>
              </div>
              <div className="music-well">
                <span>♫</span>
                <div>
                  <strong>{l("音樂", "MUSIC", "音楽")}</strong>
                  <small>
                    {music.length
                      ? music.map(fileName).join(" · ")
                      : l(
                          "可串接 MP3、WAV、M4A、AAC、FLAC",
                          "Chain MP3, WAV, M4A, AAC or FLAC",
                          "MP3・WAV・M4A・AAC・FLACを連結",
                        )}
                  </small>
                </div>
                <button onClick={addMusic}>
                  {t(settings.language, "common.add")}
                </button>
                <button disabled={!music.length} onClick={autoFit}>
                  AUTO FIT MUSIC
                </button>
              </div>
            </>
          )}
          {tool.id === "image.privacy_clean" && (
            <div className="privacy-preview">
              <button
                className="pixel-button secondary"
                disabled={!files.length || busy}
                onClick={inspectPrivacy}
              >
                {l(
                  "先檢查私隱資料",
                  "INSPECT PRIVATE METADATA",
                  "個人情報を確認",
                )}
              </button>
              {metadata && <pre>{JSON.stringify(metadata, null, 2)}</pre>}
            </div>
          )}
        </section>
        <section>
          <div className="step-label">
            <b>2</b>
            <span>{t(settings.language, "common.options")}</span>
          </div>
          <div className="controls-panel">
            {tool.id.includes("pptx") && (
              <label className="control">
                <span>{l("輸出模式", "OUTPUT MODE", "出力モード")} <PixieHelpButton optionId={tool.id === "document.pdf_to_pptx" ? "pdf-pptx-modes" : "html-pptx-modes"} label="OUTPUT MODE"/></span>
                <Segments
                  value={String(options.mode)}
                  onChange={(mode) => patch({ mode })}
                  values={[
                    ["visual", t(settings.language, "common.visual")],
                    ["editable", t(settings.language, "common.editable")],
                  ]}
                />
                {options.mode === "editable" && (
                  <small className="friendly-warning">
                    {t(settings.language, "common.experimental")}
                  </small>
                )}
              </label>
            )}
            {tool.id === "document.html_to_pdf" && (
              <>
                <label className="control">
                  <span>{l("紙張", "PAPER", "用紙")}</span>
                  <Segments
                    value={String(options.paper)}
                    onChange={(paper) => patch({ paper })}
                    values={[
                      ["A4", "A4"],
                      ["A3", "A3"],
                      ["Letter", "LETTER"],
                    ]}
                  />
                </label>
                <label className="control">
                  <span>{l("方向", "ORIENTATION", "向き")}</span>
                  <Segments
                    value={String(options.orientation)}
                    onChange={(orientation) => patch({ orientation })}
                    values={[
                      ["portrait", l("直向", "PORTRAIT", "縦")],
                      ["landscape", l("橫向", "LANDSCAPE", "横")],
                    ]}
                  />
                </label>
              </>
            )}
            {tool.id === "document.html_to_image" && (
              <label className="control">
                <span>{l("圖片格式", "IMAGE FORMAT", "画像形式")}</span>
                <Segments
                  value={String(options.imageFormat)}
                  onChange={(imageFormat) => patch({ imageFormat })}
                  values={[
                    ["png", "PNG"],
                    ["jpg", "JPG"],
                  ]}
                />
              </label>
            )}
            {tool.id === "document.markdown" && (
              <label className="control">
                <span>{l("輸出格式", "OUTPUT FORMAT", "出力形式")}</span>
                <Segments
                  value={String(options.markdownOutput)}
                  onChange={(markdownOutput) => patch({ markdownOutput })}
                  values={[
                    ["html", "HTML"],
                    ["pdf", "PDF"],
                  ]}
                />
              </label>
            )}
            {tool.id === "document.ocr" && (
              <>
                <label className="control">
                  <span>{l("輸出", "OUTPUT", "出力")} <PixieHelpButton optionId={String(options.ocrOutput) === "searchable-pdf" ? "searchable-pdf" : "ocr"} label="OCR OUTPUT"/></span>
                  <Segments
                    value={String(options.ocrOutput)}
                    onChange={(ocrOutput) => patch({ ocrOutput })}
                    values={[
                      ["txt", "TXT"],
                      [
                        "searchable-pdf",
                        l("可搜尋 PDF", "SEARCHABLE PDF", "検索可能PDF"),
                      ],
                    ]}
                  />
                </label>
                <label className="control">
                  <span>{l("辨識語言", "OCR LANGUAGES", "OCR言語")}</span>
                  <select
                    value={String(options.language)}
                    onChange={(e) => patch({ language: e.target.value })}
                  >
                    <option value="chi_tra+eng+jpn">
                      繁體中文 + English + 日本語
                    </option>
                    <option value="chi_tra+eng">繁體中文 + English</option>
                    <option value="eng">English</option>
                    <option value="jpn+eng">日本語 + English</option>
                  </select>
                </label>
                <div className="option-checks">
                  <label>
                    <input type="checkbox" defaultChecked /> DESKEW
                  </label>
                  <label>
                    <input type="checkbox" defaultChecked />{" "}
                    {l(
                      "基本掃描清理",
                      "BASIC SCAN CLEANUP",
                      "基本スキャン補正",
                    )}
                  </label>
                </div>
              </>
            )}
            {tool.id === "video.photo_video" && (
              <>
                <label className="control">
                  <span>
                    {l(
                      "畫面比例 / 平台",
                      "ASPECT / PLATFORM",
                      "比率 / プラットフォーム",
                    )}
                  </span>
                  <Segments
                    value={String(options.size)}
                    onChange={(size) => patch({ size })}
                    values={[
                      ["1920x1080", "16:9 · YOUTUBE"],
                      ["1080x1920", "9:16 · SHORTS / REEL"],
                      ["1080x1080", "1:1"],
                      ["1080x1350", "4:5"],
                      ["3840x2160", "YOUTUBE 4K"],
                    ]}
                  />
                </label>
                <label className="control">
                  <span>{l("圖片配合", "IMAGE FIT", "画像フィット")} <PixieHelpButton optionId={String(options.fit) === "blur" ? "blur-background" : String(options.fit)} label="IMAGE FIT"/></span>
                  <Segments
                    value={String(options.fit)}
                    onChange={(fit) => patch({ fit })}
                    values={[
                      ["fit", "FIT"],
                      ["fill", "FILL"],
                      [
                        "blur",
                        l("模糊背景", "BLURRED BACKGROUND", "ぼかし背景"),
                      ],
                    ]}
                  />
                </label>
                <label className="control">
                  <span>{l("轉場", "TRANSITION", "トランジション")}</span>
                  <select
                    value={String(options.transition)}
                    onChange={(e) => patch({ transition: e.target.value })}
                  >
                    <option value="none">NONE</option>
                    <option value="fade">FADE</option>
                    <option value="crossfade">CROSSFADE</option>
                    <option value="slide">SLIDE</option>
                    <option value="dissolve">DISSOLVE</option>
                    <option value="slow-zoom">SLOW ZOOM</option>
                  </select>
                </label>
                <label className="control">
                  <span>KEN BURNS / PAN & ZOOM</span>
                  <select
                    value={String(options.kenBurns)}
                    onChange={(e) => patch({ kenBurns: e.target.value })}
                  >
                    <option value="none">NONE</option>
                    <option value="zoom-in">ZOOM IN</option>
                    <option value="zoom-out">ZOOM OUT</option>
                    <option value="pan-left">PAN LEFT</option>
                    <option value="pan-right">PAN RIGHT</option>
                    <option value="random">RANDOM SUBTLE</option>
                  </select>
                </label>
              </>
            )}
            {tool.id === "video.quick_edit" && (
              <>
                <label className="control">
                  <span>{l("快速操作", "QUICK ACTION", "クイック操作")}</span>
                  <select
                    value={String(options.operation)}
                    onChange={(e) => patch({ operation: e.target.value })}
                  >
                    {[
                      ["trim", "TRIM"],
                      ["crop", "CROP"],
                      ["rotate-left", "ROTATE LEFT"],
                      ["rotate-right", "ROTATE RIGHT"],
                      ["flip-horizontal", "FLIP HORIZONTAL"],
                      ["flip-vertical", "FLIP VERTICAL"],
                      ["remove-audio", "REMOVE AUDIO"],
                      ["replace-audio", "REPLACE AUDIO"],
                      ["speed", "SPEED"],
                      ["fade", "FADE IN / OUT"],
                      ["watermark", "WATERMARK / LOGO"],
                      ["burn-subtitle", "BURN SUBTITLE"],
                      ["gif", "GIF EXPORT"],
                      ["animated-webp", "ANIMATED WEBP"],
                      ["thumbnail", "EXTRACT THUMBNAIL"],
                      ["contact-sheet", "CONTACT SHEET"],
                    ].map(([id, label]) => (
                      <option key={id} value={id}>
                        {label}
                      </option>
                    ))}
                  </select>
                </label>
                {options.operation === "trim" && (
                  <div className="inline-controls">
                    <label>
                      {l("開始（秒）", "START (SEC)", "開始（秒）")}
                      <input
                        type="number"
                        min="0"
                        step="0.1"
                        value={Number(options.start)}
                        onChange={(e) =>
                          patch({ start: Number(e.target.value) })
                        }
                      />
                    </label>
                    <label>
                      {l("結束（秒）", "END (SEC)", "終了（秒）")}
                      <input
                        type="number"
                        min="0.1"
                        step="0.1"
                        value={Number(options.end)}
                        onChange={(e) => patch({ end: Number(e.target.value) })}
                      />
                    </label>
                  </div>
                )}
                {options.operation === "crop" && (
                  <div className="dual-fields">
                    {["cropWidth", "cropHeight", "cropX", "cropY"].map(
                      (key) => (
                        <label className="control" key={key}>
                          <span>{key.replace("crop", "").toUpperCase()}</span>
                          <input
                            type="number"
                            min="0"
                            value={Number(options[key])}
                            onChange={(e) =>
                              patch({ [key]: Number(e.target.value) })
                            }
                          />
                        </label>
                      ),
                    )}
                  </div>
                )}
                {options.operation === "speed" && (
                  <label className="control">
                    <span>{l("速度倍率", "SPEED", "速度")}</span>
                    <input
                      type="number"
                      min="0.25"
                      max="4"
                      step="0.05"
                      value={Number(options.speed)}
                      onChange={(e) => patch({ speed: Number(e.target.value) })}
                    />
                  </label>
                )}
                {options.operation === "fade" && (
                  <label className="control">
                    <span>
                      {l("淡入淡出秒數", "FADE DURATION (SEC)", "フェード秒数")}
                    </span>
                    <input
                      type="number"
                      min="0.1"
                      max="10"
                      step="0.1"
                      value={Number(options.fadeDuration)}
                      onChange={(e) =>
                        patch({ fadeDuration: Number(e.target.value) })
                      }
                    />
                  </label>
                )}
                {options.operation === "thumbnail" && (
                  <label className="control">
                    <span>
                      {l("時間點（秒）", "TIMESTAMP (SEC)", "時刻（秒）")}
                    </span>
                    <input
                      type="number"
                      min="0"
                      step="0.1"
                      value={Number(options.timestamp)}
                      onChange={(e) =>
                        patch({ timestamp: Number(e.target.value) })
                      }
                    />
                  </label>
                )}
                {options.operation === "replace-audio" && (
                  <button
                    className="field-button"
                    onClick={() => addExtra("audioPath")}
                  >
                    {l(
                      "選擇替換音訊",
                      "CHOOSE REPLACEMENT AUDIO",
                      "差し替え音声を選択",
                    )}
                  </button>
                )}
                {options.operation === "watermark" && (
                  <button
                    className="field-button"
                    onClick={() => addExtra("watermarkPath")}
                  >
                    {l("選擇標誌圖片", "CHOOSE LOGO", "ロゴを選択")}
                  </button>
                )}
                {options.operation === "burn-subtitle" && (
                  <button
                    className="field-button"
                    onClick={() => addExtra("subtitlePath")}
                  >
                    {l("選擇字幕", "CHOOSE SUBTITLE", "字幕を選択")}
                  </button>
                )}
              </>
            )}
            {tool.id === "subtitle.qc" && (
              <div className="preset-card">
                <b>SUBTITLE QC <PixieHelpButton optionId="subtitle-qc" label="SUBTITLE QC"/></b>
                <span>
                  {l(
                    "偵測重疊、過長行、閱讀速度、無效時間與空白字幕。",
                    "Detect overlaps, long lines, reading speed, invalid timing and empty cues.",
                    "重なり、長文、読速度、無効時刻、空字幕を検出します。",
                  )}
                </span>
              </div>
            )}
            {tool.id === "subtitle.fps" && (
              <div className="inline-controls">
                <label>
                  SOURCE FPS
                  <input
                    type="number"
                    value={Number(options.sourceFps)}
                    onChange={(e) =>
                      patch({ sourceFps: Number(e.target.value) })
                    }
                  />
                </label>
                <label>
                  TARGET FPS
                  <input
                    type="number"
                    value={Number(options.targetFps)}
                    onChange={(e) =>
                      patch({ targetFps: Number(e.target.value) })
                    }
                  />
                </label>
              </div>
            )}
            {tool.id === "subtitle.reflow" && (
              <label className="control">
                <span>MAX CHARACTERS / LINE</span>
                <input
                  type="number"
                  min="12"
                  max="120"
                  value={Number(options.maxChars)}
                  onChange={(e) => patch({ maxChars: Number(e.target.value) })}
                />
              </label>
            )}
            {tool.id === "image.privacy_clean" && (
              <label className="control">
                <span>{l("清理範圍", "CLEANING", "削除範囲")} <PixieHelpButton optionId="privacy-clean" label="PRIVACY CLEAN"/></span>
                <Segments
                  value={String(options.metadataAction || "removeAll")}
                  onChange={(metadataAction) => patch({ metadataAction })}
                  values={[
                    [
                      "removeAll",
                      l(
                        "全部非必要資料",
                        "ALL UNNECESSARY",
                        "不要データすべて",
                      ),
                    ],
                    ["removeGps", "GPS / 序號"],
                    [
                      "keepCopyright",
                      l("保留版權", "KEEP COPYRIGHT", "著作権を保持"),
                    ],
                  ]}
                />
              </label>
            )}
            <button
              className="advanced-toggle"
              onClick={() => setAdvanced((value) => !value)}
            >
              ▾ {t(settings.language, "common.advanced")}
            </button>
            {advanced && (
              <div className="advanced-panel">
                <label className="control">
                  <span>{l("品質", "QUALITY", "品質")}</span>
                  <Segments
                    value={String(options.quality)}
                    onChange={(quality) => patch({ quality })}
                    values={[
                      ["high", t(settings.language, "common.bestQuality")],
                      ["balanced", t(settings.language, "common.balanced")],
                      ["small", t(settings.language, "common.smallFile")],
                    ]}
                  />
                </label>
                {tool.id === "document.html_to_pdf" && (
                  <>
                    <label className="control">
                      <span>MARGINS</span>
                      <input
                        value={String(options.margin)}
                        onChange={(e) => patch({ margin: e.target.value })}
                      />
                    </label>
                    <label>
                      <input
                        type="checkbox"
                        checked={Boolean(options.headerFooter)}
                        onChange={(e) =>
                          patch({ headerFooter: e.target.checked })
                        }
                      />{" "}
                      HEADER / FOOTER / PAGE NUMBERS
                    </label>
                  </>
                )}
              </div>
            )}
            <div className="step-label start">
              <b>3</b>
              <span>{t(settings.language, "common.start")}</span>
            </div>
            <button
              className="pixel-button primary start-button"
              disabled={!canStart}
              onClick={start}
            >
              {tool.id === "document.ocr"
                ? "OCR"
                : tool.id === "video.photo_video"
                  ? l("建立影片", "CREATE VIDEO", "動画を作成")
                  : t(settings.language, "common.start")}
            </button>
            {message && <div className="notice success">{message}</div>}
          </div>
        </section>
      </div>
    </div>
  );
}

export function CreatorWorkspace(props: Props) {
  return props.tool.id === "video.photo_video" ? (
    <SmartMontageWorkspace {...props} />
  ) : (
    <CreatorWorkflowWorkspace {...props} />
  );
}
