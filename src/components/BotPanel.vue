<script setup lang="ts">
import { computed, ref } from "vue";
import BotName from "./BotName.vue";
import ToggleButton from "./ToggleButton.vue";
import { useBotsStore } from "../stores/bots";
import { isError, isLive, troubleOf } from "../status";
import type { BotSpec } from "../types";

/** The right half of the opened window: what can be done with one bot, and its log (newest first). */
const props = defineProps<{ bot: BotSpec; now: number }>();
const store = useBotsStore();

const status = computed(() => store.statuses[props.bot.id]);
const live = computed(() => isLive(status.value));
const stopping = computed(() => status.value?.state.kind === "stopping");
const all = computed(() => store.logs[props.bot.id] ?? []);
const help = computed(() => {
  const trouble = troubleOf(status.value, all.value, props.now);
  if (trouble) return trouble.help;
  return status.value?.needs_restart ? "設定改過了，重開後才會用新的設定" : "";
});

// Removing takes a second click within 3 s.
const sure = ref(false);
function remove() {
  if (sure.value) return void store.remove(props.bot.id);
  sure.value = true;
  window.setTimeout(() => (sure.value = false), 3000);
}

const lines = computed(() => all.value.map((l) => ({ ...l, bad: isError(l) })).reverse());

const dayOf = (d: Date) => `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, "0")}-${String(d.getDate()).padStart(2, "0")}`;
const today = computed(() => dayOf(new Date(props.now)));
function stamp(ts: string): string {
  return ts.startsWith(today.value) ? ts.slice(11, 19) : `${ts.slice(5, 10).replace("-", "/")} ${ts.slice(11, 16)}`;
}
</script>

<template>
  <section class="card panel">
    <header class="top">
      <BotName :bot="bot" :now="now" />
      <button v-if="live || stopping" class="btn" :disabled="stopping" @click="store.stop(bot.id)">停止</button>
      <button v-else class="btn" @click="store.start(bot.id)">啟動</button>
      <button class="btn" :disabled="!live" @click="store.restart(bot.id)">重開</button>
    </header>
    <div class="edit">
      <span class="name" data-tip="開啟久世 Discord Host 時一起啟動">自動啟動</span>
      <ToggleButton label="自動啟動" :model-value="bot.autostart" @update:model-value="store.setAutostart(bot, $event)" />
      <span class="grow"></span>
      <span class="sep"></span>
      <button class="plain" @click="store.openBotWindow(bot.id)">設定</button>
      <button class="plain remove" :class="{ sure }" data-tip="按兩次才會移除；bot 的檔案不會刪" @click="remove">{{ sure ? "確定" : "移除" }}</button>
    </div>
    <p v-if="help" class="help">{{ help }}</p>
    <div class="lines scroll lane">
      <div v-for="l in lines" :key="l.seq" class="line" :class="{ bad: l.bad, host: l.stream === 'system' }">
        <span class="time">{{ stamp(l.ts) }}</span>
        <span class="text">{{ l.line }}</span>
      </div>
    </div>
  </section>
</template>

<style scoped>
.panel {
  flex: none;
  width: 528px;
  display: flex;
  flex-direction: column;
}
.top,
.edit {
  flex: none;
  display: flex;
  align-items: center;
  gap: 8px;
  padding: 0 20px 0 24px;
}
.top {
  height: 72px;
  border-bottom: 1px solid var(--line);
}
.top :deep(.lamp) {
  margin-right: 10px;
}
.top :deep(b) {
  font-size: 18px;
}
.top :deep(.trouble) {
  font-size: 14px;
}
/* The size of v1.0.0; every wording has two characters, so none moves. */
.btn {
  width: 64px;
  padding: 0;
  font-size: 16px;
}
.edit {
  height: 56px;
  border-bottom: 1px solid var(--line);
}
.sep {
  width: 1px;
  height: 22px;
  background: var(--line-strong);
}
/* Text only, as in v1.0.0. */
.plain {
  flex: none;
  width: 54px;
  height: 28px;
  font-size: 15px;
  font-weight: 500;
  text-align: center;
  color: var(--text-dim);
  border-radius: var(--radius-sm);
}
.plain:hover {
  color: var(--text-strong);
  background: var(--hover);
}
.remove:hover,
.remove.sure {
  color: var(--bad);
  background: var(--bad-bg);
}
.name {
  font-size: 16px;
  font-weight: 600;
  color: var(--text-strong);
}
.help {
  flex: none;
  padding: 12px 20px 0 24px;
  font-size: 14px;
  color: var(--text-dim);
}
.lines {
  flex: 1;
  padding: 10px 0;
  user-select: text;
  cursor: text;
}
.lines::-webkit-scrollbar-track {
  margin-block: 8px;
}
.line {
  display: grid;
  grid-template-columns: 84px 1fr;
  padding: 5px 8px 5px 24px;
  font-size: 14px;
}
.line:hover {
  background: var(--hover);
}
.time,
.host .text {
  color: var(--text-dim);
}
.bad .text {
  color: var(--bad);
}
.text {
  min-width: 0;
  white-space: pre-wrap;
  overflow-wrap: anywhere;
}
</style>
