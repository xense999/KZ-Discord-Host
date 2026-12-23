<script setup lang="ts">
/** A yes/no setting on one button: it shows the present state, a click switches it. */
defineProps<{ label: string }>();
const on = defineModel<boolean>({ required: true });
</script>

<template>
  <button class="btn toggle" :class="{ on }" role="switch" :aria-checked="on" :aria-label="label" @click="on = !on">{{ on ? "開" : "關" }}</button>
</template>

<style scoped>
.toggle {
  width: 62px;
  height: 34px;
  padding: 0;
  font-size: 15px;
}
.toggle:not(.on) {
  color: var(--text-dim);
}
</style>
