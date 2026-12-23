<script setup lang="ts">
import { computed } from "vue";
import BotName from "./BotName.vue";
import GearIcon from "./GearIcon.vue";
import ToggleSwitch from "./ToggleSwitch.vue";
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
    <div class="auto">
      <span class="grow">開啟程式時自動啟動</span>
      <ToggleSwitch label="開啟程式時自動啟動" :model-value="bot.autostart" @update:model-value="store.setAutostart(bot, $event)" />
    </div>
    <p v-if="help" class="help">{{ help }}</p>
    <div class="lines scroll lane">
      <div v-for="l in lines" :key="l.seq" class="line" :class="{ bad: l.bad, host: l.stream === 'system' }">
        <span class="time">{{ stamp(l.ts) }}</span>
        <span class="text">{{ l.line }}</span>
      </div>
    </div>
    <button class="btn settings" data-tip="設定" aria-label="設定" @click="store.openBotWindow(bot.id)"><GearIcon /></button>
  </section>
</template>

<style scoped>
.panel {
  position: relative;
  flex: none;
  width: 590px;
  display: flex;
  flex-direction: column;
}
.top {
  flex: none;
  display: flex;
  align-items: center;
  gap: 8px;
  height: 68px;
  padding: 0 16px 0 20px;
  border-bottom: 1px solid var(--line);
}
.auto {
  flex: none;
  height: 54px;
  display: flex;
  align-items: center;
  padding: 0 16px 0 20px;
  font-weight: 600;
  color: var(--text-strong);
  border-bottom: 1px solid var(--line);
}
.top :deep(.lamp) {
  margin-right: 10px;
}
.top :deep(b) {
  font-size: 18px;
}
.top :deep(.trouble) {
  font-size: 13.5px;
}
/* Every wording has two characters, so none moves. */
.btn {
  width: 62px;
  height: 34px;
  padding: 0;
  font-size: 15px;
}
/* Floats over the log, on the line of the buttons under the list. */
.settings {
  position: absolute;
  right: 16px;
  bottom: 12px;
  width: 40px;
  height: 40px;
  display: grid;
  place-items: center;
  background: var(--item);
  border-radius: var(--radius-pill);
  box-shadow: var(--shadow-float);
}
.settings:hover:not(:disabled) {
  background: var(--item-on);
}
.help {
  flex: none;
  padding: 10px 16px 0 20px;
  font-size: 14px;
  color: var(--text-dim);
}
.lines {
  flex: 1;
  /* The last line can be scrolled clear of the floating button. */
  padding: 8px 0 62px;
  user-select: text;
  cursor: text;
}
.lines::-webkit-scrollbar-track {
  margin-block: 8px;
}
.line {
  display: grid;
  grid-template-columns: 80px 1fr;
  padding: 5px 4px 4px 20px;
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
