import { navItems } from "../data/tools";
import type { NavId } from "../types";

export function Sidebar({ active, onNavigate }: { active: NavId; onNavigate: (id: NavId) => void }) {
  return <aside className="sidebar">
    <button className="brand" onClick={() => onNavigate("home")} aria-label="Pixel Media Toolbox home">
      <span className="brand-mark" aria-hidden="true"><i /><i /><i /><i /><i /></span>
      <span><strong>PIXEL</strong><small>MEDIA TOOLBOX</small></span>
    </button>
    <nav aria-label="Main navigation">
      {navItems.map((item) => <button key={item.id} className={active === item.id ? "active" : ""} onClick={() => onNavigate(item.id)} data-section={item.id === "recent" ? "secondary" : undefined}>
        <span className="nav-icon" aria-hidden="true">{item.icon}</span><span>{item.label}</span>
      </button>)}
    </nav>
    <div className="privacy-chip"><span className="status-dot" /> LOCAL + PRIVATE</div>
    <div className="version">v1.1.0</div>
  </aside>;
}
