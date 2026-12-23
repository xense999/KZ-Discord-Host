<script setup lang="ts">
import { computed, onMounted, onUnmounted, ref, watch } from "vue";
import { LogicalSize, getCurrentWindow } from "@tauri-apps/api/window";
import { open as openDialog } from "@tauri-apps/plugin-dialog";
import AppTitlebar from "./components/AppTitlebar.vue";
import AppTooltip from "./components/AppTooltip.vue";
import EnvRow from "./components/EnvRow.vue";
import SaveBar from "./components/SaveBar.vue";
import ToastPop from "./components/ToastPop.vue";
import { joinArgs, splitArgs } from "./args";
import { isLive } from "./status";
import { useBotsStore } from "./stores/bots";
import type { BotSpec, EnvVar } from "./types";

const store = useBotsStore();
const win = getCurrentWindow();

/** The bot being edited; null shows the "pick an exe" page. */
const draft = ref<BotSpec | null>(null);
const saved = ref("");
/** Not in the list yet. */
const fresh = ref(false);
const done = ref(false);
const args = ref("");
const problems = ref<(string | null)[]>([]);

const snapshot = () => JSON.stringify([draft.value, args.value]);
const dirty = computed(() => !!draft.value && (fresh.value || snapshot() !== saved.value));
const missing = computed(() => problems.value.filter(Boolean).length);
const live = computed(() => !!draft.value && !fresh.value && isLive(store.statuses[draft.value.id]));

function show(spec: BotSpec | null, isFresh = false) {
  draft.value = spec && JSON.parse(JSON.stringify(spec));
  args.value = joinArgs(spec?.args ?? []);
  fresh.value = isFresh;
  problems.value = [];
  removing.value = leaving.value = done.value = false;
  query.value = "";
  onlyMissing.value = false;
  category.value = null;
  saved.value = snapshot();
}

// ── Opening and closing ─────────────────────────────────────────────────────
const leaving = ref(false);
/** Where to go once the unsaved changes are dealt with: another bot, or just close. */
let next: { id: string | null } | "close" = "close";

async function go(target: { id: string | null }) {
  if (dirty.value) {
    if (target.id && target.id === draft.value?.id) return;
    next = target;
    leaving.value = true;
    return;
  }
  await load(target.id);
}
async function load(id: string | null) {
  if (!id) return show(null);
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
  else void load(next.id);
}

// ── Editing ─────────────────────────────────────────────────────────────────
async function pickExe(title: string): Promise<string | null> {
  const file = await openDialog({ multiple: false, filters: [{ name: "執行檔", extensions: ["exe"] }], title });
  return typeof file === "string" ? file : null;
}
async function add() {
  const exe = await pickExe("選 bot 的 exe");
  if (!exe) return;
  // The same exe twice would log in with one token twice; open the existing bot instead.
  const existing = store.bots.find((b) => b.exe.toLowerCase() === exe.toLowerCase());
  if (existing) {
    await load(existing.id);
    store.notice = `這個 bot 已經加過了，這是原本的「${existing.name}」`;
    return;
  }
  const spec = await store.draftBot(exe);
  if (spec) show(spec, true);
}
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
}

let checks = 0;
watch(
  () => draft.value?.env,
  async (env) => {
    const mine = ++checks;
    const found = env ? await store.checkEnv(env) : [];
    if (mine === checks) problems.value = found;
  },
  { deep: true },
);
watch([draft, args], () => dirty.value && (done.value = false), { deep: true });

// ── Saving and removing ─────────────────────────────────────────────────────
/** What the running process was started with; the name or autostart alone need no restart. */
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
    const spec = { ...draft.value, args: args.value === text ? was.args : splitArgs(args.value) };
    const stored = await store.upsert(spec);
    if (!stored) return;
    show(stored);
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
const onlyMissing = ref(false);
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
  return (groups.value.find((g) => g.missing) ?? groups.value[0])?.name ?? PROGRAM;
});
const hunting = computed(() => many.value && (query.value.trim() !== "" || onlyMissing.value));
const PROGRAM_WORDS = "隨程式啟動 顯示名稱 執行檔 啟動參數";

