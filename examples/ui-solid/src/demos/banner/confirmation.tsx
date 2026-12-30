import { Button, Confirmation, type ConfirmationState } from "@zerx-ui/solid";
import { createSignal } from "solid-js";

export default function ConfirmationDemo() {
  const [state, setState] = createSignal<ConfirmationState>("requested");

  return (
    <div
      style={{
        display: "flex",
        "flex-direction": "column",
        "align-items": "center",
        gap: "12px",
        width: "100%",
        "max-width": "480px",
      }}
    >
      <Confirmation
        title="Run cargo build?"
        description="Compiles the whole workspace. Takes about a minute."
        state={state()}
        onApprove={() => setState("approved")}
        onDeny={() => setState("denied")}
      />
      <Button
        variant="ghost"
        size="compact"
        style={{ visibility: state() === "requested" ? "hidden" : "visible" }}
        onClick={() => setState("requested")}
      >
        Ask again
      </Button>
    </div>
  );
}
