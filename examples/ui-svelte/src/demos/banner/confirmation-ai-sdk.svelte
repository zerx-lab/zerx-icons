<script lang="ts">
  import { search } from "@zerx-ui/core/glyphs";
  import { Confirmation, type ConfirmationState } from "@zerx-ui/svelte";
  import { Icon } from "@zerx-ui/svelte/icon";

  /** AI SDK 里需要审批的工具调用部分;`Chat` 的消息里就是这个形状。 */
  interface ToolPart {
    type: "tool-searchDocs";
    state: "approval-requested" | "approval-responded";
    approval: { id: string; approved?: boolean };
  }

  let part = $state.raw<ToolPart>({
    type: "tool-searchDocs",
    state: "approval-requested",
    approval: { id: "approval-1" },
  });

  // 实际项目里换成 `@ai-sdk/svelte` 的 `Chat` 实例的 `addToolApprovalResponse`。
  function addToolApprovalResponse({ id, approved }: { id: string; approved: boolean }) {
    part = { ...part, state: "approval-responded", approval: { id, approved } };
  }

  const stage: ConfirmationState = $derived(
    part.state === "approval-requested" ? "requested" : part.approval.approved ? "approved" : "denied",
  );
</script>

<div style="width: 100%; max-width: 480px">
  <Confirmation
    title="Run searchDocs?"
    description="Searches the project documentation."
    state={stage}
    onApprove={() => addToolApprovalResponse({ id: part.approval.id, approved: true })}
    onDeny={() => addToolApprovalResponse({ id: part.approval.id, approved: false })}
  >
    {#snippet icon()}<Icon glyph={search} />{/snippet}
  </Confirmation>
</div>
