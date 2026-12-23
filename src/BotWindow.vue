<script setup lang="ts">
import { computed, nextTick, onMounted, onUnmounted, ref, toRaw, watch } from "vue";
import { LogicalSize, getCurrentWindow } from "@tauri-apps/api/window";
import AppTitlebar from "./components/AppTitlebar.vue";
import AppTooltip from "./components/AppTooltip.vue";
import EnvRow from "./components/EnvRow.vue";
import SaveBar from "./components/SaveBar.vue";
import ToastPop from "./components/ToastPop.vue";
import { joinArgs, splitArgs } from "./args";
import { pickExe } from "./pick";
import { isLive } from "./status";
import { useBotsStore } from "./stores/bots";
import type { BotSpec, EnvVar } from "./types";

const store = useBotsStore();
const win = getCurrentWindow();

/** The bot being edited; null while the window is hidden. */
const draft = ref<BotSpec | null>(null);
const saved = ref("");
/** Not in the list yet. */
const fresh = ref(false);
const done = ref(false);
const args = ref("");
/** Hidden until asked for: most bots have none. */
const argsShown = ref(false);
const problems = ref<(string | null)[]>([]);

/** One key per loaded variable: a row must not hand its state, such as a revealed token, to another one. */
const keys = new WeakMap<EnvVar, number>();
let lastKey = 0;
function keyOf(v: EnvVar): number {
  const raw = toRaw(v);
  if (!keys.has(raw)) keys.set(raw, ++lastKey);
  return keys.get(raw)!;
}

const snapshot = () => JSON.stringify([draft.value, args.value]);
const dirty = computed(() => !!draft.value && (fresh.value || snapshot() !== saved.value));
const missing = computed(() => problems.value.filter(Boolean).length);
const live = computed(() => !!draft.value && !fresh.value && isLive(store.statuses[draft.value.id]));

function show(spec: BotSpec | null, isFresh = false) {
  draft.value = spec && JSON.parse(JSON.stringify(spec));
  args.value = joinArgs(spec?.args ?? []);
  argsShown.value = args.value !== "";
  fresh.value = isFresh;
  problems.value = [];
  removing.value = leaving.value = done.value = false;
  query.value = "";
  toFill.value = null;
  category.value = null;
  saved.value = snapshot();
}

// ── Opening and closing ─────────────────────────────────────────────────────
const leaving = ref(false);
interface Target {
  id: string;
  /** Set for a bot that is not in the list yet. */
  draft: BotSpec | null;
}
/** Where to go once the unsaved changes are dealt with: another bot, or just close. */
let next: Target | "close" = "close";

async function go(target: Target) {
  if (dirty.value) {
    if (target.id === draft.value?.id) return;
    next = target;
    leaving.value = true;
    return;
  }
  await load(target);
}
async function load({ id, draft: spec }: Target) {
  if (spec) return show(spec, true);
  const broken = await store.sync(id);
  show(store.bots.find((b) => b.id === id) ?? null);
  if (broken) store.notice = broken;
}
function close() {
  if (dirty.value) {
    next = "close";
    leaving.value = true;
  } else void hide();
}
async function hide() {
  await win.hide();
  show(null);
}
function discard() {
  leaving.value = false;
  if (next === "close") void hide();
  else void load(next);
}

// ── Editing ─────────────────────────────────────────────────────────────────
async function replaceExe() {
  const exe = await pickExe("選新的 exe");
  if (!exe || !draft.value) return;
  const spec = await store.changeExe(draft.value, exe);
  if (spec) draft.value = spec;
}
function addVar() {
  const v: EnvVar = { name: "", value: "", secret: true, type: "text", required: true, declared: false, is_new: false };
  draft.value?.env.push(v);
  pickCategory(OTHER);
}
function undo() {
  const [spec, text] = JSON.parse(saved.value) as [BotSpec, string];
  draft.value = spec;
  args.value = text;
  toFill.value = null;
}

let checks = 0;
watch(
  () => draft.value?.env,
  async (env) => {
    const mine = ++checks;
    const found = env ? await store.checkEnv(env) : [];
    if (mine !== checks) return;
    problems.value = found;
    // Start where something is missing, then stay: filling it in must not turn the page.
    if (env) category.value ??= (groups.value.find((g) => g.missing) ?? groups.value[0])?.name ?? PROGRAM;
  },
  { deep: true },
);
watch([draft, args], () => dirty.value && (done.value = false), { deep: true });

