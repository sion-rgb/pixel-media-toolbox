import { categoryCopy, toolsFor } from "../data/tools";
import type { NavId, ToolDefinition } from "../types";
import { ToolCard } from "../components/ToolCard";
import { t } from "../i18n";
export function CategoryPage({ category, language, onTool }: { category: NavId; language: string; onTool: (tool: ToolDefinition) => void }) {
  const copy = categoryCopy[category]; const list = category === "design" ? [...toolsFor("design"), ...toolsFor("web")] : toolsFor(category);
  const localCopy = language === "zh-TW" ? "媒體工具只在這部電腦執行，不會上傳檔案。" : language === "ja" ? "メディア処理はこのPCだけで実行され、アップロードされません。" : "Media tools run on this computer. Nothing is uploaded.";
  return <div className="page category-page"><header className="page-header"><span className={`big-page-icon ${category}`}>{copy.icon}</span><div><div className="eyebrow"><span /> {t(language,"app.tagline")}</div><h1>{t(language,copy.titleKey)}</h1><p>{t(language,copy.subtitleKey)}</p></div></header><div className="tools-grid">{list.map((entry) => <ToolCard key={entry.id} tool={entry} language={language} onClick={() => onTool(entry)} />)}</div><div className="offline-note"><span>●</span><div><strong>{t(language,"app.local")}</strong><small>{localCopy}</small></div></div></div>;
}
