import { chooseFiles } from "../services/bridge";
import { fileName } from "../utils/format";
import { localized } from "../i18n";

export function DropZone({
  files,
  onFiles,
  compact = false,
  multi = true,
  hint,
  language = "zh-TW",
}: {
  files: string[];
  onFiles: (files: string[]) => void;
  compact?: boolean;
  multi?: boolean;
  hint?: string;
  language?: string;
}) {
  const browse = async () => {
    const picked = await chooseFiles(multi);
    if (picked.length) onFiles(picked);
  };
  const l = (zh: string, en: string, ja: string) =>
    localized(language, zh, en, ja);
  return (
    <div
      className={`drop-zone ${compact ? "compact" : ""} ${files.length ? "has-files" : ""}`}
      onDoubleClick={browse}
    >
      <div className="drop-corners" aria-hidden="true" />
      <span className="drop-icon" aria-hidden="true">
        {files.length ? "✓" : "⇩"}
      </span>
      {files.length ? (
        <>
          <strong>
            {files.length === 1
              ? fileName(files[0])
              : l(
                  `${files.length} 個檔案已就緒`,
                  `${files.length} FILES READY`,
                  `${files.length} ファイル準備完了`,
                )}
          </strong>
          <span>
            {files.length === 1
              ? l(
                  "已在本機分析 · 來源路徑保持私密",
                  "Analyzed locally · source path stays private",
                  "ローカル解析済み · 元のパスは非表示",
                )
              : l(
                  "已啟用批次處理",
                  "Batch processing is enabled",
                  "バッチ処理が有効です",
                )}
          </span>
        </>
      ) : (
        <>
          <strong>
            {l("將檔案拖到這裡", "DROP FILES HERE", "ここにファイルをドロップ")}
          </strong>
          <span>
            {hint ||
              l(
                "影片、圖片、音訊、字幕或 SVG",
                "Video, image, audio, subtitle or SVG",
                "動画・画像・音声・字幕・SVG",
              )}
          </span>
        </>
      )}
      <button className="pixel-button secondary" onClick={browse}>
        {files.length
          ? l("更換檔案", "CHANGE FILES", "ファイル変更")
          : l("選擇檔案", "SELECT FILES", "ファイル選択")}
      </button>
    </div>
  );
}
