import { categoryCopy, toolsFor } from "../data/tools";
import type { NavId } from "../types";
import { DropZone } from "../components/DropZone";

const categories: NavId[] = ["video", "image", "audio", "subtitle", "design", "web"];
export function HomePage({ files, onFiles, onNavigate, recentCount }: { files: string[]; onFiles: (paths: string[]) => void; onNavigate: (id: NavId) => void; recentCount: number }) {
  return <div className="page home-page">
    <header className="hero"><div className="eyebrow"><span /> FAST · LOCAL · PRIVATE</div><h1>PIXEL MEDIA<br /><em>TOOLBOX</em></h1><p>Professional tools without professional complexity.</p></header>
    <DropZone files={files} onFiles={onFiles} />
    <section className="category-grid" aria-label="Tool categories">
      {categories.map((id) => { const copy = categoryCopy[id]; return <button key={id} onClick={() => onNavigate(id)} className={`category-card ${id}`}><span className="category-icon">{copy.icon}</span><span><strong>{id.toUpperCase()}</strong><small>{toolsFor(id).length} TOOLS</small></span><i>›</i></button>; })}
    </section>
    <div className="home-lower"><button onClick={() => onNavigate("recent")}><span>↺</span><strong>RECENT JOBS</strong><small>{recentCount ? `${recentCount} completed locally` : "Your local history is empty"}</small></button><button onClick={() => onNavigate("settings")}><span>⚙</span><strong>SETTINGS</strong><small>Output, sound and performance</small></button></div>
  </div>;
}
