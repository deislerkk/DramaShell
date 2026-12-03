import { invoke } from "@tauri-apps/api/core";

export interface TelemetryEvent {
  name: string;
  props: Record<string, string | number | boolean>;
  ts: number;
}

const MAX_QUEUE = 200;
const FLUSH_INTERVAL_MS = 30_000;
const FLUSH_BATCH = 50;

let queue: TelemetryEvent[] = [];
let enabled = false;
let timer: ReturnType<typeof setInterval> | null = null;

/**
 * M0 骨架：事件入队 + 批量上报（Rust 侧网络发送）。
 * 默认关闭；M6 里程碑接入服务端埋点接收后按渠道开关启用。
 */
export function initTelemetry(opts: { enabled?: boolean } = {}): void {
  enabled = opts.enabled ?? false;
  if (!enabled || timer) return;
  timer = setInterval(() => void flush(), FLUSH_INTERVAL_MS);
}

export function track(name: string, props: TelemetryEvent["props"] = {}): void {
  if (!enabled) return;
  if (queue.length >= MAX_QUEUE) queue.shift(); // 丢弃最旧，防内存膨胀
  queue.push({ name, props, ts: Date.now() });
}

export async function flush(): Promise<void> {
  if (!enabled || queue.length === 0) return;
  const batch = queue.slice(0, FLUSH_BATCH);
  try {
    await invoke("telemetry_report", { events: batch });
    queue = queue.slice(batch.length);
  } catch {
    // 离线保留在队列中，下次 flush 重试
  }
}

export function queueLength(): number {
  return queue.length;
}
