import { onBeforeUnmount, onMounted, ref, type Ref } from "vue";
import type { LogLine, StateEvent } from "./types";

/** A clock ticking once a second, for backoff countdowns. */
export function useNow(): Ref<number> {
  const now = ref(Date.now());
  let timer: number | undefined;
  onMounted(() => (timer = window.setInterval(() => (now.value = Date.now()), 1000)));
  onBeforeUnmount(() => window.clearInterval(timer));
  return now;
}

/** Same as the backend's STABLE_AFTER: before that a restarted bot may well fail again. */
const STABLE_MS = 60_000;

/** Keeps failing: waiting to restart, or restarted by itself moments ago. Both count, or a crash loop would make the lamp flicker. */
function failing(s: StateEvent, now: number): boolean {
  if (s.state.kind === "backoff") return true;
  if (!s.last_error) return false;
  return s.state.kind === "starting" || (s.state.kind === "running" && now - s.state.since_ms < STABLE_MS);
}

/** Switched on: running, or trying to. */
export function isLive(s: StateEvent | undefined): boolean {
  return !!s && s.state.kind !== "stopped" && s.state.kind !== "stopping";
}

/** Green lamp: the bot is up. Red is everything else. */
export function lampOn(s: StateEvent | undefined, now: number): boolean {
  return !!s && isLive(s) && !failing(s, now);
}

/** What the lamp means, in words. */
export function stateText(s: StateEvent | undefined, now: number): string {
  switch (s?.state.kind) {
    case "running":
      return failing(s, now) ? "剛重開，觀察中" : "執行中";
    case "starting":
      return "啟動中";
    case "stopping":
      return "停止中";
    case "backoff":
      return `${Math.max(0, Math.ceil((s.state.until_ms - now) / 1000))} 秒後重開`;
    default:
      return "沒有執行";
  }
}

const TROUBLE_WORDS = /\b(error|panic(ked)?|fatal|fail(ed|ure)?|invalid|exception|traceback|unauthorized)\b|錯誤|失敗|逾時|程序結束/i;

/** Goes by the words, not by stderr: many bots write ordinary messages there. */
export function isError(l: LogLine): boolean {
  return TROUBLE_WORDS.test(l.line);
}

export interface Trouble {
  /** Short: it has to fit on a card. */
  title: string;
  /** Empty when the title says it all. */
  help: string;
}

const CAUSES: (Trouble & { match: RegExp })[] = [
  {
    match: /invalid (authentication|token)|invalid.{0,30}DISCORD_TOKEN|improper token|unauthorized|authentication failed|\b401\b|\b4004\b/i,
    title: "token 不對，登入不了",
    help: "到「設定」改好 token 並儲存，就會立刻重試",
  },
  {
    match: /disallowed.{0,20}intent|privileged intent|\b4014\b/i,
    title: "Discord 沒有開放需要的權限",
    help: "到 Developer Portal 的 Bot 頁面，打開 Privileged Gateway Intents",
  },
  {
    match: /dns error|failed to lookup|connection (refused|reset|timed out)|timed out|network is unreachable|error sending request/i,
    title: "連不上 Discord",
    help: "先看網路正不正常，恢復後會自動連上",
  },
];

/** What is wrong with a bot and what to do about it; null when nothing is. */
export function troubleOf(s: StateEvent | undefined, lines: LogLine[], now: number): Trouble | null {
  if (!s) return null;
  if (s.problems > 0) return { title: `還有 ${s.problems} 項設定要填`, help: "" };
  return failing(s, now) ? causeOf(s, lines) : null;
}

/** Goes by what the bot said in its last run. */
function causeOf(s: StateEvent, lines: LogLine[]): Trouble {
  const start = lines.findLastIndex((l) => l.stream === "system" && /^(已啟動|啟動失敗|沒有啟動)/.test(l.line));
  // When the last launch started nothing, what the bot said is about an earlier one.
  const ran = start < 0 || lines[start].line.startsWith("已啟動");
  const said = ran ? lines.slice(Math.max(0, start)).filter((l) => l.stream !== "system") : [];
  const cause = CAUSES.find((c) => said.some((l) => c.match.test(l.line)));
  if (cause) return cause;
  if (s.last_error === "找不到執行檔") return { title: "找不到執行檔", help: "檔案可能搬走或刪掉了，到「設定」的「程式」重新選一次" };
  return { title: s.last_error ?? "bot 沒有正常執行", help: "下面的紀錄有 bot 自己說的原因，會繼續自動重試" };
}
