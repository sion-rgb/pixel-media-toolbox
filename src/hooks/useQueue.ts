import { useCallback, useEffect, useRef, useState } from "react";
import { listen } from "@tauri-apps/api/event";
import {
  addHistory,
  cancelJob,
  runJob,
  suggestNamedOutput,
  suggestOutput,
} from "../services/bridge";
import type { AppSettings, QueueJob, ToolStatus } from "../types";
import { extensionOf } from "../utils/format";

export interface EnqueueSpec {
  action: string;
  title: string;
  inputs: string[];
  options: Record<string, unknown>;
  suffix: string;
  extension?: string;
  group?: boolean;
  outputTitle?: string;
  explicitOutput?: string;
}

export function updateJob(
  jobs: QueueJob[],
  id: string,
  patch: Partial<QueueJob>,
): QueueJob[] {
  return jobs.map((job) => (job.id === id ? { ...job, ...patch } : job));
}
const isLightImageJob = (job: QueueJob) =>
  job.action.startsWith("image.") ||
  job.action === "design.social_resize" ||
  job.action === "web.image_optimizer";
const isVideoJob = (job: QueueJob) =>
  job.action.startsWith("video.") || job.action === "subtitle.burn";
const jobCodec = (job: QueueJob) => {
  const codec = String(job.options.codec || "h264").toLowerCase();
  return codec === "h265" || codec === "x265" ? "hevc" : codec === "auto" ? "h264" : codec;
};
export const hardwareConcurrencyFor = (job: QueueJob, status?: ToolStatus) => {
  const codec = jobCodec(job);
  const slots = status?.hardwareDevices
    .filter((device) => device.kind === "gpu" && device.status === "ready")
    .filter((device) =>
      device.capabilities.some(
        (capability) => capability.codec === codec && capability.encodeStatus === "ready",
      ),
    )
    .reduce((sum, device) => sum + Math.max(1, device.capacity), 0) || 0;
  return Math.max(1, Math.min(4, slots));
};
const smartImageConcurrency = () => {
  const cores = navigator.hardwareConcurrency || 2;
  const memory =
    (navigator as Navigator & { deviceMemory?: number }).deviceMemory || 4;
  return Math.max(
    1,
    Math.min(4, Math.floor(cores / 4) || 1, Math.floor(memory / 2) || 1),
  );
};

