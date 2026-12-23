<script setup lang="ts">
import { computed, ref, watch } from "vue";
import LogCard from "./LogCard.vue";
import { useBotsStore } from "../stores/bots";
import { duration, explain, groupOf, isLive, stateText } from "../status";
import type { BotSpec, Span } from "../types";

const props = defineProps<{ bot: BotSpec; now: number }>();
const store = useBotsStore();

const status = computed(() => store.statuses[props.bot.id]);
const kind = computed(() => status.value?.state.kind ?? "stopped");
const live = computed(() => isLive(status.value));
const busy = computed(() => kind.value === "stopping");
const uptime = computed(() => {
  const s = status.value?.state;
  return s?.kind === "running" ? `已經 ${duration(props.now - s.since_ms)}` : "";
});
const cause = computed(() =>
  status.value?.last_error && groupOf(status.value, props.now) === "trouble" ? explain(status.value, store.logs[props.bot.id] ?? []) : null,
);

// The last 24 hours as a strip.
const DAY = 86_400_000;
const spans = ref<Span[]>([]);
const minute = computed(() => Math.floor(props.now / 60_000));
watch([kind, minute], async () => (spans.value = await store.history(props.bot.id)), { immediate: true });
const strip = computed(() => {
  const from = props.now - DAY;
  const at = (ms: number) => (Math.min(Math.max(ms - from, 0), DAY) / DAY) * 100;
  return spans.value.map((s) => ({ up: s.up, left: at(s.from), width: at(s.to) - at(s.from) }));
});
const hours = computed(() =>
  [24, 18, 12, 6].map((ago) => {
    const d = new Date(props.now - ago * 3_600_000);
    return `${ago === 24 ? "昨天 " : ""}${String(d.getHours()).padStart(2, "0")}:${String(d.getMinutes()).padStart(2, "0")}`;
  }),
);
</script>

<template>
  <section class="card hero">
    <div class="top">
      <div class="grow">
        <h1 class="ell">{{ bot.name }}</h1>
        <div class="now" :class="groupOf(status, now)">
          <span class="dot"></span>
          <b>{{ stateText(status, now) }}</b>
          <span v-if="uptime">{{ uptime }}</span>
          <span v-if="status?.restarts">自動重開過 {{ status.restarts }} 次</span>
        </div>
      </div>
      <button class="btn" @click="store.openBotWindow(bot.id)">設定</button>
      <button class="btn" :class="{ primary: status?.needs_restart }" :disabled="!live || busy" @click="store.restart(bot.id)">重開</button>
      <button v-if="live || busy" class="btn" :disabled="busy" @click="store.stop(bot.id)">停止</button>
      <button v-else class="btn primary" @click="store.start(bot.id)">啟動</button>
    </div>
    <div class="strip" data-tip="過去 24 小時：藍色是執行中，紅色是出錯後等待重開">
      <i v-for="(s, i) in strip" :key="i" :class="{ bad: !s.up }" :style="{ left: `${s.left}%`, width: `${s.width}%` }"></i>
    </div>
    <div class="hours"><span v-for="(h, i) in hours" :key="h" :style="{ left: `${i * 25}%` }">{{ h }}</span><span>現在</span></div>
  </section>

  <div v-if="status?.problems" class="alert">
    <span class="grow"><b>還有 {{ status.problems }} 項設定要填</b>{{ live ? "填好並重開後才會生效" : "填好後就能啟動" }}</span>
    <button class="btn" @click="store.openBotWindow(bot.id)">去填</button>
  </div>
  <div v-else-if="cause" class="alert">
    <span class="grow"><b>{{ cause.title }}</b>{{ cause.help }}</span>
    <button v-if="cause.settings" class="btn" @click="store.openBotWindow(bot.id)">去改</button>
  </div>
  <div v-else-if="status?.needs_restart" class="alert calm">
    <span class="grow"><b>設定改過了</b>重開後才會用新的設定</span>
  </div>

  <LogCard title="紀錄" :bots="[bot]" />
</template>

<style scoped>
.hero {
  flex: none;
  padding: 18px 18px 14px;
}
.top {
  display: flex;
  align-items: center;
  gap: 8px;
}
h1 {
  font-size: 27px;
  line-height: 1.3;
  color: var(--text-strong);
}
.now {
  display: flex;
  align-items: center;
  gap: 8px;
  color: var(--text-dim);
}
.now b {
  color: var(--text-strong);
}
.now.trouble b {
  color: var(--bad);
}
.dot {
  flex: none;
  width: 9px;
  height: 9px;
  background: var(--accent);
  border-radius: 50%;
}
.trouble .dot {
  background: var(--bad);
}
.stopped .dot {
  background: var(--switch-off);
}
.strip {
  position: relative;
  height: 6px;
  margin-top: 18px;
  overflow: hidden;
  background: var(--line);
  border-radius: 3px;
}
.strip i {
  position: absolute;
  top: 0;
  bottom: 0;
  min-width: 2px;
  background: color-mix(in srgb, var(--accent) 62%, var(--card));
}
.strip i.bad {
  background: var(--bad);
}
/* Each label stands exactly at its hour on the strip. */
.hours {
  position: relative;
  height: 19px;
  margin-top: 6px;
  font-size: 12.5px;
  color: var(--text-dim);
}
.hours span {
  position: absolute;
  transform: translateX(-50%);
}
.hours span:first-child {
  transform: none;
}
.hours span:last-child {
  right: 0;
  transform: none;
}
.alert {
  flex: none;
  display: flex;
  align-items: center;
  gap: 12px;
  padding: 11px 18px;
  background: var(--bad-bg);
  border-radius: var(--radius-lg);
}
.alert.calm {
  background: var(--card);
}
.alert b {
  display: block;
  color: var(--text-strong);
}
</style>
