import { useEffect, useMemo, useRef, useState } from "react";
import { openPath } from "@tauri-apps/plugin-opener";
import type { AppSettings, NavId, QueueJob } from "../types";
import { toolById } from "../data/tools";
import {
  contextHelp,
  helpText,
  optionHelp,
  type PixieHelpDetail,
  type PixieHelpPriority,
  toolHelp,
} from "../data/pixieHelp";
import { t, toolTitle } from "../i18n";

type LegacyState = "idle" | "hello" | "drag-file" | "thinking" | "processing" | "success" | "error" | "video" | "image" | "audio" | "pdf" | "pptx" | "html" | "ocr" | "subtitle" | "download" | "workflow" | "sleep" | "music-analysis" | "media-analysis" | "draft-ready" | "gpu" | "exporting";
type Message = { priority: PixieHelpPriority; text: string; label: string; image: string };
const rank: Record<PixieHelpPriority, number> = { error: 6, processing: 5, success: 4, context: 3, tool: 2, idle: 1 };

function imageForAction(action: string) {
  if (action.includes("ocr")) return "ocr";
  if (action.includes("pptx")) return "pptx";
  if (action.includes("html")) return "html";
  if (action.startsWith("pdf.")) return "pdf";
  if (action.startsWith("video.")) return "video";
  if (action.startsWith("image.")) return "image";
  if (action.startsWith("audio.")) return "audio";
  if (action.startsWith("subtitle.")) return "subtitle";
  if (action.startsWith("download.")) return "download";
  if (action.startsWith("workflow.")) return "workflow";
  return "thinking";
}

function legacyPriority(state: LegacyState): PixieHelpPriority {
  if (state === "error") return "error";
  if (["processing", "music-analysis", "media-analysis", "gpu", "exporting", "thinking"].includes(state)) return "processing";
  if (state === "success") return "success";
  return "context";
}

