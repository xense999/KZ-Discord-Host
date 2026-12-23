<script setup lang="ts">
import { computed, onMounted, ref, watch } from "vue";
import AppTitlebar from "./components/AppTitlebar.vue";
import AppTooltip from "./components/AppTooltip.vue";
import BotList from "./components/BotList.vue";
import BotPanel from "./components/BotPanel.vue";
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
        <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round"><path d="M12.22 2h-.44a2 2 0 0 0-2 2v.18a2 2 0 0 1-1 1.73l-.43.25a2 2 0 0 1-2 0l-.15-.08a2 2 0 0 0-2.73.73l-.22.38a2 2 0 0 0 .73 2.73l.15.1a2 2 0 0 1 1 1.72v.51a2 2 0 0 1-1 1.74l-.15.09a2 2 0 0 0-.73 2.73l.22.38a2 2 0 0 0 2.73.73l.15-.08a2 2 0 0 1 2 0l.43.25a2 2 0 0 1 1 1.73V20a2 2 0 0 0 2 2h.44a2 2 0 0 0 2-2v-.18a2 2 0 0 1 1-1.73l.43-.25a2 2 0 0 1 2 0l.15.08a2 2 0 0 0 2.73-.73l.22-.39a2 2 0 0 0-.73-2.73l-.15-.08a2 2 0 0 1-1-1.74v-.5a2 2 0 0 1 1-1.74l.15-.09a2 2 0 0 0 .73-2.73l-.22-.38a2 2 0 0 0-2.73-.73l-.15.08a2 2 0 0 1-2 0l-.43-.25a2 2 0 0 1-1-1.73V4a2 2 0 0 0-2-2Z" /><circle cx="12" cy="12" r="3" /></svg>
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
.gear svg {
  width: 18px;
  height: 18px;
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
