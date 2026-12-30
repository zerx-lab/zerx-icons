import { Button, Confirmation, type ConfirmationState } from "@zerx-ui/react";
import { useState } from "react";

export default function ConfirmationDemo() {
  const [state, setState] = useState<ConfirmationState>("requested");

  return (
    <div style={{ display: "flex", flexDirection: "column", alignItems: "center", gap: 12, width: "100%", maxWidth: 480 }}>
      <Confirmation
        title="Run cargo build?"
        description="Compiles the whole workspace. Takes about a minute."
        state={state}
        onApprove={() => setState("approved")}
        onDeny={() => setState("denied")}
      />
      <Button
        variant="ghost"
        size="compact"
        style={{ visibility: state === "requested" ? "hidden" : "visible" }}
        onClick={() => setState("requested")}
      >
        Ask again
      </Button>
    </div>
  );
}
