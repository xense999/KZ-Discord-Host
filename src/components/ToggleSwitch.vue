<script setup lang="ts">
/** A yes/no setting. A <button>, not a checkbox: WebView2 keeps drawing the native box under appearance:none. */
defineProps<{ label: string }>();
const on = defineModel<boolean>({ required: true });
</script>

<template>
  <button class="switch" :class="{ on }" role="switch" :aria-checked="on" :aria-label="label" @click="on = !on"></button>
</template>

<style scoped>
.switch {
  position: relative;
  flex: none;
  width: 44px;
  height: 24px;
  background: var(--switch-off);
  border-radius: var(--radius-pill);
  transition: background 0.15s ease;
}
.switch::after {
  content: "";
  position: absolute;
  top: 3px;
  left: 3px;
  width: 18px;
  height: 18px;
  background: var(--text-strong);
  border-radius: 50%;
  transition: transform 0.15s ease;
}
.switch.on {
  background: var(--accent);
}
.switch.on::after {
  transform: translateX(20px);
}
.switch:focus-visible {
  outline-offset: 2px;
}
</style>
