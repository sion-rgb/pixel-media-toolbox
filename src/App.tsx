import { useCallback, useEffect, useState } from "react";
import { getCurrentWebview } from "@tauri-apps/api/webview";
import "./App.css";
import { Sidebar } from "./components/Sidebar";
import { QueueDrawer } from "./components/QueueDrawer";
import { ToolWorkspace } from "./components/ToolWorkspace";
import { HomePage } from "./pages/HomePage";
import { CategoryPage } from "./pages/CategoryPage";
import { RecentPage } from "./pages/RecentPage";
import { SettingsPage } from "./pages/SettingsPage";
import { AboutPage } from "./pages/AboutPage";
import { categoryForPath, toolById } from "./data/tools";
import { detectTools, getHistory, loadSettings, saveSettings } from "./services/bridge";
import { defaultSettings, type AppSettings, type NavId, type ToolDefinition, type ToolStatus } from "./types";
import { useAudio } from "./hooks/useAudio";
import { useQueue } from "./hooks/useQueue";

function App() {
  const [active, setActive] = useState<NavId>("home");
  const [selectedTool, setSelectedTool] = useState<ToolDefinition>();
  const [files, setFiles] = useState<string[]>([]);
  const [settings, setSettings] = useState<AppSettings>(defaultSettings);
  const [settingsReady, setSettingsReady] = useState(false);
  const [queueOpen, setQueueOpen] = useState(false);
  const [recentCount, setRecentCount] = useState(0);
  const [historyRefresh, setHistoryRefresh] = useState(0);
  const [toolStatus, setToolStatus] = useState<ToolStatus>();
  const play = useAudio(settings);
  const completed = useCallback((success: boolean) => {
    play(success ? "success" : "error");
    if (success) { setRecentCount((n) => n + 1); setHistoryRefresh((n) => n + 1); }
  }, [play]);
  const queue = useQueue(settings, completed);

  useEffect(() => {
    Promise.all([loadSettings().catch(() => defaultSettings), detectTools().catch(() => undefined), getHistory().catch(() => [])])
      .then(([saved, tools, history]) => { setSettings(saved); setToolStatus(tools); setRecentCount(history.length); setSettingsReady(true); });
  }, []);
  useEffect(() => {
    if (!settingsReady || !("__TAURI_INTERNALS__" in window)) return;
    const id = window.setTimeout(() => void saveSettings(settings), 250);
    return () => window.clearTimeout(id);
  }, [settings, settingsReady]);
  useEffect(() => {
    if (!("__TAURI_INTERNALS__" in window)) return;
    let unlisten: (() => void) | undefined;
    getCurrentWebview().onDragDropEvent((event) => {
      if (event.payload.type === "drop") {
        const paths = event.payload.paths; setFiles(paths); play("drop");
        if (!selectedTool) { const category = categoryForPath(paths[0]); if (category) setActive(category); }
      }
    }).then((fn) => { unlisten = fn; }).catch(() => undefined);
    return () => unlisten?.();
  }, [play, selectedTool]);
  useEffect(() => {
    document.documentElement.dataset.theme = settings.theme;
    document.documentElement.dataset.motion = settings.reducedMotion ? "reduced" : "full";
    document.documentElement.style.fontSize = `${settings.uiScale * 16}px`;
  }, [settings.theme, settings.reducedMotion, settings.uiScale]);

  const navigate = (id: NavId) => { play("click"); setActive(id); setSelectedTool(undefined); if (id === "home") setFiles([]); };
  const chooseTool = (tool: ToolDefinition) => { play("click"); setSelectedTool(tool); };
  const enqueue = async (spec: Parameters<typeof queue.enqueue>[0]) => { play("start"); await queue.enqueue(spec); setQueueOpen(true); };
  const categoryActive = ["video", "image", "audio", "subtitle", "design", "web"].includes(active);

  return <div className="app-shell">
    <Sidebar active={active} onNavigate={navigate} />
    <main className="content-shell">
      {selectedTool ? <ToolWorkspace tool={selectedTool} files={files} onFiles={setFiles} settings={settings} enqueue={enqueue} onBack={() => setSelectedTool(undefined)} />
        : active === "home" ? <HomePage files={files} onFiles={(paths) => { setFiles(paths); const category = categoryForPath(paths[0]); if (category) setActive(category); }} onNavigate={navigate} recentCount={recentCount} />
        : categoryActive ? <CategoryPage category={active} onTool={chooseTool} />
        : active === "recent" ? <RecentPage refreshKey={historyRefresh} onCount={setRecentCount} onRunAgain={(item) => { const tool = toolById(item.action); if (tool) { setActive(tool.category); setSelectedTool(tool); setFiles(item.inputPath.split(" | ")); } }} />
        : active === "settings" ? <SettingsPage settings={settings} onChange={setSettings} toolStatus={toolStatus} />
        : <AboutPage status={toolStatus} />}
    </main>
    <QueueDrawer jobs={queue.jobs} open={queueOpen} onToggle={() => setQueueOpen((value) => !value)} onCancel={queue.cancel} onRetry={queue.retry} onClear={queue.clearCompleted} />
  </div>;
}

export default App;
