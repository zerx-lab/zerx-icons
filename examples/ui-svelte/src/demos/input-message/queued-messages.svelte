<script lang="ts">
  import { Button } from "@zerx-ui/svelte";
  import Conversation from "./Conversation.svelte";

  let playing = $state(false);
  let run = $state(0);
</script>

<div style="display: flex; flex-direction: column; width: 100%; max-width: 520px; height: 408px">
  <div style="display: flex; justify-content: flex-end; gap: 4px; padding-bottom: 8px">
    <Button variant="ghost" size="compact" onClick={() => (playing = !playing)}>{playing ? "Pause" : "Play"}</Button>
    <Button
      variant="ghost"
      size="compact"
      onClick={() => {
        playing = false;
        run++;
      }}
    >
      Reset
    </Button>
  </div>
  {#key run}<Conversation {playing} />{/key}
</div>
