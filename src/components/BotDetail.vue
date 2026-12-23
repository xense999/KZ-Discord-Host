<script setup lang="ts">
import { computed, nextTick, onMounted, ref, watch } from "vue";
import { useBotsStore } from "../stores/bots";
import { statusText, useNow } from "../status";
import type { BotSpec, BotState } from "../types";

const props = defineProps<{ bot: BotSpec }>();
const store = useBotsStore();
const now = useNow();

const status = computed(() => store.statuses[props.bot.id]);
const state = computed<BotState>(() => status.value?.state ?? { kind: "stopped" });
const lines = computed(() => store.logs[props.bot.id] ?? []);
const stopped = computed(() => state.value.kind === "stopped");
const busy = computed(() => state.value.kind === "stopping");
// Details that do not fit in the heading.
const stateTip = computed(() => {
  const restarts = status.value?.restarts ?? 0;
  return [
    status.value?.last_error,
    state.value.kind === "running" && `pid ${state.value.pid}`,
    restarts > 0 && `已自動重開 ${restarts} 次`,
  ].filter(Boolean).join(" · ");
});

function edit() {
  store.edit(`編輯「${props.bot.name}」`, JSON.parse(JSON.stringify(props.bot)));
}

// Removing needs a second click within 3 s; no native confirm dialog.
const armed = ref(false);
let disarm: number | undefined;
function remove() {
  if (!armed.value) {
    armed.value = true;
    disarm = window.setTimeout(() => (armed.value = false), 3000);
    return;
  }
  window.clearTimeout(disarm);
  void store.remove(props.bot.id);
}

// Follow new lines unless the user scrolled up to read.
const logEl = ref<HTMLElement | null>(null);
const follow = ref(true);
function onScroll() {
  const el = logEl.value;
  if (el) follow.value = el.scrollHeight - el.scrollTop - el.clientHeight < 24;
}
async function toBottom() {
  await nextTick();
  logEl.value?.scrollTo({ top: logEl.value.scrollHeight });
}
watch(
  () => lines.value.length,
  () => follow.value && toBottom(),
);
onMounted(toBottom);

function timeOnly(ts: string): string {
  return ts.length >= 19 ? ts.slice(11, 19) : ts;
}
</script>

<template>
  <section class="card detail">
    <div class="card-head">
      <span class="bar name"><span class="name-text">{{ bot.name }}</span></span>
      <span class="dot" :class="`dot-${state.kind}`"></span>
      <span class="state" :data-tip="stateTip || undefined">
        {{ statusText(status, now) }}
      </span>
      <div class="spacer"></div>
      <button v-if="stopped" class="primary sm" @click="store.start(bot.id)">啟動</button>
      <template v-else>
        <button class="sm" :disabled="busy" @click="store.stop(bot.id)">停止</button>
        <button class="sm" :class="{ primary: status?.needs_restart }" :disabled="busy" @click="store.restart(bot.id)">重開</button>
      </template>
    </div>

    <div class="well body">
      <div class="raised auto">
        <span class="auto-text">
          <span class="auto-title">隨程式啟動</span>
          <span class="exe mono" :data-tip="bot.exe">{{ bot.exe }}</span>
        </span>
        <button class="switch" role="switch" :class="{ on: bot.autostart }" :aria-checked="bot.autostart" @click="store.setAutostart(bot, !bot.autostart)"></button>
        <span class="sep"></span>
        <button class="plain sm" @click="edit">編輯</button>
        <button class="plain sm danger" :class="{ armed }" @click="remove">{{ armed ? "再按一次移除" : "移除" }}</button>
      </div>

      <div class="grp">
        紀錄
        <span class="spacer"></span>
        <button class="plain sm" data-tip="用記事本之類的程式開啟這隻 bot 的完整紀錄" @click="store.openLogFile(bot.id)">開啟紀錄檔</button>
      </div>
      <div ref="logEl" class="log mono" @scroll="onScroll">
        <p v-if="lines.length === 0" class="log-empty">還沒有輸出。</p>
        <div v-for="(l, i) in lines" :key="i" class="line" :class="`s-${l.stream}`">
          <span class="ts">{{ timeOnly(l.ts) }}</span>
          <span class="txt">{{ l.line }}</span>
        </div>
      </div>
      <button v-if="!follow" class="plain sm jump" @click="(follow = true), toBottom()">跳到最新</button>
    </div>
  </section>
</template>

<style scoped>
.detail {
  position: relative;
  flex: 1;
  min-width: 0;
  display: flex;
  flex-direction: column;
}
.name {
  flex: 0 1 auto;
  min-width: 0;
  display: flex;
  align-items: center;
  gap: var(--sp-2);
}
.name-text {
  padding-block: 4px;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}
/* A long state gives way before the bot's name does. */
.state {
  flex: 0 100 auto;
  min-width: 0;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
  font-size: 14px;
  font-weight: 500;
  color: var(--text-dim);
}
.card-head > button,
.card-head > .dot {
  flex: none;
}
.card-head > .spacer {
  flex: 1 0 0;
}
.card-head .dot {
  margin-left: var(--sp-2);
}

.body {
  display: flex;
  flex-direction: column;
  gap: 10px;
  padding: 10px;
}
.auto {
  display: flex;
  align-items: center;
  gap: var(--sp-2);
  padding: 7px 10px 7px 14px;
}
.auto-text {
  flex: 1;
  min-width: 0;
  display: flex;
  flex-direction: column;
}
.auto-title {
  font-size: 15px;
  font-weight: 600;
  line-height: 22px;
  color: var(--text-strong);
}
.exe {
  font-size: 13px;
  line-height: 18px;
  color: var(--text-faint);
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}
.sep {
  width: 1px;
  height: 22px;
  margin: 0 var(--sp-1);
  background: var(--border-strong);
}

.log {
  flex: 1;
  min-height: 0;
  overflow-y: auto;
  padding: var(--sp-3) var(--sp-4);
  font-size: 13px;
  line-height: 1.6;
  background: var(--s-2);
  border: 1px solid var(--border);
  border-radius: var(--radius-row);
  user-select: text;
  cursor: text;
}
.log-empty {
  color: var(--text-faint);
}
.line {
  display: flex;
  gap: var(--sp-3);
}
.ts {
  flex: none;
  color: var(--text-faint);
}
.txt {
  min-width: 0;
  white-space: pre-wrap;
  word-break: break-all;
  color: var(--text);
}
/* Muted, not red: many bots write ordinary messages to stderr. */
.s-stderr .txt {
  color: color-mix(in srgb, var(--warn) 45%, var(--text));
}
.s-system .txt {
  color: var(--text-faint);
}
.jump {
  position: absolute;
  right: 24px;
  bottom: 20px;
  background: var(--float);
  border: 1px solid var(--control-border);
}
</style>
