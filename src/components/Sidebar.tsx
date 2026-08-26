import { navItems } from "../data/tools";
import type { NavId } from "../types";
import { t } from "../i18n";

export function Sidebar({ active, language, collapsed, onToggle, onNavigate }: { active: NavId; language: string; collapsed: boolean; onToggle: () => void; onNavigate: (id: NavId) => void }) {
  return <aside className="sidebar">
    <button className="brand" onClick={() => onNavigate("home")} aria-label="Pixel Media Toolbox home">
      <span className="brand-mark" aria-hidden="true"><i /><i /><i /><i /><i /></span>
      <span><strong>PIXEL</strong><small>MEDIA TOOLBOX</small></span>
    </button>
    <button className="sidebar-collapse" onClick={onToggle} aria-label="Toggle sidebar">{collapsed ? "»" : "«"}</button>
    <nav aria-label="Main navigation">
      {navItems.map((item) => <button key={item.id} title={t(language,item.labelKey)} className={active === item.id ? "active" : ""} onClick={() => onNavigate(item.id)} data-section={item.id === "recent" ? "secondary" : undefined}>
        <span className="nav-icon" aria-hidden="true">{item.icon}</span><span>{t(language,item.labelKey)}</span>
      </button>)}
    </nav>
    <div className="privacy-chip"><span className="status-dot" /> {t(language,"app.local")}</div>
    <div className="version">{t(language,"app.version")}</div>
  </aside>;
}
