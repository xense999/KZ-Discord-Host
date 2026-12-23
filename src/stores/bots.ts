import { defineStore } from "pinia";
import { computed, ref } from "vue";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import type { BotSpec, EnvVar, LogEvent, LogLine, Span, StateEvent } from "../types";
import { groupOf, isLive } from "../status";

export const LOG_RING = 500;

/** `seq` is a stable key: the ring drops lines from the front. */
export interface Line extends LogLine {
  seq: number;
}

export interface AppPrefs {
  autostart: boolean;
  notifyFailing: boolean;
}

export const useBotsStore = defineStore("bots", () => {
  const bots = ref<BotSpec[]>([]);
  const statuses = ref<Record<string, StateEvent>>({});
  const logs = ref<Record<string, Line[]>>({});
  const selectedId = ref<string | null>(null);
  /** What the main window shows: the selected bot, or the log of all of them. */
  const page = ref<"bot" | "logs">("bot");
  const onlyErrors = ref(false);
  const startupNotice = ref<string | null>(null);
  const error = ref<string | null>(null);
  /** A neutral message, shown in the same place as `error`. */
  const notice = ref<string | null>(null);

  const selected = computed(() => bots.value.find((b) => b.id === selectedId.value) ?? null);

  let seq = 0;
  let pending: LogEvent[] = [];
  let flushScheduled = false;
  const keyed = ({ ts, stream, line }: LogLine): Line => ({ ts, stream, line, seq: seq++ });
  function flushLogs() {
    flushScheduled = false;
    const batch = pending;
    pending = [];
    for (const ev of batch) {
      const list = logs.value[ev.id] ?? (logs.value[ev.id] = []);
      list.push(keyed(ev));
      if (list.length > LOG_RING) list.splice(0, list.length - LOG_RING);
    }
  }
  function queueLog(ev: LogEvent) {
    pending.push(ev);
    if (!flushScheduled) {
      flushScheduled = true;
      // Not rAF: it pauses while the window sits hidden in the tray, and the
      // queue would grow without bound.
      window.setTimeout(flushLogs, 100);
    }
  }

  async function run<T>(task: () => Promise<T>): Promise<T | undefined> {
    try {
      error.value = null;
      notice.value = null;
      return await task();
    } catch (e) {
      error.value = typeof e === "string" ? e : String(e);
      return undefined;
    }
  }

  async function refresh() {
    const list = await invoke<BotSpec[]>("list_bots");
    const states = await invoke<StateEvent[]>("list_status");
    bots.value = list;
    statuses.value = Object.fromEntries(states.map((s) => [s.id, s]));
  }

  // Bots whose ring buffer has been pulled once; later lines arrive by event.
  const tailLoaded = new Set<string>();
  async function loadTail(id: string) {
    if (tailLoaded.has(id)) return;
    tailLoaded.add(id);
    const tail = await invoke<LogLine[]>("get_log_tail", { id });
    // Whatever arrived until now is in the tail already.
    pending = pending.filter((ev) => ev.id !== id);
    logs.value[id] = tail.map(keyed);
  }

  /** After a bot was added, edited or removed in any window. */
  async function reload() {
    const known = new Set(bots.value.map((b) => b.id));
    await refresh();
    const ids = new Set(bots.value.map((b) => b.id));
    for (const id of known) {
      if (ids.has(id)) continue;
      delete logs.value[id];
      tailLoaded.delete(id);
    }
    const added = bots.value.find((b) => !known.has(b.id));
    if (added) select(added.id);
    else if (!selected.value) selectFirst();
    await Promise.all(bots.value.map((b) => loadTail(b.id)));
  }

  function select(id: string) {
    selectedId.value = id;
    page.value = "bot";
  }

  function selectFirst() {
    const trouble = bots.value.find((b) => groupOf(statuses.value[b.id], Date.now()) === "trouble");
    selectedId.value = (trouble ?? bots.value[0])?.id ?? null;
  }

  const listenStates = () =>
    listen<StateEvent>("bot-state", (e) => {
      statuses.value[e.payload.id] = e.payload;
    });

  /** Main window. Subscribe first, then snapshot: nothing emitted in between is lost. */
  async function init() {
    await listenStates();
    await listen<LogEvent>("bot-log", (e) => queueLog(e.payload));
    await listen("bots-changed", () => void run(reload));
    await run(async () => {
      await refresh();
      selectFirst();
      startupNotice.value = await invoke<string | null>("startup_notice");
      await Promise.all(bots.value.map((b) => loadTail(b.id)));
    });
  }

  /** Bot settings window: needs the states, not the logs. */
  async function initBotWindow() {
    await listenStates();
    await run(refresh);
  }

  /** Take over a changed bot.toml. A broken one must not get in the way: the saved settings still work. */
  async function sync(id: string): Promise<string | null> {
    try {
      await invoke("sync_bot", { id });
      return null;
    } catch (e) {
      return String(e);
    } finally {
      await run(refresh);
    }
  }

  /** Start or restart, unless a setting is missing: then show the settings instead of stopping a bot that cannot come back. */
  async function launch(command: "start_bot" | "restart_bot", id: string) {
    await sync(id);
    if (statuses.value[id]?.problems) return openBotWindow(id);
    await run(() => invoke(command, { id }));
  }
  const start = (id: string) => launch("start_bot", id);
  const restart = (id: string) => launch("restart_bot", id);
  const stop = (id: string) => run(() => invoke("stop_bot", { id }));
  const toggle = (id: string) => (isLive(statuses.value[id]) ? stop(id) : start(id));

  async function upsert(spec: BotSpec): Promise<BotSpec | undefined> {
    const saved = await run(() => invoke<BotSpec>("upsert_bot", { spec }));
    if (saved) await run(refresh);
    return saved;
  }
  async function remove(id: string): Promise<boolean> {
    const done = await run(() => invoke("remove_bot", { id }).then(() => true));
    if (done) await run(refresh);
    return !!done;
  }

  const draftBot = (exe: string) => run(() => invoke<BotSpec>("draft_bot", { exe }));
  const changeExe = (spec: BotSpec, exe: string) => run(() => invoke<BotSpec>("change_exe", { spec, exe }));
  const checkEnv = (env: EnvVar[]) => invoke<(string | null)[]>("check_env", { env });
  const history = (id: string) => invoke<Span[]>("get_history", { id });

  const openLogsDir = () => run(() => invoke("open_logs_dir"));
  const openLogFile = (id: string) => run(() => invoke("open_log_file", { id }));
  const openSettings = () => run(() => invoke("open_settings"));
  /** null = the form for a new bot. */
  const openBotWindow = (id: string | null) => run(() => invoke("open_bot_window", { id }));

  const loadPrefs = () =>
    run(async (): Promise<AppPrefs & { configPath: string }> => ({
      autostart: await invoke<boolean>("get_host_autostart"),
      notifyFailing: await invoke<boolean>("get_notify_failing"),
      configPath: await invoke<string>("config_path"),
    }));
  const savePrefs = (was: AppPrefs, now: AppPrefs) =>
    run(async () => {
      if (was.autostart !== now.autostart) await invoke("set_host_autostart", { enabled: now.autostart });
      if (was.notifyFailing !== now.notifyFailing) await invoke("set_notify_failing", { enabled: now.notifyFailing });
      return true;
    });

  return {
    bots, statuses, logs, selectedId, selected, page, onlyErrors, startupNotice, error, notice,
    init, initBotWindow, sync, select, start, stop, restart, toggle, upsert, remove,
    draftBot, changeExe, checkEnv, history,
    openLogsDir, openLogFile, openSettings, openBotWindow, loadPrefs, savePrefs,
  };
});