export function useQueue(
  settings: AppSettings,
  onComplete: (success: boolean) => void,
  toolStatus?: ToolStatus,
) {
  const [jobs, setJobs] = useState<QueueJob[]>([]);
  const jobsRef = useRef(jobs);
  const active = useRef(new Set<string>());
  useEffect(() => {
    jobsRef.current = jobs;
  }, [jobs]);
  useEffect(() => {
    if (!("__TAURI_INTERNALS__" in window)) return;
    let cleanup: (() => void) | undefined;
    listen<{
      jobId: string;
      percent: number;
      etaSeconds?: number;
      phase?: string;
      downloadedBytes?: number;
      totalBytes?: number;
      speedBytes?: number;
      indeterminate?: boolean;
    }>("job-progress", ({ payload }) => {
      setJobs((current) =>
        updateJob(current, payload.jobId, {
          progress: payload.percent,
          etaSeconds: payload.etaSeconds,
          phase: payload.phase,
          downloadedBytes: payload.downloadedBytes,
          totalBytes: payload.totalBytes,
          speedBytes: payload.speedBytes,
          indeterminate: payload.indeterminate,
        }),
      );
    })
      .then((unlisten) => {
        cleanup = unlisten;
      })
      .catch(() => undefined);
    return () => cleanup?.();
  }, []);

  const enqueue = useCallback(
    async (spec: EnqueueSpec) => {
      const batches = spec.group
        ? [spec.inputs]
        : spec.inputs.map((input) => [input]);
      const additions: QueueJob[] = [];
      for (const inputs of batches) {
        const input = inputs[0];
        const extension = spec.extension || extensionOf(input) || "bin";
        const output =
          spec.explicitOutput ||
          (spec.outputTitle
            ? await suggestNamedOutput(
                spec.outputTitle,
                spec.suffix,
                extension,
                settings.outputFolder,
              )
            : await suggestOutput(
                input,
                spec.suffix,
                extension,
                settings.outputFolder,
              ));
        additions.push({
          id: crypto.randomUUID(),
          action: spec.action,
          title: spec.title,
          inputs,
          output,
          options: {
            ...spec.options,
            ffmpegPath: settings.ffmpegPath,
            ffprobePath: settings.ffprobePath,
            exiftoolPath: settings.exiftoolPath,
            ytDlpPath: settings.ytDlpPath,
            qpdfPath: settings.qpdfPath,
            pdfiumPath: settings.pdfiumPath,
            hardwareEncoder: settings.hardwareAcceleration,
          },
          status: "waiting",
          progress: 0,
        });
      }
      setJobs((current) => [...current, ...additions]);
      return additions;
    },
    [settings],
  );

  const executeJob = useCallback(
    async (next: QueueJob) => {
      if (active.current.has(next.id)) return;
      active.current.add(next.id);
      setJobs((current) =>
        updateJob(current, next.id, {
          status: "processing",
          progress: 0,
          error: undefined,
        }),
      );
      try {
        const result = await runJob({
          jobId: next.id,
          action: next.action,
          inputs: next.inputs,
          output: next.output,
          options: next.options,
        });
        setJobs((current) =>
          updateJob(current, next.id, {
            status: "done",
            progress: 100,
            result,
          }),
        );
        await addHistory({
          id: 0,
          inputPath: next.inputs.join(" | "),
          action: next.action,
          outputPath: result.output,
          createdAt: "",
          status: "done",
          durationMs: result.durationMs,
          originalBytes: result.originalBytes,
          resultBytes: result.resultBytes,
          settingsJson: JSON.stringify(next.options),
        });
        onComplete(true);
      } catch (error) {
        const message = String(error);
        const cancelled = message.toLowerCase().includes("cancelled");
        setJobs((current) =>
          updateJob(current, next.id, {
            status: cancelled ? "cancelled" : "error",
            error: cancelled ? undefined : message,
          }),
        );
        if (!cancelled) onComplete(false);
      } finally {
        active.current.delete(next.id);
        // The final status update can render before the active marker is removed.
        // Trigger one more scheduler pass so a waiting job cannot be stranded.
        setJobs((current) => [...current]);
      }
    },
    [onComplete],
  );

  useEffect(() => {
    const activeJobs = jobs.filter((job) => active.current.has(job.id));
    const waiting = jobs.filter(
      (job) => job.status === "waiting" && !active.current.has(job.id),
    );
    if (!waiting.length) return;
    const next = waiting[0];
    if (!activeJobs.length) {
      void executeJob(next);
      return;
    }
    if (
      isLightImageJob(next) &&
      activeJobs.every(isLightImageJob) &&
      activeJobs.length < smartImageConcurrency()
    ) {
      void executeJob(next);
      return;
    }
    if (
      settings.hardwareAcceleration === "auto" &&
      isVideoJob(next) &&
      activeJobs.every(isVideoJob) &&
      activeJobs.length < hardwareConcurrencyFor(next, toolStatus)
    ) {
      void executeJob(next);
    }
  }, [jobs, executeJob, settings.hardwareAcceleration, toolStatus]);
  const cancel = useCallback(async (id: string) => {
    const job = jobsRef.current.find((item) => item.id === id);
    if (!job) return;
    if (job.status === "processing") await cancelJob(id);
    else setJobs((current) => updateJob(current, id, { status: "cancelled" }));
  }, []);
  const retry = useCallback(
    (id: string) =>
      setJobs((current) =>
        updateJob(current, id, {
          status: "waiting",
          progress: 0,
          error: undefined,
          result: undefined,
        }),
      ),
    [],
  );
  const clearCompleted = useCallback(
    () =>
      setJobs((current) =>
        current.filter((job) => !["done", "cancelled"].includes(job.status)),
      ),
    [],
  );
  return { jobs, enqueue, cancel, retry, clearCompleted };
}
