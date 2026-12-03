import { useEffect, useState } from "react";
import { appInfo } from "@/shared/ipc/app";
import { initTelemetry } from "@/shared/telemetry";
import { t } from "@/shared/i18n";
import Home from "@/features/home/Home";

/**
 * M0 装配层：启动门 + 页面壳。
 * 后续里程碑将引入路由/页面栈、账号门（未登录跳登录）、
 * 平台壳（窗口装饰、安全区）与错误边界。
 */
export default function App() {
  const [info, setInfo] = useState<{ name: string; version: string } | null>(null);
  const [ready, setReady] = useState(false);

  useEffect(() => {
    initTelemetry();
    appInfo()
      .then((v) => {
        setInfo(v);
        document.title = `${v.name} · ${t("短剧")}`;
      })
      .catch(() => setInfo(null))
      .finally(() => setReady(true));
  }, []);

  if (!ready) return <div className="h-full w-full bg-canvas" />;

  return (
    <div className="flex h-full flex-col bg-canvas text-on">
      <header className="flex h-12 items-center justify-between border-b border-s2 px-4">
        <span className="text-sm font-semibold">{info?.name ?? "DramaShell"}</span>
        <span className="text-xs text-dim">{info ? `v${info.version}` : ""}</span>
      </header>
      <main className="flex-1 overflow-y-auto">
        <Home />
      </main>
    </div>
  );
}
