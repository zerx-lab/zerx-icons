import { signal, View } from "nsh";
import { Confirmation, Icon, type ConfirmationState } from "zerx-ui-nsh";

/** AI SDK 里需要审批的工具调用部分;`useChat` 的消息里就是这个形状。 */
interface ToolPart {
  type: "tool-searchDocs";
  state: "approval-requested" | "approval-responded";
  approval: { id: string; approved?: boolean };
}

export default function ConfirmationAiSdk() {
  const part = signal<ToolPart>({
    type: "tool-searchDocs",
    state: "approval-requested",
    approval: { id: "approval-1" },
  });

  // 实际项目里换成 `useChat()` 返回的 `addToolApprovalResponse`。
  function addToolApprovalResponse({ id, approved }: { id: string; approved: boolean }) {
    part.update((previous) => ({ ...previous, state: "approval-responded", approval: { id, approved } }));
  }

  const state = (): ConfirmationState => {
    if (part().state === "approval-requested") return "requested";
    return part().approval.approved ? "approved" : "denied";
  };

  return (
    <View class="w-[480px] max-w-full">
      <Confirmation
        icon={<Icon name="search" />}
        title="Run searchDocs?"
        description="Searches the project documentation."
        state={state()}
        onApprove={() => addToolApprovalResponse({ id: part().approval.id, approved: true })}
        onDeny={() => addToolApprovalResponse({ id: part().approval.id, approved: false })}
      />
    </View>
  );
}
