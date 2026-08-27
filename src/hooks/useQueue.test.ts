import { describe, expect, it } from "vitest";
import { hardwareConcurrencyFor, updateJob } from "./useQueue";
import type { QueueJob, ToolStatus } from "../types";

const job: QueueJob = { id: "1", action: "video.compress", title: "Compress", inputs: ["a.mp4"], output: "b.mp4", options: {}, status: "waiting", progress: 0 };
describe("queue state", () => {
  it("updates only the requested job", () => {
    const second = { ...job, id: "2" }; const result = updateJob([job, second], "1", { status: "processing", progress: 42 });
    expect(result[0].progress).toBe(42); expect(result[1].status).toBe("waiting");
  });
  it("uses separate compatible hardware slots for independent jobs", () => {
    const capability = {
      codec: "h264", decoder: "cuda", decodeStatus: "available" as const,
      encoder: "h264_nvenc", encoderAvailable: true, encodeStatus: "ready" as const,
    };
    const status = {
      hardwareDevices: [
        { id: "nvidia-0", name: "GPU 0", vendor: "NVIDIA", kind: "gpu", index: 0, selectionSupported: true, status: "ready", currentRole: "available", runningJobs: 0, capacity: 2, capabilities: [capability] },
        { id: "intel-0", name: "GPU 1", vendor: "Intel", kind: "gpu", index: 0, selectionSupported: true, status: "ready", currentRole: "available", runningJobs: 0, capacity: 1, capabilities: [{ ...capability, decoder: "qsv", encoder: "h264_qsv" }] },
      ],
    } as ToolStatus;
    expect(hardwareConcurrencyFor(job, status)).toBe(3);
  });
  it("keeps a CPU-only workload serial", () => {
    expect(hardwareConcurrencyFor(job, undefined)).toBe(1);
  });
});
