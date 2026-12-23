<script setup lang="ts">
/** A yes/no setting: both answers are visible, the chosen one is tinted. */
defineProps<{ label: string }>();
const on = defineModel<boolean>({ required: true });
</script>

<template>
  <div class="yn" role="group" :aria-label="label">
    <button :class="{ on }" :aria-pressed="on" @click="on = true">開</button>
    <button :class="{ on: !on }" :aria-pressed="!on" @click="on = false">關</button>
  </div>
</template>

<style scoped>
.yn {
  flex: none;
  display: flex;
  border: 1px solid var(--btn-line);
  border-radius: var(--radius-sm);
  overflow: hidden;
}
button {
  width: 48px;
  height: 32px;
  font-size: 14px;
  font-weight: 700;
  text-align: center;
  color: var(--text-dim);
}
button + button {
  border-left: 1px solid var(--btn-line);
}
button:hover {
  background: var(--hover);
}
button.on {
  color: var(--accent);
  background: var(--tint);
}
</style>
