import { useEffect, useState } from "react";
import { openPath, revealItemInDir } from "@tauri-apps/plugin-opener";
import { clearHistory, getHistory } from "../services/bridge";
import type { HistoryItem } from "../types";
import { fileName, formatBytes, savedPercent } from "../utils/format";
import { toolById } from "../data/tools";

export function RecentPage({ refreshKey, onCount, onRunAgain }: { refreshKey: number; onCount: (count: number) => void; onRunAgain: (item: HistoryItem) => void }) {
  const [items, setItems] = useState<HistoryItem[]>([]); const [error, setError] = useState("");
  const load = () => getHistory().then((history) => { setItems(history); onCount(history.length); }).catch((e) => setError(String(e)));
  useEffect(() => { void load(); }, [refreshKey]);
  const clear = async () => { await clearHistory(); setItems([]); onCount(0); };
  return <div className="page recent-page"><header className="page-header simple"><div><div className="eyebrow"><span /> STORED ON THIS DEVICE</div><h1>RECENT JOBS</h1><p>Reopen your outputs or inspect what changed.</p></div>{!!items.length && <button className="pixel-button secondary" onClick={clear}>CLEAR HISTORY</button>}</header>
    {error && <div className="notice error">{error}</div>}
    {!items.length ? <div className="empty-panel"><span>↺</span><h2>NO RECENT JOBS</h2><p>Your completed jobs will appear here. Media content is never stored in the history database.</p></div> : <div className="history-list">
      {items.map((item) => <article key={item.id}><span className="history-icon">✓</span><div className="history-copy"><small>{item.createdAt}</small><strong>{fileName(item.inputPath.split(" | ")[0])}</strong><p>{toolById(item.action)?.title || item.action}</p></div><div className="history-stats"><span>{formatBytes(item.originalBytes)} → {formatBytes(item.resultBytes)}</span>{item.originalBytes > item.resultBytes && <b>{savedPercent(item.originalBytes, item.resultBytes)}% SMALLER</b>}</div><div className="history-actions"><button onClick={() => openPath(item.outputPath)}>OPEN OUTPUT</button><button onClick={() => onRunAgain(item)}>RUN AGAIN</button><button onClick={() => revealItemInDir(item.outputPath)}>FOLDER</button></div></article>)}
    </div>}
  </div>;
}
