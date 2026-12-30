import { Confirmation, type ConfirmationState } from "@zerx-ui/react";
import { search } from "@zerx-ui/core/glyphs";
import { Icon } from "@zerx-ui/react/icon";
import { useState } from "react";

/** AI SDK 里需要审批的工具调用部分;`useChat` 的消息里就是这个形状。 */
interface ToolPart {
  type: "tool-searchDocs";
  state: "approval-requested" | "approval-responded";
  approval: { id: string; approved?: boolean };
}

export default function ConfirmationAiSdk() {
  const [part, setPart] = useState<ToolPart>({
    type: "tool-searchDocs",
    state: "approval-requested",
    approval: { id: "approval-1" },
  });

  // 实际项目里换成 `useChat()` 返回的 `addToolApprovalResponse`。
  function addToolApprovalResponse({ id, approved }: { id: string; approved: boolean }) {
    setPart((previous) => ({ ...previous, state: "approval-responded", approval: { id, approved } }));
  }

  const state: ConfirmationState =
    part.state === "approval-requested" ? "requested" : part.approval.approved ? "approved" : "denied";

  return (
    <div style={{ width: "100%", maxWidth: 480 }}>
      <Confirmation
        icon={<Icon glyph={search} />}
        title="Run searchDocs?"
        description="Searches the project documentation."
        state={state}
        onApprove={() => addToolApprovalResponse({ id: part.approval.id, approved: true })}
        onDeny={() => addToolApprovalResponse({ id: part.approval.id, approved: false })}
      />
    </div>
  );
}
