<script setup lang="ts">
import { computed, onMounted, onUnmounted, reactive, ref } from "vue";
import { getCurrentWindow } from "@tauri-apps/api/window";
import AppTitlebar from "./components/AppTitlebar.vue";
import AppTooltip from "./components/AppTooltip.vue";
import SaveBar from "./components/SaveBar.vue";
import ToastPop from "./components/ToastPop.vue";
import { useBotsStore, type AppPrefs } from "./stores/bots";

const store = useBotsStore();
const saved = ref<AppPrefs>({ autostart: false, notifyFailing: true });
const form = reactive<AppPrefs>({ ...saved.value });
const configPath = ref("");
const leaving = ref(false);
const done = ref(false);
const dirty = computed(() => form.autostart !== saved.value.autostart || form.notifyFailing !== saved.value.notifyFailing);

const SWITCHES: { key: keyof AppPrefs; name: string; hint: string }[] = [
  { key: "autostart", name: "開機時開啟本程式", hint: "登入 Windows 後在系統匣待命，不跳出視窗" },
  { key: "notifyFailing", name: "bot 一直失敗時通知我", hint: "連續失敗 5 次才通知一次" },
];

async function load() {
  const p = await store.loadPrefs();
  if (!p) return;
  configPath.value = p.configPath;
  saved.value = { autostart: p.autostart, notifyFailing: p.notifyFailing };
  undo();
}
function undo() {
  Object.assign(form, saved.value);
  done.value = false;
}
async function save() {
  if (!dirty.value) return;
  const ok = await store.savePrefs(saved.value, form);
  if (!ok) return;
  saved.value = { ...form };
  done.value = true;
}
function close() {
  if (dirty.value) leaving.value = true;
  else hide();
}
function hide() {
  leaving.value = false;
  undo();
  void getCurrentWindow().hide();
}
function onKey(e: KeyboardEvent) {
  if (e.key === "Escape") close();
  else if (e.ctrlKey && e.key.toLowerCase() === "s") void save();
}

onMounted(async () => {
  window.addEventListener("keydown", onKey);
  await getCurrentWindow().listen("ask-close", close);
  await getCurrentWindow().listen("prefs-open", () => dirty.value || void load());
  await load();
});
onUnmounted(() => window.removeEventListener("keydown", onKey));
</script>

<template>
  <div class="winframe">
    <AppTooltip />
    <ToastPop />
    <AppTitlebar title="程式設定" child @close="close" />
    <div class="content scroll">
      <div class="card">
        <div v-for="s in SWITCHES" :key="s.key" class="row wide">
          <div>
            <div class="row-name">{{ s.name }}</div>
            <div class="row-hint">{{ s.hint }}</div>
          </div>
          <button class="switch" role="switch" :class="{ on: form[s.key] }" :aria-checked="form[s.key]" :aria-label="s.name" @click="(form[s.key] = !form[s.key]), (done = false)"></button>
        </div>
        <div class="row wide">
          <div>
            <div class="row-name">紀錄資料夾</div>
            <div class="row-hint">每隻 bot 一個檔，超過 5 MB 自動換新檔</div>
          </div>
          <button class="btn" @click="store.openLogsDir()">開啟</button>
        </div>
        <div class="row wide">
          <div class="path">
            <div class="row-name">設定檔</div>
            <div class="row-hint">{{ configPath }}</div>
          </div>
        </div>
      </div>
    </div>
    <SaveBar :dirty="dirty" :leaving="leaving" :note="dirty ? '還沒儲存' : done ? '已儲存' : ''" @save="save" @undo="undo" @discard="hide" @stay="leaving = false" />
  </div>
</template>

<style scoped>
.content {
  flex: 1;
  padding: 16px calc(16px - var(--scrollbar)) 16px 16px;
}
.wide {
  grid-template-columns: 1fr auto;
}
/* Inside the tokens in the file: the path can be copied. */
.path .row-hint {
  overflow-wrap: anywhere;
  user-select: text;
  cursor: text;
}
</style>
