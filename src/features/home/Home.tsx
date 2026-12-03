import { t } from "@/shared/i18n";

/**
 * M0 占位首页：验证装配链路（i18n、IPC、样式）可用。
 * M1 里程碑替换为真实 Feed：服务端推荐位 + 榜单 + 剧集卡片。
 */
export default function Home() {
  return (
    <div className="flex h-full items-center justify-center">
      <div className="text-center">
        <h1 className="text-2xl font-bold">DramaShell</h1>
        <p className="mt-2 text-sm text-mut">{t("短剧")} · M0 工程奠基完成</p>
      </div>
    </div>
  );
}
