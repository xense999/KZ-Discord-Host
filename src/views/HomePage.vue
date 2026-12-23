<script setup lang="ts">
import { computed } from "vue";
import { open } from "@tauri-apps/plugin-dialog";
import { useBotsStore } from "../stores/bots";
import { emptySpec } from "../types";
import { useNow, statusText } from "../status";
import BotDetail from "../components/BotDetail.vue";
import EditPage from "./EditPage.vue";

const store = useBotsStore();
const now = useNow();

function stateOf(id: string) {
  return store.statuses[id]?.state ?? { kind: "stopped" as const };
}

// While editing, the row being edited is the active one (none for a new or imported bot).
const activeId = computed(() => (store.page.kind === "edit" ? store.page.draft.id : store.selectedId));

// Clicking the open bot again collapses the window. Picking a bot while the
// edit form is open leaves the form, like 返回.
function pick(id: string) {
  if (!store.mayLeaveEdit()) return;
  const collapse = store.page.kind === "home" && store.selectedId === id;
  store.home();
  void store.select(collapse ? null : id);
}

function addBot() {
  if (!store.mayLeaveEdit()) return;
  store.edit("新增 bot", emptySpec());
}

async function importFolder() {
  if (!store.mayLeaveEdit()) return;
  const dir = await open({ directory: true, multiple: false, title: "選擇有 bot.toml 的資料夾" });
  if (typeof dir !== "string") return;
  const spec = await store.importFolder(dir);
  if (!spec) return;
  // The same exe twice would log in with one token twice; open the existing bot instead.
  const existing = store.bots.find((b) => b.exe.toLowerCase() === spec.exe.toLowerCase());
  if (existing) {
    store.edit(`編輯「${existing.name}」`, JSON.parse(JSON.stringify(existing)));
    store.notice = `這個資料夾已經加過了，這是原本的「${existing.name}」`;
    return;
  }
  store.edit(`匯入「${spec.name}」`, spec);
}
</script>

<template>
  <div class="home">
    <section class="card list">
      <div class="card-head bar">
        <span>BOT</span>
        <span class="count">{{ store.bots.length }}</span>
      </div>
      <div class="sidelist well">
        <div
          v-for="bot in store.bots"
          :key="bot.id"
          class="sideitem raised"
          :class="{ on: bot.id === activeId }"
          @click="pick(bot.id)"
        >
          <span class="dot" :class="`dot-${stateOf(bot.id).kind}`"></span>
          <div class="sideitem-text" :data-tip="store.statuses[bot.id]?.last_error || undefined">
            <span class="sideitem-main">{{ bot.name }}</span>
            <span class="sideitem-sub">{{ statusText(store.statuses[bot.id], now) }}</span>
          </div>
        </div>
        <p v-if="store.bots.length === 0" class="empty">還沒有任何 bot。有 bot.toml 的按「匯入」，其他的按「新增」手動填。</p>
      </div>
      <div class="list-foot">
        <button data-tip="選一個有 bot.toml 的資料夾，設定自動帶入" @click="importFolder">匯入</button>
        <button class="primary" data-tip="手動填寫執行檔與 token" @click="addBot">新增</button>
      </div>
    </section>

    <EditPage v-if="store.page.kind === 'edit'" :key="store.page.draft.id || store.page.title" :page="store.page" />
    <BotDetail v-else-if="store.selected" :key="store.selected.id" :bot="store.selected" />
  </div>
</template>

<style scoped>
.home {
  flex: 1;
  min-height: 0;
  display: flex;
  gap: var(--sp-3);
  padding: var(--sp-3);
}
/* Same width collapsed or expanded (420 window - 2 x 12 padding), so the list
   does not jump when the right pane opens. */
.list {
  width: 396px;
  flex: none;
  display: flex;
  flex-direction: column;
}
.count {
  margin-left: auto;
  font-size: 15px;
  font-weight: 400;
  color: var(--text-faint);
}
.list-foot {
  flex: none;
  display: flex;
  gap: var(--sp-2);
  padding: var(--sp-3) var(--sp-4);
  border-top: 0.5px solid var(--border);
}
.list-foot button {
  flex: 1;
}

.empty {
  padding: var(--sp-6) var(--sp-4);
  font-size: 15px;
  text-align: center;
  color: var(--text-faint);
}
</style>