// ── Saving and removing ─────────────────────────────────────────────────────
/** What the running process was started with; the name alone needs no restart. */
const launchPart = (b: BotSpec, text: string) => JSON.stringify([b.exe, text, b.env.map((v) => [v.name, v.value])]);
const willRestart = computed(() => {
  if (!draft.value || !live.value || missing.value) return false;
  const [was, text] = JSON.parse(saved.value) as [BotSpec, string];
  return launchPart(was, text) !== launchPart(draft.value, args.value);
});
const saveText = computed(() => {
  if (fresh.value) return missing.value ? "加入" : "加入並啟動";
  return willRestart.value ? "儲存並重開" : "儲存";
});
const note = computed(() => {
  if (!dirty.value) return done.value ? "已儲存" : "";
  if (missing.value) return live.value ? `還缺 ${missing.value} 項，先不重開` : `還缺 ${missing.value} 項`;
  return fresh.value ? "" : "還沒儲存";
});

let saving = false;
async function save() {
  if (!draft.value || !dirty.value || saving) return;
  saving = true;
  try {
    const wasFresh = fresh.value;
    const [was, text] = JSON.parse(saved.value) as [BotSpec, string];
    // Autostart is switched in the main window, maybe while this one was open.
    const autostart = (store.bots.find((b) => b.id === draft.value?.id) ?? draft.value).autostart;
    const spec = { ...draft.value, autostart, args: args.value === text ? was.args : splitArgs(args.value) };
    const stored = await store.upsert(spec);
    if (!stored) return;
    const at = category.value;
    show(stored);
    category.value = at;
    done.value = true;
    const status = store.statuses[stored.id];
    if (status?.problems) return;
    if (wasFresh) {
      await store.start(stored.id);
      if (!store.error) await hide();
    } else if (status?.needs_restart) await store.restart(stored.id);
  } finally {
    saving = false;
  }
}

const removing = ref(false);
const cancelButton = ref<HTMLElement | null>(null);
async function askRemove() {
  removing.value = true;
  await nextTick();
  cancelButton.value?.focus();
}
async function remove() {
  if (draft.value && (await store.remove(draft.value.id))) await hide();
}

// ── Categories on the left: the bot names them (`group` in bot.toml) ────────
/** Up to this many settings nobody needs a search box. */
const FEW = 8;
/** Settings without a category, and variables added by hand. */
const OTHER = "其他";
/** The Host's own settings for this bot; not a name a bot can use. */
const PROGRAM = "程式";
const query = ref("");
/** The settings that were missing when the user asked for only those; they stay while being filled in. */
const toFill = ref<Set<number> | null>(null);
function toggleToFill() {
  toFill.value = toFill.value ? null : new Set(draft.value?.env.filter((_, i) => problems.value[i]).map(keyOf));
}
const category = ref<string | null>(null);

const groups = computed(() => {
  const map = new Map<string, number[]>();
  draft.value?.env.forEach((v, i) => {
    const named = v.declared ? v.group?.trim() : "";
    const g = named && named !== PROGRAM ? named : OTHER;
    map.set(g, [...(map.get(g) ?? []), i]);
  });
  return [...map].map(([name, rows]) => ({ name, rows, missing: rows.filter((i) => problems.value[i]).length }));
});
const many = computed(() => (draft.value?.env.length ?? 0) > FEW);
const current = computed(() => {
  const names = groups.value.map((g) => g.name);
  if (category.value && (category.value === PROGRAM || names.includes(category.value))) return category.value;
  return groups.value[0]?.name ?? PROGRAM;
});
const hunting = computed(() => many.value && (query.value.trim() !== "" || !!toFill.value));
const PROGRAM_WORDS = "顯示名稱 執行檔 啟動參數";

