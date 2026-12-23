<script setup lang="ts">
import { computed } from "vue";
import { LOG_RING, useBotsStore } from "../stores/bots";
import { isError } from "../status";
import type { BotSpec } from "../types";

/** The log of one bot, or of several mixed together. Newest line first. */
const props = defineProps<{ title: string; bots: BotSpec[] }>();
const store = useBotsStore();
const mixed = computed(() => props.bots.length > 1);

const lines = computed(() => {
  const all = props.bots.flatMap((b) => (store.logs[b.id] ?? []).map((l) => ({ ...l, bot: b.name, bad: isError(l) })));
  if (mixed.value) all.sort((a, b) => (a.ts === b.ts ? a.seq - b.seq : a.ts < b.ts ? -1 : 1));
  return (store.onlyErrors ? all.filter((l) => l.bad) : all).slice(-LOG_RING).reverse();
});
const any = computed(() => props.bots.some((b) => store.logs[b.id]?.length));

const today = new Date();
const dayOf = (d: Date) => `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, "0")}-${String(d.getDate()).padStart(2, "0")}`;
function stamp(ts: string): string {
  return ts.startsWith(dayOf(today)) ? ts.slice(11, 19) : `${ts.slice(5, 10).replace("-", "/")} ${ts.slice(11, 16)}`;
}
</script>

<template>
  <section class="card logs">
    <div class="card-head">
      <span class="grow ell">{{ title }}</span>
      <button class="btn" :class="{ on: store.onlyErrors }" :aria-pressed="store.onlyErrors" @click="store.onlyErrors = !store.onlyErrors">只看錯誤</button>
      <button v-if="mixed" class="btn" @click="store.openLogsDir()">開啟紀錄資料夾</button>
      <button v-else class="btn" @click="store.openLogFile(bots[0].id)">開啟紀錄檔</button>
    </div>
    <div class="lines scroll">
      <div v-for="l in lines" :key="l.seq" class="line" :class="{ bad: l.bad, host: l.stream === 'system', mixed }">
        <span class="time">{{ stamp(l.ts) }}</span>
        <b v-if="mixed" class="ell">{{ l.bot }}</b>
        <span class="text">{{ l.line }}</span>
      </div>
      <p v-if="!lines.length" class="empty">{{ any ? "沒有錯誤" : "啟動後才有紀錄" }}</p>
    </div>
  </section>
</template>

<style scoped>
.logs {
  flex: 1;
  min-height: 0;
  display: flex;
  flex-direction: column;
}
.lines {
  flex: 1;
  padding: 2px 0 10px;
  user-select: text;
  cursor: text;
}
.line {
  display: grid;
  grid-template-columns: 84px 1fr;
  padding: 5px calc(18px - var(--scrollbar)) 5px 18px;
  font-size: 14px;
}
.line.mixed {
  grid-template-columns: 84px 120px 1fr;
}
.line b {
  padding-right: 12px;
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
