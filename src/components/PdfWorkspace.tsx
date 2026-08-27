import { useEffect, useRef, useState } from "react";
import { convertFileSrc } from "@tauri-apps/api/core";
import type { EnqueueSpec } from "../hooks/useQueue";
import { inspectPdf, renderPdfPreview } from "../services/bridge";
import type { AppSettings, PdfInfo, ToolDefinition } from "../types";
import { fileName, formatBytes } from "../utils/format";
import { DropZone } from "./DropZone";
import { localized, t, toolDescription, toolTitle } from "../i18n";
import { PixieHelpButton } from "./PixieHelpButton";

type PageItem = { key: string; page: number; rotation: number };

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

function LazyPage({
  path,
  item,
  settings,
  password,
}: {
  path: string;
  item: PageItem;
  settings: AppSettings;
  password: string;
}) {
  const ref = useRef<HTMLDivElement>(null);
  const [source, setSource] = useState("");
  const [failed, setFailed] = useState(false);
  useEffect(() => {
    const node = ref.current;
    if (!node) return;
    let active = true;
    const observer = new IntersectionObserver(
      (entries) => {
        if (!entries.some((entry) => entry.isIntersecting)) return;
        observer.disconnect();
        renderPdfPreview(path, item.page, 240, password, settings.pdfiumPath)
          .then((result) => {
            if (active) setSource(convertFileSrc(result));
          })
          .catch(() => {
            if (active) setFailed(true);
          });
      },
      { rootMargin: "300px" },
    );
    observer.observe(node);
    return () => {
      active = false;
      observer.disconnect();
    };
  }, [path, item.page, password, settings.pdfiumPath]);
  return (
    <div
      ref={ref}
      className="pdf-thumb-image"
      style={{ transform: `rotate(${item.rotation}deg)` }}
    >
      {source ? (
        <img src={source} alt={`PDF page ${item.page}`} />
      ) : (
        <span>{failed ? "PREVIEW ERROR" : "LOADING…"}</span>
      )}
    </div>
  );
}

