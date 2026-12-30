import { signal, View } from "nsh";
import { Button, Confirmation, type ConfirmationState } from "zerx-ui-nsh";

export default function ConfirmationDemo() {
  const state = signal<ConfirmationState>("requested");

  return (
    <View class="w-[480px] max-w-full items-center gap-3">
      <Confirmation
        class="self-stretch"
        title="Run cargo build?"
        description="Compiles the whole workspace. Takes about a minute."
        state={state()}
        onApprove={() => state.set("approved")}
        onDeny={() => state.set("denied")}
      />
      <Button
        variant="ghost"
        size="compact"
        style={{ visibility: state() === "requested" ? "hidden" : "visible" }}
        onClick={() => state.set("requested")}
      >
        Ask again
      </Button>
    </View>
  );
}