export function Assistant({ active: _active, activeToolId, files, jobs, settings, onSettings, onNavigate }: { active: NavId; activeToolId?: string; files: string[]; jobs: QueueJob[]; settings: AppSettings; onSettings: (settings: AppSettings) => void; onNavigate: (id: NavId) => void }) {
  const [hello, setHello] = useState(true);
  const [sleeping, setSleeping] = useState(false);
  const [eventHelp, setEventHelp] = useState<(PixieHelpDetail & { legacy?: LegacyState })>();
  const [jobFeedback, setJobFeedback] = useState<"success" | "error">();
  const [menu, setMenu] = useState(false);
  const previousJobs = useRef("");
  const eventTimer = useRef<number>(undefined);
  const jobTimer = useRef<number>(undefined);

  useEffect(() => {
    const timer = window.setTimeout(() => setHello(false), 4200);
    return () => window.clearTimeout(timer);
  }, []);
  useEffect(() => {
    const signature = jobs.map((job) => `${job.id}:${job.status}`).join("|");
    if (previousJobs.current && signature !== previousJobs.current) {
      const latest = [...jobs].reverse().find((job) => job.status === "done" || job.status === "error");
      if (latest) {
        window.clearTimeout(jobTimer.current);
        setJobFeedback(latest.status === "done" ? "success" : "error");
        jobTimer.current = window.setTimeout(() => setJobFeedback(undefined), latest.status === "error" ? 8000 : 5600);
      }
    }
    previousJobs.current = signature;
  }, [jobs]);
  useEffect(() => {
    let timer = window.setTimeout(() => setSleeping(true), 90000);
    const wake = () => {
      setSleeping(false);
      window.clearTimeout(timer);
      timer = window.setTimeout(() => setSleeping(true), 90000);
    };
    addEventListener("pointerdown", wake);
    addEventListener("keydown", wake);
    return () => {
      window.clearTimeout(timer);
      removeEventListener("pointerdown", wake);
      removeEventListener("keydown", wake);
    };
  }, []);
  useEffect(() => {
    const show = (detail: PixieHelpDetail & { legacy?: LegacyState }) => {
      window.clearTimeout(eventTimer.current);
      setEventHelp(detail);
      eventTimer.current = window.setTimeout(() => setEventHelp(undefined), detail.duration || 7000);
    };
    const updateHelp = (event: Event) => show((event as CustomEvent<PixieHelpDetail>).detail);
    const updateLegacy = (event: Event) => {
      const legacy = (event as CustomEvent<LegacyState>).detail;
      if (legacy === "draft-ready") {
        show({ contextId: "montage-ready", priority: "context", duration: 9000, label: "AUTO EDIT READY", image: "workflow" });
      } else {
        show({ legacy, priority: legacyPriority(legacy), duration: legacy === "error" ? 8000 : 5200 });
      }
    };
    addEventListener("pixie-help", updateHelp);
    addEventListener("pixie-state", updateLegacy);
    return () => {
      window.clearTimeout(eventTimer.current);
      removeEventListener("pixie-help", updateHelp);
      removeEventListener("pixie-state", updateLegacy);
    };
  }, []);

  const message = useMemo(() => {
    const candidates: Message[] = [];
    const running = [...jobs].reverse().find((job) => job.status === "processing");
    if (jobFeedback) candidates.push({ priority: jobFeedback, text: t(settings.language, `pixie.${jobFeedback}`), label: jobFeedback.toUpperCase(), image: jobFeedback });
    if (running) candidates.push({
      priority: "processing",
      text: running.action === "video.photo_video" ? t(settings.language, "pixie.exporting") : t(settings.language, "pixie.processing"),
      label: running.action.replace(".", " · ").replace(/_/g, " ").toUpperCase(),
      image: running.action === "video.photo_video" ? "download" : imageForAction(running.action),
    });
    if (eventHelp) {
      const source = eventHelp.message || (eventHelp.toolId ? toolHelp[eventHelp.toolId] : undefined) || (eventHelp.optionId ? optionHelp[eventHelp.optionId] : undefined) || (eventHelp.contextId ? contextHelp[eventHelp.contextId] : undefined);
      const legacy = eventHelp.legacy;
      candidates.push({
        priority: eventHelp.priority || "context",
        text: source ? helpText(settings.language, source) : legacy ? t(settings.language, `pixie.${legacy}`) : "PIXIE",
        label: eventHelp.label || eventHelp.optionId?.replace(/-/g, " ").toUpperCase() || eventHelp.contextId?.replace(/-/g, " ").toUpperCase() || legacy?.replace(/-/g, " ").toUpperCase() || "HELP",
        image: eventHelp.image || (eventHelp.toolId ? imageForAction(eventHelp.toolId) : legacy === "music-analysis" ? "audio" : legacy === "media-analysis" ? "thinking" : legacy === "exporting" ? "download" : legacy || "thinking"),
      });
    }
    if (activeToolId && toolHelp[activeToolId]) {
      const definition = toolById(activeToolId);
      candidates.push({
        priority: "tool",
        text: helpText(settings.language, toolHelp[activeToolId]),
        label: definition ? toolTitle(settings.language, definition.id, definition.title) : activeToolId,
        image: imageForAction(activeToolId),
      });
    }
    if (!activeToolId) {
      const idleState = hello ? "hello" : sleeping ? "sleep" : files.length ? "drag-file" : "idle";
      candidates.push({ priority: "idle", text: t(settings.language, `pixie.${idleState}`), label: idleState.toUpperCase(), image: idleState });
    }
    return candidates.sort((a, b) => rank[b.priority] - rank[a.priority])[0];
  }, [activeToolId, eventHelp, files.length, hello, jobFeedback, jobs, settings.language, sleeping]);

  if (!settings.assistantEnabled || settings.assistantDisplay === "hidden") return null;
  const collapsed = settings.assistantDisplay === "collapsed";
  const animate = settings.assistantAnimations && settings.animations && !settings.reducedMotion;
  const patchDisplay = (assistantDisplay: AppSettings["assistantDisplay"]) => onSettings({ ...settings, assistantDisplay });
  return <aside className={`pixie-assistant ${collapsed ? "collapsed" : "docked"} ${animate ? "animated" : "still"}`} data-pixie-state={message.image} aria-label={`PIXIE: ${message.label}`}>
    {!collapsed && <div className="pixie-square" onClick={() => setMenu((value) => !value)}><img src="/assistant/pixie-fullbody.png" alt={`Full-body PIXIE · ${message.label}`} /><span className={`pixie-state-glyph state-${message.image}`} aria-hidden="true"/><span className={`status-badge ${message.priority === "error" ? "bad" : ""}`}>{message.priority === "error" ? t(settings.language, "common.failed") : message.priority === "processing" ? t(settings.language, "common.processing") : message.priority === "success" ? t(settings.language, "common.complete") : t(settings.language, "common.ready")}</span><div className="pixie-controls"><button onClick={(event) => { event.stopPropagation(); patchDisplay("collapsed"); }}>−</button><button onClick={(event) => { event.stopPropagation(); patchDisplay("hidden"); }}>×</button></div></div>}
    {!collapsed && <div className="pixie-bubble"><header><strong>PIXIE</strong><span>{message.label}</span></header><p>{message.text}</p><small>{t(settings.language, "pixie.local")}</small></div>}
    {collapsed && <button className="pixie-mini" onClick={() => patchDisplay("docked")}><img src="/assistant/pixie-minimized.png" alt="PIXIE" /><span>+</span></button>}
    {menu && !collapsed && <div className="pixie-menu"><button onClick={() => settings.outputFolder && openPath(settings.outputFolder)}>{t(settings.language, "pixie.openOutput")}</button><button onClick={() => onNavigate("recent")}>{t(settings.language, "pixie.recent")}</button><button onClick={() => patchDisplay("hidden")}>{t(settings.language, "pixie.hide")}</button></div>}
  </aside>;
}
