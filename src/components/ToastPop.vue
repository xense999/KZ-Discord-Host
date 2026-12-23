<script setup lang="ts">
import { computed, watch } from "vue";
import { useBotsStore } from "../stores/bots";

/** Errors and notices from any action, shown top-centre instead of a native dialog; click or wait to dismiss. */
const store = useBotsStore();
const SHOW_MS = 5000;
let timer: number | undefined;

const text = computed(() => store.error ?? store.notice);

function dismiss() {
  store.error = null;
  store.notice = null;
}

watch(text, (msg) => {
  window.clearTimeout(timer);
  if (msg) timer = window.setTimeout(dismiss, SHOW_MS);
});
</script>

<template>
  <Transition name="toast">
    <div v-if="text" class="toast" :class="{ notice: !store.error }" @click="dismiss">{{ text }}</div>
  </Transition>
</template>

<style scoped>
.toast {
  position: absolute;
  top: 56px;
  left: 50%;
  z-index: 150;
  transform: translateX(-50%);
  max-width: calc(100% - 48px);
  padding: 9px 18px;
  font-size: 15px;
  font-weight: 600;
  color: var(--text-on-accent);
  background: var(--bad);
  border-radius: 20px;
  cursor: pointer;
}
/* Wide enough for a sentence in the narrow window. */
.toast {
  width: max-content;
}
.toast.notice {
  color: var(--text-strong);
  background: var(--bar);
  box-shadow: 0 0 0 1px var(--accent), var(--shadow-float);
}
.toast-enter-active,
.toast-leave-active {
  transition: opacity 0.18s ease, transform 0.18s ease;
}
.toast-enter-from,
.toast-leave-to {
  opacity: 0;
  transform: translate(-50%, -6px);
}
</style>
