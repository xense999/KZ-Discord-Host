<script setup lang="ts">
import { computed } from "vue";
import { useBotsStore } from "../stores/bots";
import { GROUP_NAMES, briefText, groupOf, isLive, type Group } from "../status";

const props = defineProps<{ now: number }>();
const store = useBotsStore();

/** Bots by state, the ones that need the user first; empty groups are left out. */
const groups = computed(() =>
  (Object.keys(GROUP_NAMES) as Group[])
    .map((key) => ({ key, bots: store.bots.filter((b) => groupOf(store.statuses[b.id], props.now) === key) }))
    .filter((g) => g.bots.length),
);
</script>

<template>
  <nav class="nav">
    <div class="bots scroll">
      <template v-for="g in groups" :key="g.key">
        <div class="cap" :class="g.key">{{ GROUP_NAMES[g.key] }}<span>{{ g.bots.length }}</span></div>
        <div v-for="b in g.bots" :key="b.id" class="item" :class="[g.key, { on: store.page === 'bot' && b.id === store.selectedId }]">
          <button class="pick" @click="store.select(b.id)">
            <span class="name ell">{{ b.name }}</span>
            <span class="brief ell">{{ briefText(store.statuses[b.id], now) }}</span>
          </button>
          <button
            class="switch"
            role="switch"
            :class="{ on: isLive(store.statuses[b.id]) }"
            :aria-checked="isLive(store.statuses[b.id])"
            :aria-label="`執行 ${b.name}`"
            :data-tip="isLive(store.statuses[b.id]) ? '停止' : '啟動'"
            :disabled="store.statuses[b.id]?.state.kind === 'stopping'"
            @click="store.toggle(b.id)"
          ></button>
        </div>
      </template>
    </div>
    <hr />
    <button class="foot" @click="store.openBotWindow(null)">加入 bot</button>
    <button class="foot" :class="{ on: store.page === 'logs' }" @click="store.page = 'logs'">全部紀錄</button>
    <button class="foot" @click="store.openSettings()">程式設定</button>
  </nav>
</template>

<style scoped>
.nav {
  flex: none;
  width: 248px;
  display: flex;
  flex-direction: column;
  gap: 4px;
  padding: 12px;
  background: var(--side);
}
/* Between the list, which scrolls, and the buttons, which never move. */
hr {
  flex: none;
  width: 100%;
  margin: 4px 0;
  border: 0;
  border-top: 1px solid var(--line);
}
.bots {
  flex: 1;
  margin-right: calc(-1 * var(--scrollbar));
  display: flex;
  flex-direction: column;
  gap: 2px;
}
.cap {
  flex: none;
  display: flex;
  align-items: baseline;
  gap: 7px;
  padding: 14px 14px 4px;
  font-size: 13.5px;
  font-weight: 700;
  color: var(--text-dim);
}
.cap:first-child {
  padding-top: 2px;
}
.cap span {
  font-weight: 400;
}
.item {
  flex: none;
  display: flex;
  align-items: center;
  gap: 10px;
  padding-right: 12px;
  border-radius: 12px;
  transition: background 0.15s ease;
}
.item:hover {
  background: var(--hover);
}
.item.on {
  background: var(--card);
}
.pick {
  flex: 1;
  min-width: 0;
  padding: 9px 0 9px 14px;
  border-radius: 12px;
}
.name,
.brief {
  display: block;
}
.name {
  font-size: 16px;
  font-weight: 700;
  color: var(--text-strong);
}
.item.stopped:not(.on) .name {
  color: var(--text-dim);
}
.brief {
  font-size: 13px;
  line-height: 1.35;
  color: var(--text-dim);
}
.cap.trouble,
.item.trouble .brief {
  color: var(--bad);
}
.item.trouble .brief {
  font-weight: 600;
}
.foot {
  flex: none;
  height: 38px;
  padding: 0 14px;
  font-weight: 600;
  color: var(--text-dim);
  border-radius: var(--radius);
}
.foot:hover {
  color: var(--text-strong);
  background: var(--hover);
}
.foot.on {
  color: var(--text-strong);
  background: var(--card);
}
</style>
