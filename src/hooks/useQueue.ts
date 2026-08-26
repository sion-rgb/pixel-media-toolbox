import { useCallback, useEffect, useRef, useState } from "react";
import { listen } from "@tauri-apps/api/event";
import { addHistory, cancelJob, runJob, suggestNamedOutput, suggestOutput } from "../services/bridge";
import type { AppSettings, QueueJob } from "../types";
import { extensionOf } from "../utils/format";

export interface EnqueueSpec { action: string; title: string; inputs: string[]; options: Record<string, unknown>; suffix: string; extension?: string; group?: boolean; outputTitle?: string; explicitOutput?: string; }

export function updateJob(jobs: QueueJob[], id: string, patch: Partial<QueueJob>): QueueJob[] { return jobs.map((job) => job.id === id ? { ...job, ...patch } : job); }

export function useQueue(settings: AppSettings, onComplete: (success: boolean) => void) {
  const [jobs, setJobs] = useState<QueueJob[]>([]); const jobsRef = useRef(jobs); const running = useRef(false);
  useEffect(() => { jobsRef.current = jobs; }, [jobs]);
  useEffect(() => {
    if (!("__TAURI_INTERNALS__" in window)) return;
    let cleanup: (() => void) | undefined;
    listen<{ jobId: string; percent: number; etaSeconds?: number; phase?: string; downloadedBytes?: number; totalBytes?: number; speedBytes?: number; indeterminate?: boolean }>("job-progress", ({ payload }) => {
      setJobs((current) => updateJob(current, payload.jobId, { progress: payload.percent, etaSeconds: payload.etaSeconds, phase: payload.phase, downloadedBytes: payload.downloadedBytes, totalBytes: payload.totalBytes, speedBytes: payload.speedBytes, indeterminate: payload.indeterminate }));
    }).then((unlisten) => { cleanup = unlisten; }).catch(() => undefined);
    return () => cleanup?.();
  }, []);

  const enqueue = useCallback(async (spec: EnqueueSpec) => {
    const batches = spec.group ? [spec.inputs] : spec.inputs.map((input) => [input]); const additions: QueueJob[] = [];
    for (const inputs of batches) {
      const input = inputs[0]; const extension = spec.extension || extensionOf(input) || "bin";
      const output = spec.explicitOutput || (spec.outputTitle ? await suggestNamedOutput(spec.outputTitle, spec.suffix, extension, settings.outputFolder) : await suggestOutput(input, spec.suffix, extension, settings.outputFolder));
      additions.push({ id: crypto.randomUUID(), action: spec.action, title: spec.title, inputs, output, options: { ...spec.options, ffmpegPath: settings.ffmpegPath, ffprobePath: settings.ffprobePath, exiftoolPath: settings.exiftoolPath, ytDlpPath: settings.ytDlpPath, qpdfPath: settings.qpdfPath, pdfiumPath: settings.pdfiumPath, hardwareEncoder: settings.hardwareAcceleration }, status: "waiting", progress: 0 });
    }
    setJobs((current) => [...current, ...additions]);
    return additions;
  }, [settings]);

  const executeNext = useCallback(async () => {
    if (running.current) return; const next = jobsRef.current.find((job) => job.status === "waiting"); if (!next) return;
    running.current = true; setJobs((current) => updateJob(current, next.id, { status: "processing", progress: 0, error: undefined }));
    try {
      const result = await runJob({ jobId: next.id, action: next.action, inputs: next.inputs, output: next.output, options: next.options });
      setJobs((current) => updateJob(current, next.id, { status: "done", progress: 100, result }));
      await addHistory({ id: 0, inputPath: next.inputs.join(" | "), action: next.action, outputPath: result.output, createdAt: "", status: "done", durationMs: result.durationMs, originalBytes: result.originalBytes, resultBytes: result.resultBytes, settingsJson: JSON.stringify(next.options) });
      onComplete(true);
    } catch (error) {
      const message = String(error); const cancelled = message.toLowerCase().includes("cancelled");
      setJobs((current) => updateJob(current, next.id, { status: cancelled ? "cancelled" : "error", error: cancelled ? undefined : message }));
      if (!cancelled) onComplete(false);
    } finally { running.current = false; window.setTimeout(() => void executeNext(), 50); }
  }, [onComplete]);

  useEffect(() => { void executeNext(); }, [jobs, executeNext]);
  const cancel = useCallback(async (id: string) => {
    const job = jobsRef.current.find((item) => item.id === id); if (!job) return;
    if (job.status === "processing") await cancelJob(id);
    else setJobs((current) => updateJob(current, id, { status: "cancelled" }));
  }, []);
  const retry = useCallback((id: string) => setJobs((current) => updateJob(current, id, { status: "waiting", progress: 0, error: undefined, result: undefined })), []);
  const clearCompleted = useCallback(() => setJobs((current) => current.filter((job) => !["done", "cancelled"].includes(job.status))), []);
  return { jobs, enqueue, cancel, retry, clearCompleted };
}
