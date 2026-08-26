import type { ToolDefinition } from "../types";
import { toolDescription, toolTitle } from "../i18n";
export function ToolCard({ tool, language, onClick }: { tool: ToolDefinition; language: string; onClick: () => void }) {
  return <button className="tool-card" onClick={onClick}>
    <span className="tool-icon" aria-hidden="true">{tool.icon}</span>
    <span className="tool-card-copy"><strong>{toolTitle(language,tool.id,tool.title)}</strong><small>{toolDescription(language,tool.id,tool.description)}</small></span>
    <span className="card-arrow" aria-hidden="true">›</span>
  </button>;
}
