import { onBeforeUnmount, onMounted, ref, type Ref } from "vue";
import type { LogLine, StateEvent } from "./types";

/** A clock ticking once a second, for uptime and backoff countdowns. */
export function useNow(): Ref<number> {
  const now = ref(Date.now());
  let timer: number | undefined;
  onMounted(() => (timer = window.setInterval(() => (now.value = Date.now()), 1000)));
  onBeforeUnmount(() => window.clearInterval(timer));
  return now;
}

export function duration(ms: number): string {
  const sec = Math.max(0, Math.floor(ms / 1000));
  const d = Math.floor(sec / 86400);
  const h = Math.floor((sec % 86400) / 3600);
  const m = Math.floor((sec % 3600) / 60);
  if (d > 0) return `${d} 天 ${h} 時`;
  if (h > 0) return `${h} 時 ${m} 分`;
  if (m > 0) return `${m} 分`;
  return `${sec} 秒`;
}

export type Group = "trouble" | "running" | "stopped";
export const GROUP_NAMES: Record<Group, string> = { trouble: "要處理", running: "執行中", stopped: "已停止" };

/** Same as the backend's STABLE_AFTER: before that a restarted bot may well fail again. */
const STABLE_MS = 60_000;

/** Restarted by itself moments ago. Kept under 要處理, or a crash loop would jump between groups. */
function unproven(s: StateEvent, now: number): boolean {
  if (!s.last_error) return false;
  return s.state.kind === "starting" || (s.state.kind === "running" && now - s.state.since_ms < STABLE_MS);
}

/** Switched on: running, or trying to. */
export function isLive(s: StateEvent | undefined): boolean {
  return !!s && s.state.kind !== "stopped" && s.state.kind !== "stopping";
}

export function groupOf(s: StateEvent | undefined, now: number): Group {
  if (!s) return "stopped";
  if (s.problems > 0 || s.state.kind === "backoff" || unproven(s, now)) return "trouble";
  return s.state.kind === "stopped" ? "stopped" : "running";
}

/** The state in a few words. */
export function stateText(s: StateEvent | undefined, now: number): string {
  if (!s) return "已停止";
  switch (s.state.kind) {
    case "running":
      return unproven(s, now) ? "剛重開，觀察中" : "執行中";
    case "starting":
      return "啟動中";
    case "stopping":
      return "停止中";
    case "backoff":
      return `${Math.max(0, Math.ceil((s.state.until_ms - now) / 1000))} 秒後重開`;
    default:
      return s.problems > 0 ? "還不能啟動" : "已停止";
  }
}

/** The line under the name in the navigation. */
export function briefText(s: StateEvent | undefined, now: number): string {
  if (s && s.problems > 0) return isLive(s) ? `有 ${s.problems} 項設定要填` : `還缺 ${s.problems} 項設定`;
  if (s?.state.kind === "running" && !unproven(s, now)) {
    return s.needs_restart ? "新設定重開後生效" : duration(now - s.state.since_ms);
  }
  return stateText(s, now);
}

const TROUBLE_WORDS = /\b(error|panic(ked)?|fatal|fail(ed|ure)?|invalid|exception|traceback|unauthorized)\b|錯誤|失敗|逾時|程序結束/i;

/** Goes by the words, not by stderr: many bots write ordinary messages there. */
export function isError(l: LogLine): boolean {
  return TROUBLE_WORDS.test(l.line);
}

const CAUSES: { match: RegExp; title: string; help: string; settings: boolean }[] = [
  {
    match: /invalid (authentication|token)|invalid.{0,30}DISCORD_TOKEN|improper token|unauthorized|authentication failed|\b401\b|\b4004\b/i,
    title: "token 不對，Discord 拒絕登入",
    help: "改好 token 並儲存，就會立刻重試",
    settings: true,
  },
  {
    match: /disallowed.{0,20}intent|privileged intent|\b4014\b/i,
    title: "Discord 沒有開放這個 bot 需要的權限",
    help: "到 Developer Portal 的 Bot 頁面，打開 Privileged Gateway Intents",
    settings: false,
  },
  {
    match: /dns error|failed to lookup|connection (refused|reset|timed out)|timed out|network is unreachable|error sending request/i,
    title: "連不上 Discord",
    help: "先看網路正不正常，恢復後會自動連上",
    settings: false,
  },
];

export interface Cause {
  title: string;
  help: string;
  /** The fix is in the bot's settings. */
  settings: boolean;
}

/** Why a bot keeps failing, in plain words, from what it said in its last run. */
export function explain(s: StateEvent, lines: LogLine[]): Cause {
  let start = lines.length - 1;
  while (start > 0 && !(lines[start].stream === "system" && lines[start].line.startsWith("已啟動"))) start--;
  const said = lines.slice(Math.max(0, start)).filter((l) => l.stream !== "system");
  const cause = CAUSES.find((c) => said.some((l) => c.match.test(l.line)));
  if (cause) return cause;
  if (s.last_error === "找不到執行檔") {
    return { title: "找不到執行檔", help: "檔案可能搬走或刪掉了，到設定重新選一次", settings: true };
  }
  return { title: s.last_error ?? "bot 沒有正常執行", help: "下面的紀錄有 bot 自己說的原因，會繼續自動重試", settings: false };
}
