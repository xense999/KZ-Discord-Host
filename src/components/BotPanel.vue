<script setup lang="ts">
import { computed } from "vue";
import BotName from "./BotName.vue";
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

const lines = computed(() =>
  all.value
    .map((l) => ({ ...l, bad: isError(l) }))
    .filter((l) => l.bad || !store.onlyErrors)
    .reverse(),
);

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
      <button class="btn primary" @click="store.openBotWindow(bot.id)">設定</button>
    </header>
    <div class="tools">
      <b class="grow">紀錄</b>
      <button class="btn" :class="{ on: store.onlyErrors }" :aria-pressed="store.onlyErrors" @click="store.onlyErrors = !store.onlyErrors">只看錯誤</button>
      <button class="btn" @click="store.openLogFile(bot.id)">開啟紀錄檔</button>
    </div>
    <p v-if="help" class="help">{{ help }}</p>
    <div class="lines scroll lane">
      <div v-for="l in lines" :key="l.seq" class="line" :class="{ bad: l.bad, host: l.stream === 'system' }">
        <span class="time">{{ stamp(l.ts) }}</span>
        <span class="text">{{ l.line }}</span>
      </div>
      <p v-if="!lines.length" class="empty">{{ all.length ? "沒有錯誤" : "啟動後才有紀錄" }}</p>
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
.tools {
  flex: none;
  display: flex;
  align-items: center;
  gap: 8px;
  padding: 0 20px 0 24px;
}
/* 16 + a card of the list + 16: its middle is on the line of the first card. */
.top {
  height: 96px;
  border-bottom: 1px solid var(--line);
}
.top :deep(.lamp) {
  margin-right: 10px;
}
.top :deep(b) {
  font-size: 20px;
}
.top :deep(.trouble) {
  font-size: 14px;
}
.top .btn {
  height: 36px;
  min-width: 64px;
}
.tools {
  height: 60px;
}
.tools .btn {
  height: 32px;
}
.help {
  flex: none;
  margin: 0 20px 10px 24px;
  font-size: 14px;
  color: var(--text-dim);
}
.lines {
  flex: 1;
  padding-bottom: 8px;
  user-select: text;
  cursor: text;
}
.lines::-webkit-scrollbar-track {
  margin-block: 0 8px;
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
