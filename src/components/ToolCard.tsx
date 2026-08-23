import type { ToolDefinition } from "../types";
export function ToolCard({ tool, onClick }: { tool: ToolDefinition; onClick: () => void }) {
  return <button className="tool-card" onClick={onClick}>
    <span className="tool-icon" aria-hidden="true">{tool.icon}</span>
    <span className="tool-card-copy"><strong>{tool.title}</strong><small>{tool.description}</small></span>
    <span className="card-arrow" aria-hidden="true">›</span>
  </button>;
}