export function PdfWorkspace({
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
  const [info, setInfo] = useState<PdfInfo>();
  const [password, setPassword] = useState("");
  const [inspectError, setInspectError] = useState("");
  const [compression, setCompression] = useState("balanced");
  const [splitMode, setSplitMode] = useState("every");
  const [ranges, setRanges] = useState("1-3,5,8-10");
  const [everyN, setEveryN] = useState(5);
  const [pageSize, setPageSize] = useState("a4");
  const [imageMode, setImageMode] = useState("fit");
  const [imageFormat, setImageFormat] = useState("png");
  const [dpi, setDpi] = useState("screen");
  const [pages, setPages] = useState<PageItem[]>([]);
  const [visibleCount, setVisibleCount] = useState(50);
  const [dragging, setDragging] = useState<number>();
  const [fileDragging, setFileDragging] = useState<number>();
  const [queued, setQueued] = useState(false);
  const [error, setError] = useState("");
  const needsPdf = tool.id !== "pdf.images_to_pdf";

  useEffect(() => {
    setInfo(undefined);
    setInspectError("");
    setPages([]);
    setVisibleCount(50);
    setQueued(false);
    setError("");
    if (!needsPdf || !files[0]) return;
    let active = true;
    inspectPdf(files[0], password, settings.qpdfPath)
      .then((result) => {
        if (!active) return;
        setInfo(result);
        if (result.pages)
          setPages(
            Array.from({ length: result.pages }, (_, index) => ({
              key: `${index + 1}-0`,
              page: index + 1,
              rotation: 0,
            })),
          );
      })
      .catch((reason) => {
        if (active) setInspectError(String(reason));
      });
    return () => {
      active = false;
    };
  }, [files[0], password, settings.qpdfPath, tool.id, needsPdf]);

  const reorderFiles = (from: number, to: number) => {
    if (from === to) return;
    const next = [...files];
    const [entry] = next.splice(from, 1);
    next.splice(to, 0, entry);
    onFiles(next);
  };
  const reorderPages = (from: number, to: number) => {
    if (from === to) return;
    setPages((current) => {
      const next = [...current];
      const [entry] = next.splice(from, 1);
      next.splice(to, 0, entry);
      return next;
    });
  };
  const start = async () => {
    setError("");
    setQueued(false);
    if (!files.length) {
      setError(`Select ${needsPdf ? "a PDF" : "one or more images"}.`);
      return;
    }
    if (tool.id === "pdf.merge" && files.length < 2) {
      setError("MERGE PDF requires at least two files.");
      return;
    }
    if (info?.passwordRequired) {
      setError("Enter the known password to unlock this PDF.");
      return;
    }
    if (tool.id === "pdf.reorder" && !pages.length) {
      setError("Keep at least one page.");
      return;
    }
    const options: Record<string, unknown> = {
      password,
      compression,
      splitMode,
      ranges,
      everyN,
      pageSize,
      imageMode,
      imageFormat,
      dpi,
      pages: pages.map(({ page, rotation }) => ({ page, rotation })),
    };
    const extension = tool.id === "pdf.to_images" ? imageFormat : "pdf";
    const suffix =
      tool.id === "pdf.merge"
        ? "merged"
        : tool.id === "pdf.compress"
          ? "compressed"
          : tool.id === "pdf.split"
            ? "split"
            : tool.id === "pdf.reorder"
              ? "reordered"
              : tool.id === "pdf.images_to_pdf"
                ? "collection"
                : "pages";
    try {
      await enqueue({
        action: tool.id,
        title: tool.title,
        inputs: files,
        options,
        suffix,
        extension,
        group: true,
      });
      setQueued(true);
    } catch (reason) {
      setError(String(reason));
    }
  };

  const fileList = (tool.id === "pdf.merge" ||
    tool.id === "pdf.images_to_pdf") &&
    files.length > 0 && (
      <div className="reorder-list pdf-file-order">
        {files.map((path, index) => (
          <div
            key={`${path}-${index}`}
            draggable
            onDragStart={() => setFileDragging(index)}
            onDragOver={(event) => event.preventDefault()}
            onDrop={() => {
              if (fileDragging != null) reorderFiles(fileDragging, index);
              setFileDragging(undefined);
            }}
          >
            <span>≡</span>
            <b>{index + 1}</b>
            <strong>{fileName(path)}</strong>
            <button
              onClick={() => onFiles(files.filter((_, item) => item !== index))}
            >
              ×
            </button>
            <button onClick={() => reorderFiles(index, Math.max(0, index - 1))}>
              ↑
            </button>
          </div>
        ))}
      </div>
    );

  return (
    <div className="page workspace-page pdf-workspace">
      <button className="back-button" onClick={onBack}>
        ‹ {t(settings.language,"common.back")}
      </button>
      <header className="workspace-header">
        <span className="tool-icon large">{tool.icon}</span>
        <div>
          <div className="eyebrow">
            <span /> {t(settings.language,"app.local")}
          </div>
          <h1>{toolTitle(settings.language,tool.id,tool.title)}</h1>
          <p>{toolDescription(settings.language,tool.id,tool.description)}</p>
        </div>
      </header>
      <div className="pdf-grid">
        <section>
          <div className="step-label">
            <b>1</b>
            <span>{needsPdf ? localized(settings.language,"選擇 PDF","SELECT PDF","PDF を選択") : localized(settings.language,"選擇圖片","SELECT IMAGES","画像を選択")}</span>
          </div>
          <DropZone
            files={files}
            onFiles={onFiles}
            compact
            multi={tool.id === "pdf.merge" || tool.id === "pdf.images_to_pdf"}
            hint={needsPdf ? "PDF" : "JPG · PNG · WEBP"}
            language={settings.language}
          />
          {fileList}
          {needsPdf && files[0] && (
            <div className="pdf-info-card">
              <div>
                <small>FILE</small>
                <strong>{fileName(files[0])}</strong>
              </div>
              <div>
                <small>PAGES</small>
                <strong>
                  {info?.passwordRequired ? "LOCKED" : (info?.pages ?? "…")}
                </strong>
              </div>
              <div>
                <small>SIZE</small>
                <strong>{formatBytes(info?.size || 0)}</strong>
              </div>
              <div>
                <small>SECURITY</small>
                <strong>{info?.encrypted ? "ENCRYPTED" : "OPEN"}</strong>
              </div>
            </div>
          )}
          {needsPdf && info?.encrypted && (
            <label className="control pdf-password">
              <span>KNOWN PDF PASSWORD</span>
              <input
                type="password"
                autoComplete="off"
                value={password}
                placeholder="Password is used only for this operation"
                onChange={(event) => setPassword(event.target.value)}
              />
            </label>
          )}
          {inspectError && <div className="notice error">{inspectError}</div>}
          {tool.id === "pdf.reorder" && info && !info.passwordRequired && (
            <div className="page-organizer">
              <header>
                <strong>PAGE ORGANIZER</strong>
                <small>
                  {pages.length} of {info.pages} pages kept · thumbnails load on
                  demand
                </small>
              </header>
              <div className="pdf-page-grid">
                {pages.slice(0, visibleCount).map((item, index) => (
                  <article
                    key={item.key}
                    draggable
                    onDragStart={() => setDragging(index)}
                    onDragOver={(event) => event.preventDefault()}
                    onDrop={() => {
                      if (dragging != null) reorderPages(dragging, index);
                      setDragging(undefined);
                    }}
                  >
                    <span className="drag-handle">≡</span>
                    <LazyPage
                      path={files[0]}
                      item={item}
                      settings={settings}
                      password={password}
                    />
                    <footer>
                      <b>PAGE {item.page}</b>
                      <button
                        onClick={() =>
                          setPages((current) =>
                            current.map((entry) =>
                              entry.key === item.key
                                ? {
                                    ...entry,
                                    key: `${entry.page}-${Date.now()}`,
                                    rotation: (entry.rotation + 90) % 360,
                                  }
                                : entry,
                            ),
                          )
                        }
                      >
                        ↻
                      </button>
                      <button
                        onClick={() =>
                          setPages((current) =>
                            current.filter((entry) => entry.key !== item.key),
                          )
                        }
                      >
                        ×
                      </button>
                    </footer>
                  </article>
                ))}
              </div>
              {visibleCount < pages.length && (
                <button
                  className="pixel-button secondary load-pages"
                  onClick={() =>
                    setVisibleCount((count) =>
                      Math.min(pages.length, count + 50),
                    )
                  }
                >
                  LOAD NEXT {Math.min(50, pages.length - visibleCount)} PAGES
                </button>
              )}
            </div>
          )}
        </section>
        <section>
          <div className="step-label">
            <b>2</b>
            <span>OPTIONS</span>
          </div>
          <div className="controls-panel">
            {tool.id === "pdf.merge" && (
              <>
                <p className="control-note">
                  Drag the selected files into the exact merge order. Existing
                  vector text, links, and page sizes are passed through by qpdf.
                </p>
                <div className="pdf-callout">
                  {files.length} PDF FILES · OUTPUT ORDER MATCHES THE LIST
                </div>
              </>
            )}
            {tool.id === "pdf.compress" && (
              <>
                <label className="control">
                  <span>COMPRESSION PRESET</span>
                  <Segments
                    value={compression}
                    onChange={setCompression}
                    values={[
                      { id: "light", label: "LIGHT" },
                      { id: "balanced", label: "BALANCED" },
                      { id: "strong", label: "STRONG" },
                    ]}
                  />
                </label>
                <div className="compression-notes">
                  <p>
                    <b>LIGHT</b> quality 85 images + structural compression
                  </p>
                  <p>
                    <b>BALANCED</b> quality 68 images + structural compression
                  </p>
                  <p>
                    <b>STRONG</b> quality 48 images + structural compression
                  </p>
                </div>
                <p className="warning-copy">
                  This is real stream and embedded-image recompression. Vector
                  text stays vector. qpdf does not pretend to downsample page
                  DPI, and already-efficient text PDFs may shrink only slightly.
                </p>
              </>
            )}
            {tool.id === "pdf.split" && (
              <>
                <label className="control">
                  <span>SPLIT METHOD</span>
                  <Segments
                    value={splitMode}
                    onChange={setSplitMode}
                    values={[
                      { id: "every", label: "EVERY PAGE" },
                      { id: "ranges", label: "RANGES" },
                      { id: "everyN", label: "EVERY N" },
                    ]}
                  />
                </label>
                {splitMode === "ranges" && (
                  <label className="control">
                    <span>PAGE RANGES</span>
                    <input
                      value={ranges}
                      onChange={(event) => setRanges(event.target.value)}
                      placeholder="1-3,5,8-10"
                    />
                  </label>
                )}
                {splitMode === "everyN" && (
                  <label className="control">
                    <span>PAGES PER FILE</span>
                    <input
                      type="number"
                      min="1"
                      max={info?.pages || 10000}
                      value={everyN}
                      onChange={(event) =>
                        setEveryN(Math.max(1, Number(event.target.value)))
                      }
                    />
                  </label>
                )}
                <p className="control-note">
                  Each comma-separated page or range becomes a separately
                  numbered PDF. Existing files are never overwritten.
                </p>
              </>
            )}
            {tool.id === "pdf.reorder" && (
              <>
                <div className="pdf-callout">
                  DRAG · ROTATE 90° · REMOVE · EXPORT
                </div>
                <p className="control-note">
                  Only the pages currently visible in the organizer list are
                  included, in that order. “Load next” controls thumbnail
                  rendering only; all kept pages remain in the output list.
                </p>
              </>
            )}
            {tool.id === "pdf.images_to_pdf" && (
              <>
                <label className="control">
                  <span>PAGE SIZE</span>
                  <Segments
                    value={pageSize}
                    onChange={setPageSize}
                    values={[
                      { id: "a4", label: "A4" },
                      { id: "original", label: "ORIGINAL" },
                    ]}
                  />
                </label>
                {pageSize === "a4" && (
                  <label className="control">
                    <span>IMAGE PLACEMENT <PixieHelpButton optionId={imageMode} label="IMAGE PLACEMENT"/></span>
                    <Segments
                      value={imageMode}
                      onChange={setImageMode}
                      values={[
                        { id: "fit", label: "FIT" },
                        { id: "fill", label: "FILL" },
                      ]}
                    />
                  </label>
                )}
                <p className="control-note">
                  One ordered image per page. FIT keeps the full image; FILL may
                  crop beyond the page edge. Original pages use image dimensions
                  at 96 DPI.
                </p>
              </>
            )}
            {tool.id === "pdf.to_images" && (
              <>
                <label className="control">
                  <span>IMAGE FORMAT</span>
                  <select
                    value={imageFormat}
                    onChange={(event) => setImageFormat(event.target.value)}
                  >
                    <option value="png">PNG</option>
                    <option value="jpg">JPG · QUALITY 92</option>
                    <option value="webp">WEBP · LOSSLESS</option>
                  </select>
                </label>
                <label className="control">
                  <span>RENDER RESOLUTION</span>
                  <Segments
                    value={dpi}
                    onChange={setDpi}
                    values={[
                      { id: "screen", label: "SCREEN 72" },
                      { id: "print", label: "PRINT 150" },
                      { id: "high", label: "HIGH 300" },
                    ]}
                  />
                </label>
                <p className="control-note">
                  PDFium renders one page at a time and writes a numbered image
                  before continuing, keeping memory bounded.
                </p>
              </>
            )}
            <div className="step-label start">
              <b>3</b>
              <span>{t(settings.language,"common.start")}</span>
            </div>
            <button
              className="pixel-button primary start-button"
              disabled={!files.length || !!info?.passwordRequired}
              onClick={() => void start()}
            >
              {toolTitle(settings.language,tool.id,tool.title)}
            </button>
            {queued && (
              <div className="notice success">✓ {localized(settings.language,"已加入處理佇列","ADDED TO PROCESSING QUEUE","処理キューに追加しました")}</div>
            )}
            {error && <div className="notice error">{error}</div>}
          </div>
        </section>
      </div>
    </div>
  );
}
