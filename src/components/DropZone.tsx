import { chooseFiles } from "../services/bridge";
import { fileName } from "../utils/format";

export function DropZone({ files, onFiles, compact = false, multi = true, hint }: { files: string[]; onFiles: (files: string[]) => void; compact?: boolean; multi?: boolean; hint?: string }) {
  const browse = async () => { const picked = await chooseFiles(multi); if (picked.length) onFiles(picked); };
  return <div className={`drop-zone ${compact ? "compact" : ""} ${files.length ? "has-files" : ""}`} onDoubleClick={browse}>
    <div className="drop-corners" aria-hidden="true" />
    <span className="drop-icon" aria-hidden="true">{files.length ? "✓" : "⇩"}</span>
    {files.length ? <>
      <strong>{files.length === 1 ? fileName(files[0]) : `${files.length} FILES READY`}</strong>
      <span>{files.length === 1 ? files[0] : "Batch processing is enabled"}</span>
    </> : <><strong>DROP FILES HERE</strong><span>{hint || "Video, image, audio, subtitle or SVG"}</span></>}
    <button className="pixel-button secondary" onClick={browse}>{files.length ? "CHANGE FILES" : "SELECT FILES"}</button>
  </div>;
}
