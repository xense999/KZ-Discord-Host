<script setup lang="ts">
import { nextTick, ref, watch } from "vue";
import BotName from "./BotName.vue";
import { pickExe, pickFolder } from "../pick";
import { useBotsStore } from "../stores/bots";

defineProps<{ now: number }>();
const store = useBotsStore();
const list = ref<HTMLElement | null>(null);

async function importFolder() {
  const dir = await pickFolder("選附有 bot.toml 的資料夾");
  const exe = dir && (await store.importFolder(dir));
  if (exe) await store.add(exe);
}
async function addExe() {
  const exe = await pickExe("選 bot 的 exe");
  if (exe) await store.add(exe);
}

// A new bot goes to the end of the list; bring it into view.
watch(
  () => store.bots.length,
  async (n, was) => {
    if (!was || n <= was) return;
    await nextTick();
    list.value?.scrollTo({ top: list.value.scrollHeight });
  },
);
</script>

<template>
  <section class="card left">
    <div ref="list" class="bots scroll lane">
      <button
        v-for="b in store.bots"
        :key="b.id"
        class="bot"
        :class="{ on: b.id === store.selectedId }"
        :aria-expanded="b.id === store.selectedId"
        @click="store.pick(b.id)"
      >
        <BotName :bot="b" :now="now" />
      </button>
      <div v-if="store.loaded && !store.bots.length" class="hello">
        <b>還沒有 bot</b>
        <p>匯入：選附有 bot.toml 的資料夾</p>
        <p>新增：直接選 bot 的 exe</p>
      </div>
    </div>
    <div class="foot">
      <button class="btn" data-tip="選附有 bot.toml 的資料夾" @click="importFolder">匯入</button>
      <button class="btn primary" data-tip="直接選 bot 的 exe" @click="addExe">新增</button>
    </div>
  </section>
</template>

<style scoped>
.left {
  flex: none;
  width: 380px;
  display: flex;
  flex-direction: column;
}
/* The scrollbar's lane is as wide as the left padding, so the cards sit in the middle. */
.bots {
  flex: 1;
  display: flex;
  flex-direction: column;
  gap: 8px;
  padding: 14px 0 12px 16px;
}
.bots::-webkit-scrollbar-track {
  margin-block: 12px;
}
.bot {
  flex: none;
  height: 56px;
  display: flex;
  align-items: center;
  gap: 13px;
  padding: 0 14px 0 16px;
  background: var(--item);
  border: 1px solid var(--line);
  border-radius: var(--radius);
  transition: background 0.15s ease, border-color 0.15s ease;
}
.bot:hover {
  background: var(--item-hover);
  border-color: var(--line-strong);
}
.bot.on {
  background: var(--item-on);
  border-color: var(--accent);
}
.hello {
  margin: auto;
  font-size: 14px;
  line-height: 1.8;
  text-align: center;
  color: var(--text-dim);
}
.hello b {
  display: block;
  margin-bottom: 6px;
  font-size: 18px;
  color: var(--text-strong);
}
.foot {
  flex: none;
  display: grid;
  grid-template-columns: 1fr 1fr;
  gap: 8px;
  padding: 12px 16px;
  border-top: 1px solid var(--line);
}
.foot .btn {
  height: 40px;
  font-size: 15px;
  border-radius: var(--radius);
}
</style>