function rowShown(i: number): boolean {
  if (!hunting.value) return true;
  const v = draft.value!.env[i];
  if (onlyMissing.value && !problems.value[i]) return false;
  return `${v.label ?? ""} ${v.name} ${v.description ?? ""}`.toLowerCase().includes(query.value.trim().toLowerCase());
}
const programShown = computed(() => {
  if (hunting.value) return !onlyMissing.value && PROGRAM_WORDS.includes(query.value.trim());
  return current.value === PROGRAM;
});
const groupShown = (g: { name: string; rows: number[] }) => (hunting.value ? g.rows.some(rowShown) : g.name === current.value);
const nothing = computed(() => hunting.value && !programShown.value && !groups.value.some(groupShown));
function pickCategory(name: string) {
  category.value = name;
  query.value = "";
  onlyMissing.value = false;
}
watch(missing, (n) => n || (onlyMissing.value = false));

// Fixed sizes: the window must not jump while switching categories.
watch(
  () => (!draft.value ? [540, 288] : many.value ? [780, 600] : [780, 460]),
  ([w, h], was) => {
    if (w !== was?.[0] || h !== was[1]) void win.setSize(new LogicalSize(w, h));
  },
  { immediate: true },
);

const searchBox = ref<HTMLInputElement | null>(null);
function onKey(e: KeyboardEvent) {
  if (e.isComposing) return;
  if (e.key === "Escape") close();
  else if (e.ctrlKey && e.key.toLowerCase() === "s") void save();
  else if (e.ctrlKey && e.key.toLowerCase() === "f") searchBox.value?.focus();
}

onMounted(async () => {
  window.addEventListener("keydown", onKey);
  await win.listen("ask-close", close);
  await win.listen<string | null>("open-bot", (e) => void go({ id: e.payload }));
  await store.initBotWindow();
});
onUnmounted(() => window.removeEventListener("keydown", onKey));

const title = computed(() => (!draft.value ? "加入 bot" : fresh.value ? `加入「${draft.value.name}」` : `${draft.value.name} 設定`));
const exeName = computed(() => draft.value?.exe.split(/[\\/]/).pop() ?? "");
</script>

