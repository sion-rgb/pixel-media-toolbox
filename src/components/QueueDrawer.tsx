import { revealItemInDir, openPath } from "@tauri-apps/plugin-opener";
import type { QueueJob } from "../types";
import { fileName, formatBytes, formatTime, savedPercent } from "../utils/format";

export function QueueDrawer({ jobs, open, onToggle, onCancel, onRetry, onClear }: { jobs: QueueJob[]; open: boolean; onToggle: () => void; onCancel: (id: string) => void; onRetry: (id: string) => void; onClear: () => void }) {
  const active = jobs.filter((job) => ["waiting", "processing"].includes(job.status)).length;
  return <>
    <button className={`queue-trigger ${active ? "busy" : ""}`} onClick={onToggle}><span className="queue-bars" /> PROCESSING <b>{active}</b></button>
    <aside className={`queue-drawer ${open ? "open" : ""}`} aria-hidden={!open}>
      <header><div><small>JOB QUEUE</small><h2>{active ? `${active} ACTIVE` : "ALL CLEAR"}</h2></div><button className="icon-button" onClick={onToggle} aria-label="Close queue">×</button></header>
      <div className="queue-list">
        {!jobs.length && <div className="empty-state"><span>□</span><strong>NO JOBS YET</strong><p>Completed and waiting work appears here.</p></div>}
        {jobs.map((job) => <article className={`queue-item ${job.status}`} key={job.id}>
          <div className="queue-item-head"><span className="file-glyph">{job.status === "done" ? "✓" : job.status === "error" ? "!" : job.action.startsWith("download.") ? "↓" : job.action.startsWith("pdf.") ? "P" : "▧"}</span><div><strong>{job.action.startsWith("download.") ? fileName(job.output) : fileName(job.inputs[0])}</strong><small>{job.title} · {job.status.toUpperCase()}</small></div><b>{job.indeterminate && job.status === "processing" ? "…" : `${Math.round(job.progress)}%`}</b></div>
          <div className={`pixel-progress ${job.indeterminate && job.status === "processing" ? "indeterminate" : ""}`}><i style={{ width: job.indeterminate ? "32%" : `${job.progress}%` }} /></div>
          {job.status === "processing" && <div className="queue-meta"><span>{(job.phase || "processing").toUpperCase()}{job.downloadedBytes != null ? ` · ${formatBytes(job.downloadedBytes)}${job.totalBytes ? ` / ${formatBytes(job.totalBytes)}` : ""}` : ""}</span><span>{job.speedBytes ? `${formatBytes(job.speedBytes)}/s · ` : ""}ETA {formatTime(job.etaSeconds)}</span></div>}
          {job.error && <details className="error-details"><summary>Unable to process this file — DETAILS</summary><pre>{job.error}</pre></details>}
          {job.result && <div className="result-stats"><span>{job.result.originalBytes ? `${formatBytes(job.result.originalBytes)} → ` : ""}{formatBytes(job.result.resultBytes)}</span>{job.result.originalBytes > 0 && <b>{savedPercent(job.result.originalBytes, job.result.resultBytes)}% SMALLER</b>}</div>}
          <div className="queue-actions">
            {["waiting", "processing"].includes(job.status) && <button onClick={() => onCancel(job.id)}>CANCEL</button>}
            {["error", "cancelled"].includes(job.status) && <button onClick={() => onRetry(job.id)}>RETRY</button>}
            {job.result && <><button onClick={() => openPath(job.result!.output)}>OPEN FILE</button><button onClick={() => revealItemInDir(job.result!.output)}>OPEN FOLDER</button></>}
          </div>
        </article>)}
      </div>
      {!!jobs.length && <footer><button className="text-button" onClick={onClear}>CLEAR COMPLETED</button></footer>}
    </aside>
    {open && <button className="drawer-scrim" aria-label="Close queue" onClick={onToggle} />}
  </>;
}
