/**
 * 轻量 i18n：中文为源文案（直接作为 key），英文/繁体为映射表。
 * M1 起随功能页扩展语料；正式品牌与文案锁定后由 check:i18n 保证三方一致。
 */
const zhTW: Record<string, string> = {
  短剧: "短劇",
};

const en: Record<string, string> = {
  短剧: "Short Dramas",
};

export type Lang = "zh" | "zh-TW" | "en";

const tables: Record<Lang, Record<string, string>> = {
  zh: {},
  "zh-TW": zhTW,
  en,
};

let current: Lang = "zh";

export function setLang(lang: Lang): void {
  current = lang;
}

export function t(text: string, ...args: unknown[]): string {
  const mapped = tables[current][text] ?? text;
  return args.length ? mapped.replace(/\{(\d+)\}/g, (_, i) => String(args[Number(i)] ?? "")) : mapped;
}
