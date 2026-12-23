<script setup lang="ts">
import { computed, onMounted, ref, watch } from "vue";
import AppTitlebar from "./components/AppTitlebar.vue";
import AppTooltip from "./components/AppTooltip.vue";
import BotList from "./components/BotList.vue";
import BotPanel from "./components/BotPanel.vue";
import GearIcon from "./components/GearIcon.vue";
import ToastPop from "./components/ToastPop.vue";
import { growWindow, shrinkWindow } from "./unfold";
import { useNow } from "./status";
import { useBotsStore } from "./stores/bots";

const store = useBotsStore();
const now = useNow();
onMounted(() => store.init());

// One at a time, or fast clicks would mix two size changes. When closing, the
// panel stays until the window is narrow, so no empty right half shows.
const panelId = ref<string | null>(null);
const panelBot = computed(() => store.bots.find((b) => b.id === panelId.value));
async function fit() {
  if (store.selectedId) {
    panelId.value = store.selectedId;
    await growWindow();
  } else {
    await shrinkWindow();
    panelId.value = null;
  }
}
let turn = Promise.resolve();
watch(
  () => store.selectedId,
  () => (turn = turn.catch(() => {}).then(fit)),
);
</script>

<template>
  <div class="winframe">
    <AppTooltip />
    <ToastPop />
    <AppTitlebar title="久世 Discord Host">
      <button class="gear" data-tip="程式設定" aria-label="程式設定" @click="store.openSettings()">
        <GearIcon />
      </button>
    </AppTitlebar>

    <div v-if="store.startupNotice" class="notice">
      <span class="grow">設定檔讀取失敗，這次以空白設定啟動。{{ store.startupNotice }}</span>
      <button class="btn" @click="store.startupNotice = null">知道了</button>
    </div>

    <main class="body">
      <BotList :now="now" />
      <BotPanel v-if="panelBot" :key="panelBot.id" :bot="panelBot" :now="now" />
    </main>
  </div>
</template>

<style scoped>
.gear {
  flex: none;
  width: 32px;
  height: 32px;
  margin: 0 8px 0 -8px;
  display: grid;
  place-items: center;
  color: var(--text-dim);
  border-radius: var(--radius-sm);
}
.gear:hover {
  color: var(--text-strong);
  background: var(--hover);
}
.notice {
  flex: none;
  display: flex;
  align-items: center;
  gap: 12px;
  padding: 10px 12px 10px 16px;
  font-size: 14px;
  color: var(--bad);
  background: var(--bad-bg);
  border-bottom: 1px solid var(--line);
  overflow-wrap: anywhere;
}
.body {
  flex: 1;
  min-height: 0;
  display: flex;
  gap: 12px;
  padding: 12px;
}
</style>
