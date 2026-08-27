import { useRef } from "react";
import type { ToolDefinition } from "../types";
import { toolDescription, toolTitle } from "../i18n";
import { previewToolHelp } from "../data/pixieHelp";
export function ToolCard({ tool, language, onClick }: { tool: ToolDefinition; language: string; onClick: () => void }) {
  const previewTimer = useRef<number>(undefined);
  const preview = () => {
    window.clearTimeout(previewTimer.current);
    previewTimer.current = window.setTimeout(() => previewToolHelp(tool.id), 520);
  };
  const cancelPreview = () => window.clearTimeout(previewTimer.current);
  return <button className="tool-card" onClick={onClick} onPointerEnter={preview} onPointerLeave={cancelPreview} onFocus={preview} onBlur={cancelPreview}>
    <span className="tool-icon" aria-hidden="true">{tool.icon}</span>
    <span className="tool-card-copy"><strong>{toolTitle(language,tool.id,tool.title)}</strong><small>{toolDescription(language,tool.id,tool.description)}</small></span>
    <span className="card-arrow" aria-hidden="true">›</span>
  </button>;
}
