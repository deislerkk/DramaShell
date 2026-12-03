import { describe, expect, it } from "vitest";
import { initTelemetry, queueLength, track } from "./index";

describe("telemetry queue", () => {
  it("is inert until enabled", () => {
    track("e", {});
    expect(queueLength()).toBe(0);
  });

  it("queues events once enabled and caps the queue", () => {
    initTelemetry({ enabled: true });
    for (let i = 0; i < 250; i++) track("e", { i });
    expect(queueLength()).toBeLessThanOrEqual(200);
  });
});