function rowShown(i: number): boolean {
  if (!hunting.value) return true;
  const v = draft.value!.env[i];
  if (toFill.value && !toFill.value.has(keyOf(v))) return false;
  return `${v.label ?? ""} ${v.name} ${v.description ?? ""}`.toLowerCase().includes(query.value.trim().toLowerCase());
}
const programShown = computed(() => {
  if (hunting.value) return !toFill.value && PROGRAM_WORDS.includes(query.value.trim());
  return current.value === PROGRAM;
});
const groupShown = (g: { name: string; rows: number[] }) => (hunting.value ? g.rows.some(rowShown) : g.name === current.value);
const nothing = computed(() => hunting.value && !programShown.value && !groups.value.some(groupShown));
function pickCategory(name: string) {
  category.value = name;
  query.value = "";
  toFill.value = null;
}

// Fixed sizes: the window must not jump while switching categories.
watch(
  () => (many.value ? [730, 580] : [730, 480]),
  ([w, h], was) => {
    if (w !== was?.[0] || h !== was[1]) void win.setSize(new LogicalSize(w, h));
  },
  { immediate: true },
);

const searchBox = ref<HTMLInputElement | null>(null);
function onKey(e: KeyboardEvent) {
  if (e.isComposing) return;
  if (removing.value) {
    if (e.key === "Escape") removing.value = false;
    return;
  }
  if (e.key === "Escape") close();
  else if (e.ctrlKey && e.key.toLowerCase() === "s") void save();
  else if (e.ctrlKey && e.key.toLowerCase() === "f") searchBox.value?.focus();
}

onMounted(async () => {
  window.addEventListener("keydown", onKey);
  await win.listen("ask-close", close);
  await win.listen<Target>("open-bot", (e) => void go(e.payload));
  await store.initBotWindow();
});
onUnmounted(() => window.removeEventListener("keydown", onKey));

const title = computed(() => (!draft.value ? "" : fresh.value ? `加入「${draft.value.name}」` : draft.value.name));
const exeName = computed(() => draft.value?.exe.split(/[\\/]/).pop() ?? "");
</script>

<template>
  <div class="winframe">
    <AppTooltip />
    <ToastPop />
    <AppTitlebar :title="title" child @close="close" />

    <template v-if="draft">
      <div v-if="many" class="tools" :inert="removing">
        <input ref="searchBox" v-model="query" class="input" placeholder="搜尋設定" aria-label="搜尋設定" spellcheck="false" />
        <button v-if="missing || toFill" class="btn" :class="{ on: toFill }" :aria-pressed="!!toFill" @click="toggleToFill">只看要填的 {{ missing }}</button>
      </div>
      <div class="middle" :inert="removing">
        <nav class="card side">
          <div class="categories scroll">
            <button v-for="g in groups" :key="g.name" :class="{ on: !hunting && g.name === current }" @click="pickCategory(g.name)">
              <span class="grow ell">{{ g.name }}</span>
              <span v-if="g.missing" class="badge" :data-tip="`${g.missing} 項要填`">{{ g.missing }}</span>
            </button>
            <button :class="{ on: !hunting && current === PROGRAM }" @click="pickCategory(PROGRAM)"><span class="grow">{{ PROGRAM }}</span></button>
          </div>
        </nav>

        <div class="card content">
          <div class="rows scroll lane">
            <div v-for="g in groups" v-show="groupShown(g)" :key="g.name" class="group">
              <div v-if="hunting" class="card-head">{{ g.name }}</div>
              <EnvRow v-for="i in g.rows" :key="keyOf(draft.env[i])" :hidden="!rowShown(i)" :env="draft.env[i]" :problem="problems[i] ?? null" @remove="draft.env.splice(i, 1)" />
            </div>
            <p v-if="!draft.env.length" class="none">這個 bot 沒有附設定清單。它需要的變數（例如 DISCORD_TOKEN）要自己新增。</p>

            <div v-show="programShown" class="group">
              <div v-if="hunting" class="card-head">{{ PROGRAM }}</div>
              <div class="row">
                <div class="row-name">顯示名稱</div>
                <div class="row-control"><input v-model="draft.name" class="input" aria-label="顯示名稱" spellcheck="false" /></div>
              </div>
              <div class="row">
                <div class="row-name">執行檔</div>
                <div class="row-control">
                  <span class="dim ell" :data-tip="draft.exe">{{ exeName }}</span>
                  <button class="btn" @click="replaceExe">更換</button>
                </div>
              </div>
              <div v-if="argsShown || hunting" class="row">
                <div>
                  <div class="row-name">啟動參數</div>
                  <div class="row-hint">跟著 exe 一起送出的指令；大多數 bot 不用填</div>
                </div>
                <div class="row-control"><input v-model="args" class="input" aria-label="啟動參數" spellcheck="false" /></div>
              </div>
            </div>

            <div v-if="!hunting && (current === OTHER || current === PROGRAM)" class="more">
              <button class="link" data-tip="bot 沒有列出、但你想交給它的環境變數" @click="addVar">新增變數</button>
              <button v-if="current === PROGRAM && !argsShown" class="link" data-tip="啟動參數，大多數 bot 不用填" @click="argsShown = true">進階</button>
            </div>
            <p v-if="nothing" class="empty">沒有符合的設定</p>
          </div>
        </div>
      </div>

      <SaveBar :inert="removing" :dirty="dirty" :leaving="leaving" :note="note" :save-text="saveText" :can-undo="!fresh" @save="save" @undo="undo" @discard="discard" @stay="leaving = false">
        <button v-if="!fresh" class="btn danger" @click="askRemove">移除這隻 bot</button>
      </SaveBar>

      <div v-if="removing" class="veil">
        <div class="card ask" role="alertdialog" aria-modal="true" aria-labelledby="ask-title" aria-describedby="ask-text">
          <h1 id="ask-title">移除「{{ draft.name }}」？</h1>
          <p id="ask-text" class="dim">填好的設定會一起刪除，bot 的檔案不會刪。</p>
          <div class="answers">
            <button ref="cancelButton" class="btn" @click="removing = false">取消</button>
            <button class="btn danger" @click="remove">確定</button>
          </div>
        </div>
      </div>
    </template>
  </div>
