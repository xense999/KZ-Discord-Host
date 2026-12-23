<script setup lang="ts">
import { onMounted, onUnmounted } from "vue";
import { getCurrentWindow } from "@tauri-apps/api/window";

/** The slot sits before the title. `child`: a settings window. It has no minimise button and decides itself what closing means. */
const props = defineProps<{ title: string; child?: boolean }>();
const emit = defineEmits<{ close: [] }>();

const appWin = getCurrentWindow();

/**
 * Drag starts only after the pointer moves DRAG_SLOP px (as in 久世管理器):
 * the click that brings the window to the front loses its mouseup to the
 * system, and a drag started on mousedown would then stick to the cursor.
 */
const DRAG_SLOP = 4;
let origin: { x: number; y: number } | null = null;

function onDown(e: MouseEvent) {
  if (e.button !== 0 || (e.target as HTMLElement | null)?.closest("button")) return;
  origin = { x: e.clientX, y: e.clientY };
}

function onMove(e: MouseEvent) {
  if (!origin) return;
  if (!(e.buttons & 1)) {
    origin = null;
    return;
  }
  if (Math.abs(e.clientX - origin.x) + Math.abs(e.clientY - origin.y) < DRAG_SLOP) return;
  origin = null;
  void appWin.startDragging();
}

function close() {
  if (props.child) emit("close");
  else void appWin.hide();
}

function onUp() {
  origin = null;
}

onMounted(() => {
  window.addEventListener("mousemove", onMove);
  window.addEventListener("mouseup", onUp);
});
onUnmounted(() => {
  window.removeEventListener("mousemove", onMove);
  window.removeEventListener("mouseup", onUp);
});
</script>

<template>
  <div class="titlebar" @mousedown="onDown">
    <slot></slot>
    <span class="brand ell">{{ title }}</span>
    <button v-if="!child" class="wbtn" data-tip="最小化" aria-label="最小化" @click="appWin.minimize()">
      <svg viewBox="0 0 10 10"><rect x="1.5" y="4.6" width="7" height="0.9" rx="0.45" fill="currentColor" /></svg>
    </button>
    <button class="wbtn close" :data-tip="child ? '關閉' : '收進系統匣，bot 繼續執行'" :aria-label="child ? '關閉' : '收進系統匣'" @click="close">
      <svg viewBox="0 0 10 10"><path d="M2.4 2.4 7.6 7.6M7.6 2.4 2.4 7.6" stroke="currentColor" stroke-linecap="round" /></svg>
    </button>
  </div>
</template>

<style scoped>
.titlebar {
  position: relative;
  flex: none;
  height: 40px;
  display: flex;
  align-items: center;
  gap: 2px;
  padding: 0 6px 0 16px;
  background: var(--bar);
  border-bottom: 1px solid var(--line);
}
.brand {
  flex: 1;
  font-size: 15px;
  font-weight: 700;
  color: var(--text-strong);
}
.wbtn {
  flex: none;
  width: 36px;
  height: 28px;
  display: grid;
  place-items: center;
  color: var(--text-dim);
  border-radius: var(--radius-sm);
}
.wbtn:hover {
  color: var(--text-strong);
  background: var(--hover);
}
.wbtn.close:hover {
  color: var(--text-strong);
  background: var(--bad-fill);
}
.wbtn svg {
  width: 11px;
  height: 11px;
}
</style>
