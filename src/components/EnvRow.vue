<script setup lang="ts">
import { ref } from "vue";
import ToggleSwitch from "./ToggleSwitch.vue";
import type { EnvVar } from "../types";

/** One setting, with the control that fits its type. Edits `env` in place: it is the window's draft. */
const props = defineProps<{ env: EnvVar; problem: string | null }>();
const emit = defineEmits<{ remove: [] }>();
const shown = ref(false);

/** Discord's "copy link" and mentions contain the ID; take it out for the user. */
function onInput(e: Event) {
  const el = e.target as HTMLInputElement;
  if (props.env.type === "id") {
    const id = el.value.match(/discord(?:app)?\.com\/channels\/\d+\/(\d{17,20})/)?.[1] ?? el.value.match(/^\s*<[@#][!&]?(\d{17,20})>\s*$/)?.[1];
    if (id) el.value = id;
  }
  props.env.value = el.value;
}

function placeholder(v: EnvVar): string {
  if (v.default) return `預設 ${v.default}`;
  if (!v.required) return "可以不填";
  return v.type === "id" ? "貼上連結或 ID" : v.secret ? "貼上內容" : "";
}
</script>

<template>
  <div class="row">
    <div v-if="env.declared">
      <div class="row-name">{{ env.label || env.name }}<span v-if="env.is_new" class="new">新增</span><span v-if="problem" class="problem">{{ problem }}</span></div>
      <div v-if="env.description" class="row-hint">{{ env.description }}</div>
    </div>
    <div v-else class="own">
      <input v-model="env.name" class="input" placeholder="變數名稱" aria-label="變數名稱" spellcheck="false" />
      <button class="link" @click="emit('remove')">刪除</button>
    </div>
    <div class="row-control">
      <ToggleSwitch v-if="env.type === 'toggle'" :label="env.label || env.name" :model-value="env.value === 'true'" @update:model-value="env.value = String($event)" />
      <div v-else-if="env.type === 'choice'" class="options">
        <button v-for="o in env.options" :key="o" class="btn" :class="{ on: o === env.value }" :aria-pressed="o === env.value" @click="env.value = o">{{ o }}</button>
      </div>
      <template v-else>
        <input
          class="input"
          :class="{ number: env.type === 'number' }"
          :type="env.secret && !shown ? 'password' : 'text'"
          :value="env.value"
          :placeholder="placeholder(env)"
          :aria-label="env.label || env.name"
          autocomplete="off"
          spellcheck="false"
          @input="onInput"
        />
        <button v-if="env.secret" class="link" @click="shown = !shown">{{ shown ? "隱藏" : "顯示" }}</button>
        <span v-if="env.unit">{{ env.unit }}</span>
      </template>
    </div>
    <div v-if="problem && !env.declared" class="row-problem">{{ problem }}</div>
  </div>
</template>

<style scoped>
.new {
  margin-left: 6px;
  font-size: 12px;
  font-weight: 700;
  color: var(--accent);
}
.problem {
  margin-left: 8px;
  font-size: 13px;
  color: var(--bad);
}
.own {
  display: flex;
  align-items: center;
  gap: 10px;
}
.number {
  width: 90px;
  text-align: right;
}
.options {
  display: flex;
  flex-wrap: wrap;
  justify-content: flex-end;
  gap: 4px;
}
.options .btn {
  padding: 0 11px;
}
</style>
