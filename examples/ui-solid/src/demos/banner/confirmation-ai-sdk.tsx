import { search } from "@zerx-ui/core/glyphs";
import { Confirmation, type ConfirmationState } from "@zerx-ui/solid";
import { createSignal, For } from "solid-js";

/** AI SDK 里需要审批的工具调用部分;`useChat` 的消息里就是这个形状。 */
interface ToolPart {
  type: "tool-searchDocs";
  state: "approval-requested" | "approval-responded";
  approval: { id: string; approved?: boolean };
}

function SearchIcon() {
  return (
    <svg viewBox={search.viewBox} fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
      <For each={search.paths}>{(d) => <path d={d} />}</For>
    </svg>
  );
}

export default function ConfirmationAiSdk() {
  const [part, setPart] = createSignal<ToolPart>({
    type: "tool-searchDocs",
    state: "approval-requested",
    approval: { id: "approval-1" },
  });

  // 实际项目里换成 `useChat()` 返回的 `addToolApprovalResponse`。
  function addToolApprovalResponse({ id, approved }: { id: string; approved: boolean }) {
    setPart((previous) => ({ ...previous, state: "approval-responded", approval: { id, approved } }));
  }

  const state = (): ConfirmationState => {
    if (part().state === "approval-requested") return "requested";
    return part().approval.approved ? "approved" : "denied";
  };

  return (
    <div style={{ width: "100%", "max-width": "480px" }}>
      <Confirmation
        icon={<SearchIcon />}
        title="Run searchDocs?"
        description="Searches the project documentation."
        state={state()}
        onApprove={() => addToolApprovalResponse({ id: part().approval.id, approved: true })}
        onDeny={() => addToolApprovalResponse({ id: part().approval.id, approved: false })}
      />
    </div>
  );
}