<template>
  <div class="winframe">
    <AppTooltip />
    <ToastPop />
    <AppTitlebar :title="title" child @close="close" />

    <div v-if="!draft" class="start">
      <h1>選 bot 的 exe</h1>
      <p class="dim">要填的設定會自動列出來</p>
      <button class="btn primary" @click="add">選擇檔案</button>
    </div>

    <template v-else>
      <div v-if="many" class="tools">
        <input ref="searchBox" v-model="query" class="input" placeholder="搜尋設定" aria-label="搜尋設定" spellcheck="false" />
        <button v-if="missing" class="btn" :class="{ on: onlyMissing }" :aria-pressed="onlyMissing" @click="onlyMissing = !onlyMissing">只看要填的 {{ missing }}</button>
      </div>
      <div class="middle">
        <div class="categories scroll">
          <button v-for="g in groups" :key="g.name" :class="{ on: !hunting && g.name === current }" @click="pickCategory(g.name)">
            <span class="grow ell">{{ g.name }}</span>
            <span v-if="g.missing" class="badge" :data-tip="`${g.missing} 項要填`">{{ g.missing }}</span>
            <span v-else class="count">{{ g.rows.length }}</span>
          </button>
          <button :class="{ on: !hunting && current === PROGRAM }" @click="pickCategory(PROGRAM)"><span class="grow">{{ PROGRAM }}</span><span class="count">4</span></button>
        </div>

        <div class="content scroll">
          <div v-for="g in groups" v-show="groupShown(g)" :key="g.name" class="card">
            <div class="card-head">{{ g.name }}</div>
            <EnvRow v-for="i in g.rows" :key="i" :hidden="!rowShown(i)" :env="draft.env[i]" :problem="problems[i] ?? null" @remove="draft.env.splice(i, 1)" />
          </div>
          <p v-if="!draft.env.length" class="card none">這個 bot 沒有附設定清單。它需要的變數（例如 DISCORD_TOKEN）要自己新增。</p>

          <div v-show="programShown" class="card">
            <div class="card-head">{{ PROGRAM }}</div>
            <div class="row">
              <div>
                <div class="row-name">隨程式啟動</div>
                <div class="row-hint">開啟久世 Discord Host 時一起啟動</div>
              </div>
              <div class="row-control">
                <button class="switch" role="switch" aria-label="隨程式啟動" :class="{ on: draft.autostart }" :aria-checked="draft.autostart" @click="draft.autostart = !draft.autostart"></button>
              </div>
            </div>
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
            <div class="row">
              <div>
                <div class="row-name">啟動參數</div>
                <div class="row-hint">大多數 bot 不用填</div>
              </div>
              <div class="row-control"><input v-model="args" class="input" aria-label="啟動參數" spellcheck="false" /></div>
            </div>
          </div>

          <button v-if="!hunting && (current === OTHER || current === PROGRAM)" class="link add" data-tip="bot 沒有列出、但你想交給它的環境變數" @click="addVar">新增變數</button>
          <p v-if="nothing" class="empty">沒有符合的設定</p>
        </div>
      </div>

      <div v-if="removing" class="confirm">
        <span class="grow">移除「{{ draft.name }}」？填好的設定會一起刪除，bot 的檔案不會刪。</span>
        <button class="btn" @click="removing = false">取消</button>
        <button class="btn danger sure" @click="remove">確定移除</button>
      </div>
      <SaveBar v-else :dirty="dirty" :leaving="leaving" :note="note" :save-text="saveText" :can-undo="!fresh" @save="save" @undo="undo" @discard="discard" @stay="leaving = false">
        <button v-if="!fresh" class="btn danger" @click="removing = true">移除這隻 bot</button>
      </SaveBar>
    </template>
  </div>
</template>

<style scoped>
.start {
  margin: auto;
  display: grid;
  justify-items: center;
  gap: 12px;
}
.start h1 {
  font-size: 20px;
}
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
}
.categories {
  flex: none;
  width: calc(188px + var(--scrollbar));
  margin-right: calc(-1 * var(--scrollbar));
  padding: 14px 0 14px 16px;
  display: flex;
  flex-direction: column;
  gap: 4px;
}
.categories button {
  flex: none;
  height: 38px;
  display: flex;
  align-items: center;
  gap: 8px;
  padding: 0 12px;
  font-weight: 600;
  color: var(--text-dim);
  border-radius: var(--radius);
}
.categories button:hover {
  background: var(--hover);
}
.categories button.on {
  color: var(--text-on-accent);
  background: var(--accent);
}
/* Both the same width, so the numbers stand in one column. */
.count,
.badge {
  min-width: 22px;
  text-align: center;
}
.count {
  font-size: 13px;
}
.badge {
  height: 20px;
  padding: 0 6px;
  display: grid;
  place-items: center;
  font-size: 12.5px;
  font-weight: 700;
  color: var(--text-on-accent);
  background: var(--bad);
  border-radius: var(--radius-pill);
}
.content {
  flex: 1;
  min-width: 0;
  display: flex;
  flex-direction: column;
  gap: 12px;
  padding: 14px calc(16px - var(--scrollbar)) 16px 16px;
}
.content > * {
  flex: none;
}
.none {
  padding: 14px 18px;
  color: var(--text-dim);
}
.add {
  align-self: flex-start;
  margin-left: 18px;
}
.confirm {
  flex: none;
  min-height: 62px;
  display: flex;
  align-items: center;
  gap: 8px;
  padding: 8px 16px;
  font-size: 14px;
  background: var(--bad-bg);
  border-top: 1px solid var(--line);
}
</style>
