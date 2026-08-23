import { useEffect, useMemo, useRef, useState } from "react";
import type { AppSettings, NavId, QueueJob } from "../types";

type PixieState = "idle" | "hello" | "thinking" | "processing" | "success" | "error" | "drag-file" | "download" | "pdf" | "sleep";

const messages: Record<PixieState, string[]> = {
  idle: ["Ready when you are. Drop a file or choose a tool.", "Your originals stay untouched. I like that rule.", "All quiet in the pixel workshop."],
  hello: ["Hi, I’m PIXIE. I’ll keep an eye on your local jobs."],
  thinking: ["Checking the details before anything starts…", "One moment — reading the source safely."],
  processing: ["Crunching pixels locally. The queue has the real progress.", "Working through this one step at a time."],
  success: ["Done! Your new file is ready.", "Success. The original is still exactly where you left it."],
  error: ["That job needs attention. Open DETAILS for the exact cause.", "Something stopped safely — the queue has a useful error message."],
  "drag-file": ["File received. Choose a tool when you’re ready.", "Nice drop. I’ll leave the important choices to you."],
  download: ["Public links only — choose exactly which item to save.", "I won’t help bypass DRM, logins, or private access."],
  pdf: ["PDF mode ready. Thumbnails load only as you need them.", "Known password? I can open it. Password cracking? Never."],
  sleep: ["Zzz… move the mouse when the next job arrives."],
};

function contextualState(active: NavId, files: string[], jobs: QueueJob[]): PixieState {
  const running = [...jobs].reverse().find((job) => job.status === "processing");
  if (running?.action.startsWith("download.")) return "download";
  if (running?.action.startsWith("pdf.")) return "pdf";
  if (running) return "processing";
  if (active === "download") return "download";
  if (active === "pdf") return "pdf";
  if (active === "web") return "thinking";
  if (files.length) return "drag-file";
  return "idle";
}

export function Assistant({ active, files, jobs, settings, onSettings }: { active: NavId; files: string[]; jobs: QueueJob[]; settings: AppSettings; onSettings: (settings: AppSettings) => void }) {
  const [collapsed, setCollapsed] = useState(false); const [hello, setHello] = useState(true); const [sleeping, setSleeping] = useState(false);
  const [feedback, setFeedback] = useState<PixieState>(); const [messageIndex, setMessageIndex] = useState(0); const previous = useRef("");
  useEffect(() => { const timer = window.setTimeout(() => setHello(false), 5500); return () => window.clearTimeout(timer); }, []);
  useEffect(() => {
    const signature = jobs.map((job) => `${job.id}:${job.status}`).join("|");
    if (previous.current && signature !== previous.current) {
      const latest = [...jobs].reverse().find((job) => job.status === "done" || job.status === "error");
      if (latest) { setFeedback(latest.status === "done" ? "success" : "error"); const timer = window.setTimeout(() => setFeedback(undefined), 6500); previous.current = signature; return () => window.clearTimeout(timer); }
    }
    previous.current = signature;
  }, [jobs]);
  useEffect(() => {
    let timer = window.setTimeout(() => setSleeping(true), 90_000);
    const wake = () => { setSleeping(false); window.clearTimeout(timer); timer = window.setTimeout(() => setSleeping(true), 90_000); };
    window.addEventListener("pointerdown", wake); window.addEventListener("keydown", wake);
    return () => { window.clearTimeout(timer); window.removeEventListener("pointerdown", wake); window.removeEventListener("keydown", wake); };
  }, []);
  const state = hello ? "hello" : feedback || (sleeping && !jobs.some((job) => job.status === "processing") ? "sleep" : contextualState(active, files, jobs));
  const copy = useMemo(() => messages[state][messageIndex % messages[state].length], [state, messageIndex]);
  if (!settings.assistantEnabled) return null;
  const animate = settings.assistantAnimations && !settings.reducedMotion;
  return <aside className={`pixie-assistant ${collapsed ? "collapsed" : ""} ${animate ? "animated" : "still"}`} aria-label={`PIXIE assistant: ${state}`}>
    {!collapsed && <div className="pixie-bubble" onClick={() => setMessageIndex((index) => index + 1)}><header><strong>PIXIE</strong><span>{state.replace("-", " ").toUpperCase()}</span></header><p>{copy}</p><small>FIXED LOCAL MESSAGES · NO AI CHAT</small></div>}
    <div className="pixie-character"><img src={`/assistant/pixie-${state}.png`} alt={`PIXIE is ${state.replace("-", " ")}`} /><div className="pixie-controls"><button aria-label={collapsed ? "Expand PIXIE" : "Collapse PIXIE"} onClick={() => setCollapsed((value) => !value)}>{collapsed ? "+" : "−"}</button><button aria-label="Hide PIXIE" onClick={() => onSettings({ ...settings, assistantEnabled: false })}>×</button></div></div>
  </aside>;
}
