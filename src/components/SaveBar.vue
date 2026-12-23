<script setup lang="ts">
/** The fixed bottom of a settings window. While `leaving`, it asks about unsaved changes instead. */
defineProps<{ dirty: boolean; leaving: boolean; note?: string; saveText?: string; canUndo?: boolean }>();
const emit = defineEmits<{ save: []; undo: []; discard: []; stay: [] }>();
</script>

<template>
  <div v-if="leaving" class="bar asking">
    <span class="note grow">有修改還沒儲存</span>
    <button class="btn" @click="emit('discard')">不儲存</button>
    <button class="btn primary" @click="emit('stay')">繼續編輯</button>
  </div>
  <div v-else class="bar">
    <slot></slot>
    <span class="note grow ell">{{ note }}</span>
    <button v-if="canUndo !== false" class="btn" :disabled="!dirty" @click="emit('undo')">還原</button>
    <button class="btn primary save" :disabled="!dirty" @click="emit('save')">{{ saveText ?? "儲存" }}</button>
  </div>
</template>

<style scoped>
.bar {
  flex: none;
  display: flex;
  align-items: center;
  gap: 8px;
  height: 62px;
  padding: 0 16px;
  background: var(--card);
  border-top: 1px solid var(--line);
}
.note {
  font-size: 14px;
  text-align: right;
  color: var(--text-dim);
}
/* Wide enough for every wording, so the button before it stays put. */
.save {
  min-width: 104px;
}
.asking {
  background: var(--bad-bg);
}
.asking .note {
  font-weight: 700;
  text-align: left;
  color: var(--text-strong);
}
</style>
