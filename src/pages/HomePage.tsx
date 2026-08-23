import { categoryCopy, toolsFor } from "../data/tools";
import type { NavId } from "../types";
import { DropZone } from "../components/DropZone";

const categories: NavId[] = ["download", "video", "image", "audio", "pdf", "subtitle", "design", "web"];
const quickActions = [
  ["download.media", "↓", "DOWNLOAD VIDEO"], ["video.compress", "▥", "COMPRESS VIDEO"],
  ["video.extract_audio", "♫", "CONVERT TO MP3"], ["pdf.merge", "⊕", "MERGE PDF"],
  ["pdf.compress", "PDF", "COMPRESS PDF"], ["image.webp_avif", "W", "IMAGE TO WEBP"],
] as const;
export function HomePage({ files, onFiles, onNavigate, onQuickTool, recentCount }: { files: string[]; onFiles: (paths: string[]) => void; onNavigate: (id: NavId) => void; onQuickTool: (id: string) => void; recentCount: number }) {
  return <div className="page home-page">
    <header className="hero"><div className="eyebrow"><span /> FAST · LOCAL · PRIVATE</div><h1>PIXEL MEDIA<br /><em>TOOLBOX</em></h1><p>Professional tools without professional complexity.</p></header>
    <DropZone files={files} onFiles={onFiles} />
    <section className="category-grid" aria-label="Tool categories">
      {categories.map((id) => { const copy = categoryCopy[id]; return <button key={id} onClick={() => onNavigate(id)} className={`category-card ${id}`}><span className="category-icon">{copy.icon}</span><span><strong>{id.toUpperCase()}</strong><small>{toolsFor(id).length} TOOLS</small></span><i>›</i></button>; })}
    </section>
    <section className="quick-actions" aria-label="Quick actions"><h2>QUICK ACTIONS</h2><div>{quickActions.map(([id, icon, label]) => <button key={id} onClick={() => onQuickTool(id)}><span>{icon}</span><strong>{label}</strong><i>›</i></button>)}</div></section>
    <div className="home-lower"><button onClick={() => onNavigate("recent")}><span>↺</span><strong>RECENT JOBS</strong><small>{recentCount ? `${recentCount} completed locally` : "Your local history is empty"}</small></button><button onClick={() => onNavigate("settings")}><span>⚙</span><strong>SETTINGS</strong><small>Output, sound and performance</small></button></div>
  </div>;
}
