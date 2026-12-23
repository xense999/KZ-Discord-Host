<script setup lang="ts">
import { computed, reactive, ref, watch } from "vue";
import { open } from "@tauri-apps/plugin-dialog";
import { useBotsStore } from "../stores/bots";
import type { Page } from "../stores/bots";
import type { BotSpec, EnvVar } from "../types";

const props = defineProps<{ page: Extract<Page, { kind: "edit" }> }>();
const store = useBotsStore();

const draft = props.page.draft;
const form = reactive<BotSpec>({ ...draft, env: draft.env.map((e) => ({ ...e })) });
const revealed = ref<boolean[]>(draft.env.map(() => false));

const saved = JSON.stringify(form);
watch(form, () => (store.editDirty = JSON.stringify(form) !== saved));

function leave() {
  if (store.mayLeaveEdit()) store.home();
}

const missingSecrets = computed(() => form.env.filter((e) => e.name.trim() && !e.value).map((e) => e.name.trim()));

async function pickExe() {
  const file = await open({ multiple: false, filters: [{ name: "執行檔", extensions: ["exe"] }], title: "選擇 bot 執行檔" });
  if (typeof file === "string") form.exe = file;
}

function addEnv() {
  form.env.push({ name: "", value: "", secret: true });
  revealed.value.push(false);
}

function removeEnv(i: number) {
  form.env.splice(i, 1);
  revealed.value.splice(i, 1);
}

async function save() {
  if (!form.name.trim()) return void (store.error = "名稱不可為空");
  if (!form.exe.trim()) return void (store.error = "執行檔不可為空");
  // Every value is treated as secret (masked in the UI); there is no per-row switch.
  const env: EnvVar[] = form.env.filter((e) => e.name.trim()).map((e) => ({ ...e, name: e.name.trim(), secret: true }));
  // Arguments and working directory are not editable here (exe bots only);
  // values that came from bot.toml ride along unchanged in `form`.
  const spec: BotSpec = { ...form, name: form.name.trim(), exe: form.exe.trim(), env };
  const stored = await store.upsert(spec);
  if (!stored) return;
  await store.select(stored.id);
  store.home();
}
</script>

<template>
  <section class="card page">
    <div class="card-head">
      <button class="back" data-tip="不儲存，回到清單" aria-label="返回" @click="leave">
        <svg viewBox="0 0 12 12" width="14" height="14" aria-hidden="true">
          <path d="M7.5 2.5 4 6l3.5 3.5" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round" />
        </svg>
      </button>
      <span class="bar title">{{ page.title }}</span>
    </div>

    <div class="set-scroll well">
      <p v-if="missingSecrets.length" class="warn">還要填：{{ missingSecrets.join("、") }}</p>

      <div class="grp">基本</div>
      <div class="set-card raised">
        <div class="set-row">
          <span class="set-title fixed">名稱</span>
          <input v-model="form.name" type="text" class="path-input" placeholder="顯示在清單上的名字" spellcheck="false" />
          <span class="set-title">隨程式啟動</span>
          <button
            class="pill-switch"
            role="switch"
            :class="{ on: form.autostart }"
            :aria-checked="form.autostart"
            :data-tip="form.autostart ? '隨程式啟動：開' : '隨程式啟動：關'"
            @click="form.autostart = !form.autostart"
          >
            <span class="pill-knob"></span>
          </button>
        </div>
      </div>
      <div class="set-card raised">
        <div class="set-row">
          <span class="set-title fixed">執行檔</span>
          <input v-model="form.exe" type="text" class="path-input" placeholder="C:\bots\my-bot\bot.exe" spellcheck="false" />
          <button class="btn-browse" @click="pickExe">瀏覽</button>
        </div>
      </div>

      <div class="grp">
        <span data-tip="token 之類的設定放這裡；值平常以圓點遮住，按「顯示」才看得到">環境變數</span>
        <span class="spacer"></span>
        <button class="icon-btn" data-tip="新增一列" aria-label="新增一列" @click="addEnv">
          <svg viewBox="0 0 12 12" width="12" height="12" aria-hidden="true">
            <path d="M6 2v8M2 6h8" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" />
          </svg>
        </button>
      </div>
      <template v-for="(e, i) in form.env" :key="i">
        <div class="set-card raised path-row env">
          <input v-model="e.name" type="text" class="path-input env-name" placeholder="名稱" spellcheck="false" />
          <input
            v-model="e.value"
            :type="revealed[i] ? 'text' : 'password'"
            class="path-input"
            :placeholder="e.description || '值'"
            autocomplete="off"
            spellcheck="false"
          />
          <button class="btn-browse" @click="revealed[i] = !revealed[i]">{{ revealed[i] ? "隱藏" : "顯示" }}</button>
          <button class="btn-browse danger" data-tip="刪除這一列" @click="removeEnv(i)">刪除</button>
        </div>
      </template>
    </div>

    <div class="foot">
      <button data-tip="不儲存，回到清單" @click="leave">返回</button>
      <button class="primary" @click="save">儲存</button>
    </div>
  </section>
</template>

<style scoped>
.page {
  flex: 1;
  min-width: 0;
  display: flex;
  flex-direction: column;
}
/* Fixed bottom bar, same as the list card's 匯入／新增 footer so both cards end on one line. */
.foot {
  flex: none;
  display: flex;
  gap: var(--sp-2);
  padding: var(--sp-3) var(--sp-4);
  border-top: 0.5px solid var(--border);
}
.foot button {
  flex: 1;
}
/* Icon-only buttons (back arrow, add row); same look as the title bar's gear, no border. */
.back,
.icon-btn {
  width: 32px;
  height: 32px;
  padding: 0;
  flex: none;
  color: var(--text-dim);
  background: transparent;
  border: none;
  border-radius: var(--radius-xs);
}
.icon-btn {
  width: 28px;
  height: 28px;
}
.back {
  margin-left: -8px;
}
.back:hover:not(:disabled),
.icon-btn:hover:not(:disabled) {
  color: var(--text);
  background: var(--hover);
}
.title {
  display: flex;
  align-items: center;
  gap: var(--sp-2);
}
.warn {
  font-size: 14px;
  font-weight: 600;
  color: var(--warn);
}
.env-name {
  flex: 0 0 150px;
}
.btn-browse.danger:hover:not(:disabled) {
  color: var(--danger);
  background: var(--danger-soft);
}
</style>
