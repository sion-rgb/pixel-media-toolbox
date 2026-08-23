import { categoryCopy, toolsFor } from "../data/tools";
import type { NavId, ToolDefinition } from "../types";
import { ToolCard } from "../components/ToolCard";
export function CategoryPage({ category, onTool }: { category: NavId; onTool: (tool: ToolDefinition) => void }) {
  const copy = categoryCopy[category]; const list = toolsFor(category);
  return <div className="page category-page"><header className="page-header"><span className={`big-page-icon ${category}`}>{copy.icon}</span><div><div className="eyebrow"><span /> LOCAL PROCESSING</div><h1>{copy.title}</h1><p>{copy.subtitle}</p></div></header><div className="tools-grid">{list.map((tool) => <ToolCard key={tool.id} tool={tool} onClick={() => onTool(tool)} />)}</div><div className="offline-note"><span>●</span><div><strong>YOUR FILES STAY HERE</strong><small>Media tools run on this computer. Nothing is uploaded.</small></div></div></div>;
}
