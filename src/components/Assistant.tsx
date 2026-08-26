import { useEffect, useRef, useState } from "react";
import { openPath } from "@tauri-apps/plugin-opener";
import type { AppSettings, NavId, QueueJob } from "../types";
import { t } from "../i18n";

type PixieState = "idle"|"hello"|"drag-file"|"thinking"|"processing"|"success"|"error"|"video"|"image"|"audio"|"pdf"|"pptx"|"html"|"ocr"|"subtitle"|"download"|"workflow"|"sleep"|"music-analysis"|"media-analysis"|"draft-ready"|"gpu"|"exporting";
function actionState(action: string): PixieState {
  if (action.includes("ocr")) return "ocr"; if (action.includes("pptx")) return "pptx"; if (action.includes("html")) return "html";
  if (action.startsWith("pdf.")) return "pdf"; if (action.startsWith("video.")) return "video"; if (action.startsWith("image.")) return "image";
  if (action.startsWith("audio.")) return "audio"; if (action.startsWith("subtitle.")) return "subtitle"; if (action.startsWith("download.")) return "download"; if (action.startsWith("workflow.")) return "workflow"; return "processing";
}
function contextualState(active: NavId, files: string[], jobs: QueueJob[]): PixieState {
  const running = [...jobs].reverse().find((job) => job.status === "processing"); if (running?.action === "video.photo_video") return "exporting"; if (running?.action.startsWith("video.") && running.options.hardwareEncoder !== "cpu") return "gpu"; if (running) return actionState(running.action);
  if (active === "document") return "pdf"; if (["video","image","audio","subtitle","download","workflow"].includes(active)) return active as PixieState;
  if (active === "web") return "thinking"; if (files.length) return "drag-file"; return "idle";
}

export function Assistant({ active, files, jobs, settings, onSettings, onNavigate }: { active: NavId; files: string[]; jobs: QueueJob[]; settings: AppSettings; onSettings: (settings: AppSettings) => void; onNavigate: (id: NavId) => void }) {
  const [hello, setHello] = useState(true); const [sleeping, setSleeping] = useState(false); const [feedback, setFeedback] = useState<PixieState>(); const [menu, setMenu] = useState(false); const previous = useRef("");
  useEffect(() => { const timer = window.setTimeout(() => setHello(false), 4200); return () => clearTimeout(timer); }, []);
  useEffect(() => { const signature = jobs.map((job) => `${job.id}:${job.status}`).join("|"); if (previous.current && signature !== previous.current) { const latest = [...jobs].reverse().find((job) => job.status === "done" || job.status === "error"); if (latest) { setFeedback(latest.status === "done" ? "success" : "error"); const timer = window.setTimeout(() => setFeedback(undefined), 5200); previous.current = signature; return () => clearTimeout(timer); } } previous.current = signature; }, [jobs]);
  useEffect(() => { let timer = window.setTimeout(() => setSleeping(true), 90000); const wake = () => { setSleeping(false); clearTimeout(timer); timer = window.setTimeout(() => setSleeping(true),90000); }; addEventListener("pointerdown",wake); addEventListener("keydown",wake); return () => { clearTimeout(timer); removeEventListener("pointerdown",wake); removeEventListener("keydown",wake); }; }, []);
  useEffect(() => { const update = (event: Event) => { const state = (event as CustomEvent<PixieState>).detail; setFeedback(state); window.setTimeout(() => setFeedback(undefined), 4200); }; addEventListener("pixie-state", update); return () => removeEventListener("pixie-state", update); }, []);
  if (!settings.assistantEnabled || settings.assistantDisplay === "hidden") return null;
  const collapsed = settings.assistantDisplay === "collapsed"; const state = hello ? "hello" : feedback || (sleeping && !jobs.some((job) => job.status === "processing") ? "sleep" : contextualState(active,files,jobs)); const animate = settings.assistantAnimations && settings.animations && !settings.reducedMotion;
  const patchDisplay = (assistantDisplay: AppSettings["assistantDisplay"]) => onSettings({ ...settings, assistantDisplay });
  const stateImage: Partial<Record<PixieState,string>> = {"music-analysis":"audio","media-analysis":"thinking","draft-ready":"workflow",gpu:"processing",exporting:"download"}; const imageState=stateImage[state]||state;
  return <aside className={`pixie-assistant ${collapsed ? "collapsed" : "docked"} ${animate ? "animated" : "still"}`} aria-label={`PIXIE: ${state}`}>
    {!collapsed && <div className="pixie-square" onClick={() => setMenu((value) => !value)}><img src={`/assistant/pixie-${imageState}.png`} alt={`PIXIE ${state}`} /><span className={`status-badge ${feedback === "error" ? "bad" : ""}`}>{feedback === "error" ? t(settings.language,"common.failed") : jobs.some((job) => job.status === "processing") ? t(settings.language,"common.processing") : feedback === "success" ? t(settings.language,"common.complete") : t(settings.language,"common.ready")}</span><div className="pixie-controls"><button onClick={(event) => { event.stopPropagation(); patchDisplay("collapsed"); }}>−</button><button onClick={(event) => { event.stopPropagation(); patchDisplay("hidden"); }}>×</button></div></div>}
    {!collapsed && <div className="pixie-bubble"><header><strong>PIXIE</strong><span>{state.replace("-"," ").toUpperCase()}</span></header><p>{t(settings.language,`pixie.${state}`)}</p><small>{t(settings.language,"pixie.local")}</small></div>}
    {collapsed && <button className="pixie-mini" onClick={() => patchDisplay("docked")}><img src="/assistant/pixie-minimized.png" alt="PIXIE" /><span>+</span></button>}
    {menu && !collapsed && <div className="pixie-menu"><button onClick={() => settings.outputFolder && openPath(settings.outputFolder)}>{t(settings.language,"pixie.openOutput")}</button><button onClick={() => onNavigate("recent")}>{t(settings.language,"pixie.recent")}</button><button onClick={() => patchDisplay("hidden")}>{t(settings.language,"pixie.hide")}</button></div>}
  </aside>;
}