</template>

<style scoped>
.tools {
  flex: none;
  display: flex;
  gap: 10px;
  padding: 14px 16px 0;
}
.middle {
  flex: 1;
  min-height: 0;
  display: flex;
  gap: 12px;
  padding: 14px 16px;
}
.side {
  flex: none;
  width: 180px;
  display: flex;
}
/* Small cards, like the bots in the main window. */
.categories {
  flex: 1;
  padding: 14px calc(14px - var(--scrollbar)) 14px 14px;
  display: flex;
  flex-direction: column;
  gap: 8px;
}
.categories button {
  flex: none;
  height: 44px;
  display: flex;
  align-items: center;
  gap: 8px;
  padding: 0 12px;
  font-weight: 600;
  color: var(--text-strong);
  background: var(--item);
  border: 1px solid var(--item-line);
  border-radius: var(--radius);
}
.categories button:hover {
  background: var(--item-hover);
}
.categories button.on {
  background: var(--item-on);
  border-color: var(--accent);
}
.badge {
  min-width: 22px;
  height: 22px;
  padding: 0 6px;
  display: grid;
  place-items: center;
  font-size: 12.5px;
  font-weight: 700;
  color: var(--text-strong);
  background: var(--bad-fill);
  border-radius: var(--radius-pill);
}
.content {
  flex: 1;
  min-width: 0;
  display: flex;
}
.group {
  flex: none;
  display: flex;
  flex-direction: column;
  gap: 8px;
}
.group .card-head {
  height: 34px;
  padding: 0;
}
.none {
  color: var(--text-dim);
}
.more {
  display: flex;
  gap: 18px;
  margin-left: 2px;
}
/* Below the title bar, which keeps working. */
.veil {
  position: absolute;
  inset: 42px 0 0;
  z-index: 50;
  display: grid;
  place-items: center;
  background: rgb(0 0 0 / 0.5);
}
.ask {
  width: 340px;
  padding: 20px;
  border-color: var(--line-strong);
  box-shadow: var(--shadow-float);
}
.ask h1 {
  font-size: 18px;
  color: var(--text-strong);
  overflow-wrap: anywhere;
}
.ask p {
  margin-top: 8px;
  font-size: 14px;
}
.answers {
  display: grid;
  grid-template-columns: 1fr 1fr;
  gap: 8px;
  margin-top: 18px;
}
.answers .btn {
  height: 36px;
  font-size: 15px;
}
</style>
