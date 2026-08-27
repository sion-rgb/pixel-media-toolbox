import { useRef } from "react";
import { categoryCopy, toolById, toolsFor } from "../data/tools";
import { previewToolHelp } from "../data/pixieHelp";
import type { HistoryItem, NavId } from "../types";
import { DropZone } from "../components/DropZone";
import { fileName } from "../utils/format";
import { t, toolDescription, toolTitle } from "../i18n";

const categories: NavId[] = [
  "video",
  "image",
  "audio",
  "document",
  "subtitle",
  "download",
  "workflow",
];
const quickIds = [
  "video.compress",
  "video.photo_video",
  "image.webp_avif",
  "pdf.merge",
  "document.pdf_to_pptx",
  "document.html_to_pdf",
  "document.ocr",
  "download.media",
];

export function HomePage({
  files,
  language,
  recent,
  onFiles,
  onNavigate,
  onQuickTool,
}: {
  files: string[];
  language: string;
  recent: HistoryItem[];
  onFiles: (paths: string[]) => void;
  onNavigate: (id: NavId) => void;
  onQuickTool: (id: string) => void;
}) {
  const previewTimer = useRef<number>(undefined);
  const preview = (id: string) => {
    window.clearTimeout(previewTimer.current);
    previewTimer.current = window.setTimeout(() => previewToolHelp(id), 520);
  };
  const cancelPreview = () => window.clearTimeout(previewTimer.current);
  return (
    <div className="page home-page">
      <header className="home-hero">
        <div>
          <div className="eyebrow">
            <span /> {t(language, "app.tagline")}
          </div>
          <h1>
            PIXEL MEDIA <em>TOOLBOX</em>
          </h1>
          <p>{t(language, "app.subtitle")}</p>
        </div>
        <div className="mission-chip">
          <b>{t(language, "common.ready")}</b>
          <span>01</span>
        </div>
      </header>
      <DropZone files={files} onFiles={onFiles} language={language} />
      <section className="quick-actions">
        <header>
          <div>
            <span className="section-kicker">01</span>
            <h2>{t(language, "home.quick")}</h2>
          </div>
          <button onClick={() => onNavigate("video")}>
            {t(language, "home.all")} →
          </button>
        </header>
        <div className="quick-grid">
          {quickIds.map((id, index) => {
            const item = toolById(id)!;
            return (
              <button
                key={id}
                onClick={() => onQuickTool(id)}
                onPointerEnter={() => preview(id)}
                onPointerLeave={cancelPreview}
                onFocus={() => preview(id)}
                onBlur={cancelPreview}
                className={index < 2 ? "featured" : ""}
              >
                <span className="quick-icon">{item.icon}</span>
                <strong>{toolTitle(language, item.id, item.title)}</strong>
                <small>
                  {toolDescription(language, item.id, item.description)}
                </small>
                <i>›</i>
              </button>
            );
          })}
        </div>
      </section>
      <section className="home-dashboard">
        <div className="category-launcher">
          <h2>{t(language, "home.categories")}</h2>
          <div>
            {categories.map((id) => {
              const copy = categoryCopy[id];
              return (
                <button key={id} onClick={() => onNavigate(id)}>
                  <span>{copy.icon}</span>
                  <strong>{t(language, copy.titleKey)}</strong>
                  <small>{toolsFor(id).length}</small>
                </button>
              );
            })}
          </div>
        </div>
        <div className="recent-mini">
          <header>
            <h2>{t(language, "home.recent")}</h2>
            <button onClick={() => onNavigate("recent")}>
              {t(language, "home.all")}
            </button>
          </header>
          {recent.length ? (
            recent.slice(0, 3).map((item) => (
              <button key={item.id} onClick={() => onNavigate("recent")}>
                <span>✓</span>
                <span>
                  <strong>{toolById(item.action)?.title ?? item.action}</strong>
                  <small>{fileName(item.outputPath)}</small>
                </span>
                <b>{t(language, "common.complete")}</b>
              </button>
            ))
          ) : (
            <div className="mini-empty">
              ↺<span>{t(language, "home.emptyRecent")}</span>
            </div>
          )}
        </div>
      </section>
    </div>
  );
}
