<script setup lang="ts">
import { onMounted } from "vue";
import AppTitlebar from "./components/AppTitlebar.vue";
import AppTooltip from "./components/AppTooltip.vue";
import BotPage from "./components/BotPage.vue";
import LogCard from "./components/LogCard.vue";
import SideNav from "./components/SideNav.vue";
import ToastPop from "./components/ToastPop.vue";
import { useNow } from "./status";
import { useBotsStore } from "./stores/bots";

const store = useBotsStore();
const now = useNow();
onMounted(() => store.init());
</script>

<template>
  <div class="winframe">
    <AppTooltip />
    <ToastPop />
    <AppTitlebar title="久世 Discord Host" />

    <div v-if="store.startupNotice" class="notice">
      <span class="grow">設定檔讀取失敗，這次以空白設定啟動。{{ store.startupNotice }}</span>
      <button class="btn" @click="store.startupNotice = null">知道了</button>
    </div>

    <div class="body">
      <SideNav :now="now" />
      <main class="page">
        <div v-if="!store.bots.length" class="hello">
          <h1>還沒有 bot</h1>
          <p class="dim">選一個 bot 的 exe，要填的設定會自動列出來</p>
          <button class="btn primary" @click="store.openBotWindow(null)">加入 bot</button>
        </div>
        <LogCard v-else-if="store.page === 'logs'" title="全部紀錄" :bots="store.bots" />
        <BotPage v-else-if="store.selected" :key="store.selected.id" :bot="store.selected" :now="now" />
      </main>
    </div>
  </div>
</template>

<style scoped>
.notice {
  flex: none;
  display: flex;
  align-items: center;
  gap: 12px;
  padding: 10px 12px 10px 18px;
  font-size: 14px;
  font-weight: 600;
  color: var(--bad);
  background: var(--bad-bg);
  border-bottom: 1px solid var(--line);
}
.body {
  flex: 1;
  min-height: 0;
  display: flex;
}
.page {
  flex: 1;
  min-width: 0;
  display: flex;
  flex-direction: column;
  gap: 16px;
  padding: 18px 20px 20px;
}
.hello {
  margin: auto;
  display: grid;
  justify-items: center;
  gap: 12px;
}
.hello h1 {
  font-size: 22px;
}
</style>
