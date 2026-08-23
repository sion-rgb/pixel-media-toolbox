import { describe, expect, it } from "vitest";
import { updateJob } from "./useQueue";
import type { QueueJob } from "../types";

const job: QueueJob = { id: "1", action: "video.compress", title: "Compress", inputs: ["a.mp4"], output: "b.mp4", options: {}, status: "waiting", progress: 0 };
describe("queue state", () => {
  it("updates only the requested job", () => {
    const second = { ...job, id: "2" }; const result = updateJob([job, second], "1", { status: "processing", progress: 42 });
    expect(result[0].progress).toBe(42); expect(result[1].status).toBe("waiting");
  });
});
