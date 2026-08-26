import { revealItemInDir, openPath } from "@tauri-apps/plugin-opener";
import type { QueueJob } from "../types";
import {
  fileName,
  formatBytes,
  formatTime,
  savedPercent,
} from "../utils/format";
import { localized, t } from "../i18n";

export function QueueDrawer({
  jobs,
  open,
  onToggle,
  onCancel,
  onRetry,
  onClear,
  language,
}: {
  jobs: QueueJob[];
  open: boolean;
  onToggle: () => void;
  onCancel: (id: string) => void;
  onRetry: (id: string) => void;
  onClear: () => void;
  language: string;
}) {
  const l = (zh: string, en: string, ja: string) =>
    localized(language, zh, en, ja);
  const active = jobs.filter((job) =>
    ["waiting", "processing"].includes(job.status),
  ).length;
  return (
    <>
      <button
        className={`queue-trigger ${active ? "busy" : ""}`}
        onClick={onToggle}
      >
        <span className="queue-bars" /> {t(language, "common.processing")}{" "}
        <b>{active}</b>
      </button>
      <aside
        className={`queue-drawer ${open ? "open" : ""}`}
        aria-hidden={!open}
      >
        <header>
          <div>
            <small>{t(language, "queue.title")}</small>
            <h2>
              {active
                ? l(
                    `${active} 個執行中`,
                    `${active} ACTIVE`,
                    `${active} 件実行中`,
                  )
                : l("全部完成", "ALL CLEAR", "すべて完了")}
            </h2>
          </div>
          <button
            className="icon-button"
            onClick={onToggle}
            aria-label={l("關閉佇列", "Close queue", "キューを閉じる")}
          >
            ×
          </button>
        </header>
        <div className="queue-list">
          {!jobs.length && (
            <div className="empty-state">
              <span>□</span>
              <strong>{t(language, "queue.empty")}</strong>
              <p>
                {l(
                  "等待與已完成的工作會顯示在這裡。",
                  "Completed and waiting work appears here.",
                  "待機中・完了した作業がここに表示されます。",
                )}
              </p>
            </div>
          )}
          {jobs.map((job) => (
            <article className={`queue-item ${job.status}`} key={job.id}>
              <div className="queue-item-head">
                <span className="file-glyph">
                  {job.status === "done"
                    ? "✓"
                    : job.status === "error"
                      ? "!"
                      : job.action.startsWith("download.")
                        ? "↓"
                        : job.action.startsWith("pdf.")
                          ? "P"
                          : "▧"}
                </span>
                <div>
                  <strong>
                    {job.action.startsWith("download.")
                      ? fileName(job.output)
                      : fileName(job.inputs[0])}
                  </strong>
                  <small>
                    {job.title} · {job.status.toUpperCase()}
                  </small>
                </div>
                <b>
                  {job.indeterminate && job.status === "processing"
                    ? "…"
                    : `${Math.round(job.progress)}%`}
                </b>
              </div>
              <div
                className={`pixel-progress ${job.indeterminate && job.status === "processing" ? "indeterminate" : ""}`}
              >
                <i
                  style={{
                    width: job.indeterminate ? "32%" : `${job.progress}%`,
                  }}
                />
              </div>
              {job.status === "processing" && (
                <div className="queue-meta">
                  <span>
                    {(job.phase || "processing").toUpperCase()}
                    {job.downloadedBytes != null
                      ? ` · ${formatBytes(job.downloadedBytes)}${job.totalBytes ? ` / ${formatBytes(job.totalBytes)}` : ""}`
                      : ""}
                  </span>
                  <span>
                    {job.speedBytes
                      ? `${formatBytes(job.speedBytes)}/s · `
                      : ""}
                    ETA {formatTime(job.etaSeconds)}
                  </span>
                </div>
              )}
              {job.error && (
                <details className="error-details">
                  <summary>
                    {t(language, "error.short")} —{" "}
                    {t(language, "error.details")}
                  </summary>
                  <pre>{job.error}</pre>
                </details>
              )}
              {job.result && (
                <div className="result-stats">
                  <span>
                    {job.result.originalBytes
                      ? `${formatBytes(job.result.originalBytes)} → `
                      : ""}
                    {formatBytes(job.result.resultBytes)}
                  </span>
                  {job.result.originalBytes > 0 && (
                    <b>
                      {savedPercent(
                        job.result.originalBytes,
                        job.result.resultBytes,
                      )}
                      % SMALLER
                    </b>
                  )}
                </div>
              )}
              <div className="queue-actions">
                {["waiting", "processing"].includes(job.status) && (
                  <button onClick={() => onCancel(job.id)}>
                    {t(language, "common.cancel")}
                  </button>
                )}
                {["error", "cancelled"].includes(job.status) && (
                  <button onClick={() => onRetry(job.id)}>
                    {l("重試", "RETRY", "再試行")}
                  </button>
                )}
                {job.result && (
                  <>
                    <button onClick={() => openPath(job.result!.output)}>
                      {t(language, "common.open")}
                    </button>
                    <button onClick={() => revealItemInDir(job.result!.output)}>
                      {l("開啟資料夾", "OPEN FOLDER", "フォルダーを開く")}
                    </button>
                  </>
                )}
              </div>
            </article>
          ))}
        </div>
        {!!jobs.length && (
          <footer>
            <button className="text-button" onClick={onClear}>
              {l("清除已完成", "CLEAR COMPLETED", "完了項目を消去")}
            </button>
          </footer>
        )}
      </aside>
      {open && (
        <button
          className="drawer-scrim"
          aria-label="Close queue"
          onClick={onToggle}
        />
      )}
    </>
  );
}
