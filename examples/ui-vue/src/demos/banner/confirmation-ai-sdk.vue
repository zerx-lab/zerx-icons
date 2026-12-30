<script setup lang="ts">
import { search } from "@zerx-ui/core/glyphs";
import { Confirmation, type ConfirmationState } from "@zerx-ui/vue";
import Icon from "@zerx-ui/vue/Icon.vue";
import { computed, ref } from "vue";

/** AI SDK 里需要审批的工具调用部分;`useChat` 的消息里就是这个形状。 */
interface ToolPart {
  type: "tool-searchDocs";
  state: "approval-requested" | "approval-responded";
  approval: { id: string; approved?: boolean };
}

const part = ref<ToolPart>({
  type: "tool-searchDocs",
  state: "approval-requested",
  approval: { id: "approval-1" },
});

// 实际项目里换成 `useChat()` 返回的 `addToolApprovalResponse`。
function addToolApprovalResponse({ id, approved }: { id: string; approved: boolean }) {
  part.value = { ...part.value, state: "approval-responded", approval: { id, approved } };
}

const state = computed<ConfirmationState>(() =>
  part.value.state === "approval-requested" ? "requested" : part.value.approval.approved ? "approved" : "denied",
);
</script>

<template>
  <div style="width: 100%; max-width: 480px">
    <Confirmation
      title="Run searchDocs?"
      description="Searches the project documentation."
      :state="state"
      @approve="addToolApprovalResponse({ id: part.approval.id, approved: true })"
      @deny="addToolApprovalResponse({ id: part.approval.id, approved: false })"
    >
      <template #icon><Icon :glyph="search" /></template>
    </Confirmation>
  </div>
</template>
