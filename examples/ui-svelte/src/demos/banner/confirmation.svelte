<script lang="ts">
  import { Button, Confirmation, type ConfirmationState } from "@zerx-ui/svelte";

  let stage = $state<ConfirmationState>("requested");
</script>

<div style="display: flex; flex-direction: column; align-items: center; gap: 12px; width: 100%; max-width: 480px">
  <Confirmation
    title="Run cargo build?"
    description="Compiles the whole workspace. Takes about a minute."
    state={stage}
    onApprove={() => (stage = "approved")}
    onDeny={() => (stage = "denied")}
  />
  <Button
    variant="ghost"
    size="compact"
    style="visibility: {stage === 'requested' ? 'hidden' : 'visible'}"
    onClick={() => (stage = "requested")}
  >
    Ask again
  </Button>
</div>
