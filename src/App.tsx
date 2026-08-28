import { useCallback, useEffect, useState } from "react";
import { getCurrentWebview } from "@tauri-apps/api/webview";
import "./App.css";
import { Sidebar } from "./components/Sidebar";
import { QueueDrawer } from "./components/QueueDrawer";
import { ToolWorkspace } from "./components/ToolWorkspace";
import { PdfWorkspace } from "./components/PdfWorkspace";
import { Assistant } from "./components/Assistant";
import { CreatorWorkspace } from "./components/CreatorWorkspace";
import { WorkflowWorkspace } from "./components/WorkflowWorkspace";
import { UniversalConverter } from "./components/UniversalConverter";
import { EditStudioWorkspace } from "./components/EditStudioWorkspace";
import { HomePage } from "./pages/HomePage";
import { CategoryPage } from "./pages/CategoryPage";
import { RecentPage } from "./pages/RecentPage";
import { SettingsPage } from "./pages/SettingsPage";
import { AboutPage } from "./pages/AboutPage";
import { DownloadPage } from "./pages/DownloadPage";
import { categoryForPath, toolById } from "./data/tools";
import {
  detectTools,
  getHistory,
  loadSettings,
  saveSettings,
} from "./services/bridge";
import {
  defaultSettings,
  type AppSettings,
  type HistoryItem,
  type NavId,
  type ToolDefinition,
  type ToolStatus,
} from "./types";
import { normalizeLocale } from "./i18n";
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
  const [recent, setRecent] = useState<HistoryItem[]>([]);
  const [sidebarCollapsed, setSidebarCollapsed] = useState(false);
  const [historyRefresh, setHistoryRefresh] = useState(0);
  const [toolStatus, setToolStatus] = useState<ToolStatus>();
  const play = useAudio(settings);
  const completed = useCallback(
    (success: boolean) => {
      play(success ? "success" : "error");
      if (success) {
        setRecentCount((n) => n + 1);
        setHistoryRefresh((n) => n + 1);
      }
    },
    [play],
  );
  const queue = useQueue(settings, completed, toolStatus);
  const refreshHardware = useCallback(async () => {
    const status = await detectTools(true);
    setToolStatus(status);
  }, []);

  useEffect(() => {
    Promise.all([
      loadSettings().catch(() => defaultSettings),
      detectTools().catch(() => undefined),
      getHistory().catch(() => []),
    ]).then(([saved, tools, history]) => {
      setSettings({
        ...defaultSettings,
        ...saved,
        language: normalizeLocale(saved.language),
      });
      setToolStatus(tools);
      setRecentCount(history.length);
      setRecent(history);
      setSettingsReady(true);
    });
  }, []);
  useEffect(() => {
    if (!queue.jobs.some((job) => job.status === "processing")) return;
    const id = window.setInterval(() => {
      void detectTools().then(setToolStatus).catch(() => undefined);
    }, 1800);
    return () => window.clearInterval(id);
  }, [queue.jobs]);
  useEffect(() => {
    if (!settingsReady || !("__TAURI_INTERNALS__" in window)) return;
    const id = window.setTimeout(() => void saveSettings(settings), 250);
    return () => window.clearTimeout(id);
  }, [settings, settingsReady]);
  useEffect(() => {
    if (!("__TAURI_INTERNALS__" in window)) return;
    let unlisten: (() => void) | undefined;
    getCurrentWebview()
      .onDragDropEvent((event) => {
        if (event.payload.type === "drop") {
          const paths = event.payload.paths;
          setFiles(paths);
          play("drop");
          if (!selectedTool) {
            const category = categoryForPath(paths[0]);
            if (category) setActive(category);
          }
        }
      })
      .then((fn) => {
        unlisten = fn;
      })
      .catch(() => undefined);
    return () => unlisten?.();
  }, [play, selectedTool]);
  useEffect(() => {
    document.documentElement.dataset.theme = settings.theme;
    document.documentElement.dataset.motion = settings.reducedMotion
      ? "reduced"
      : "full";
    document.documentElement.style.fontSize = `${settings.uiScale * settings.fontSize * 16}px`;
    document.documentElement.dataset.animations = settings.animations
      ? "on"
      : "off";
  }, [
    settings.theme,
    settings.reducedMotion,
    settings.uiScale,
    settings.fontSize,
    settings.animations,
  ]);
  useEffect(() => {
    document
      .querySelector("main.content")
      ?.scrollTo({ top: 0, behavior: "instant" });
  }, [active, selectedTool]);

  const navigate = (id: NavId) => {
    play("click");
    setActive(id);
    setSelectedTool(undefined);
    if (id === "home") setFiles([]);
  };
  const chooseTool = (tool: ToolDefinition) => {
    play("click");
    setSelectedTool(tool);
  };
  const chooseQuickTool = (id: string) => {
    if (["media.convert", "video.convert", "video.extract_audio", "video.extract_frames", "image.convert", "image.webp_avif", "audio.convert", "audio.extract"].includes(id)) {
      navigate("convert");
      return;
    }
    if (["video.edit_studio", "video.photo_video"].includes(id)) {
      navigate("edit");
      return;
    }
    const tool = toolById(id);
    if (!tool) return;
    if (tool.category === "download") {
      navigate("download");
      return;
    }
    setActive(tool.category);
    chooseTool(tool);
  };
  const enqueue = async (spec: Parameters<typeof queue.enqueue>[0]) => {
    play("start");
    await queue.enqueue(spec);
    setQueueOpen(true);
  };
  const categoryActive = [
    "video",
    "image",
    "audio",
    "document",
    "subtitle",
    "design",
    "web",
    "workflow",
  ].includes(active);
  const creatorIds = [
    "video.quick_edit",
    "video.photo_video",
    "image.privacy_clean",
    "image.duplicates",
    "document.pdf_to_pptx",
    "document.html_to_pdf",
    "document.html_to_pptx",
    "document.html_to_image",
    "document.markdown",
    "document.ocr",
    "subtitle.qc",
    "subtitle.fps",
    "subtitle.reflow",
    "subtitle.burn",
  ];

  return (
    <div
      className={`app-shell ${sidebarCollapsed ? "sidebar-is-collapsed" : ""}`}
      data-recent-count={recentCount}
    >
      <Sidebar
        active={active}
        language={settings.language}
        collapsed={sidebarCollapsed}
        onToggle={() => setSidebarCollapsed((value) => !value)}
        onNavigate={navigate}
      />
      <main className="content-shell">
        {selectedTool ? (
          selectedTool.id.startsWith("pdf.") ? (
            <PdfWorkspace
              tool={selectedTool}
              files={files}
              onFiles={setFiles}
              settings={settings}
              enqueue={enqueue}
              onBack={() => setSelectedTool(undefined)}
            />
          ) : selectedTool.id.startsWith("workflow.") ? (
            <WorkflowWorkspace
              tool={selectedTool}
              files={files}
              onFiles={setFiles}
              settings={settings}
              enqueue={enqueue}
              onBack={() => setSelectedTool(undefined)}
            />
          ) : creatorIds.includes(selectedTool.id) ? (
            <CreatorWorkspace
              tool={selectedTool}
              files={files}
              onFiles={setFiles}
              settings={settings}
              enqueue={enqueue}
              onBack={() => setSelectedTool(undefined)}
            />
          ) : (
            <ToolWorkspace
              tool={selectedTool}
              files={files}
              onFiles={setFiles}
              settings={settings}
              enqueue={enqueue}
              onBack={() => setSelectedTool(undefined)}
            />
          )
        ) : active === "home" ? (
          <HomePage
            files={files}
            language={settings.language}
            recent={recent}
            onFiles={(paths) => {
              setFiles(paths);
              const category = categoryForPath(paths[0]);
              if (category) setActive(category);
            }}
            onNavigate={navigate}
            onQuickTool={chooseQuickTool}
          />
        ) : active === "convert" ? (
          <UniversalConverter
            files={files}
            onFiles={setFiles}
            settings={settings}
            enqueue={enqueue}
            toolStatus={toolStatus}
          />
        ) : active === "edit" ? (
          <EditStudioWorkspace
            tool={toolById("video.edit_studio")!}
            files={files}
            onFiles={setFiles}
            settings={settings}
            enqueue={enqueue}
          />
        ) : active === "download" ? (
          <DownloadPage
            settings={settings}
            onSettings={setSettings}
            enqueue={enqueue}
          />
        ) : categoryActive ? (
          <CategoryPage
            category={active}
            language={settings.language}
            onTool={chooseTool}
          />
        ) : active === "recent" ? (
          <RecentPage
            language={settings.language}
            refreshKey={historyRefresh}
            onCount={setRecentCount}
            onItems={setRecent}
            onRunAgain={(item) => {
              const tool = toolById(item.action);
              if (tool) {
                if (["video.convert", "video.extract_audio", "video.extract_frames", "image.convert", "image.webp_avif", "audio.convert", "audio.extract", "media.convert"].includes(tool.id)) {
                  setActive("convert");
                  setSelectedTool(undefined);
                } else if (["video.photo_video", "video.edit_studio"].includes(tool.id)) {
                  setActive("edit");
                  setSelectedTool(undefined);
                } else {
                  setActive(tool.category);
                  setSelectedTool(tool);
                }
                setFiles(item.inputPath.split(" | "));
              }
            }}
          />
        ) : active === "settings" ? (
          <SettingsPage
            settings={settings}
            onChange={setSettings}
            toolStatus={toolStatus}
            onRefreshHardware={refreshHardware}
          />
        ) : (
          <AboutPage status={toolStatus} language={settings.language} />
        )}
      </main>
      <QueueDrawer
        jobs={queue.jobs}
        open={queueOpen}
        onToggle={() => setQueueOpen((value) => !value)}
        onCancel={queue.cancel}
        onRetry={queue.retry}
        onClear={queue.clearCompleted}
        language={settings.language}
      />
      <Assistant
        active={active}
        activeToolId={selectedTool?.id || (active === "download" ? "download.media" : active === "convert" ? "media.convert" : active === "edit" ? "video.edit_studio" : undefined)}
        files={files}
        jobs={queue.jobs}
        settings={settings}
        onSettings={setSettings}
        onNavigate={navigate}
      />
    </div>
  );
}

export default App;
