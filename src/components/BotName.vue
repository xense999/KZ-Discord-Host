<script setup lang="ts">
import { computed } from "vue";
import { useBotsStore } from "../stores/bots";
import { lampOn, stateText, troubleOf } from "../status";
import type { BotSpec } from "../types";

/** Lamp, name and, only when something is wrong, one red line. The same in the list and in the panel. */
const props = defineProps<{ bot: BotSpec; now: number }>();
const store = useBotsStore();
const status = computed(() => store.statuses[props.bot.id]);
const trouble = computed(() => troubleOf(status.value, store.logs[props.bot.id] ?? [], props.now));
</script>

<template>
  <span class="lamp" :class="{ on: lampOn(status, now) }" role="img" :aria-label="stateText(status, now)"></span>
  <span class="who">
    <b class="ell">{{ bot.name }}</b>
    <span v-if="trouble" class="trouble ell">{{ trouble.title }}</span>
  </span>
</template>

<style scoped>
.who {
  flex: 1;
  min-width: 0;
}
.who > * {
  display: block;
  line-height: 1.35;
}
b {
  font-size: 16px;
  color: var(--text-strong);
}
.trouble {
  font-size: 13.5px;
  color: var(--bad);
}
</style>
