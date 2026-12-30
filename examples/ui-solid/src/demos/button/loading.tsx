import { Button } from "@zerx-ui/solid";
import { createEffect, createSignal, onCleanup } from "solid-js";

function SyncIcon() {
  return (
    <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
      <path d="M20 12a8 8 0 0 1-14 5.3M4 12a8 8 0 0 1 14-5.3M18 3v4h-4M6 21v-4h4" />
    </svg>
  );
}

export default function Loading() {
  const [publishing, setPublishing] = createSignal(false);

  createEffect(() => {
    if (!publishing()) return;
    const timer = setTimeout(() => setPublishing(false), 2000);
    onCleanup(() => clearTimeout(timer));
  });

  return (
    <div style={{ display: "flex", "flex-wrap": "wrap", gap: "8px" }}>
      <Button loading={publishing()} onClick={() => setPublishing(true)}>
        Publish
      </Button>
      <Button variant="secondary" leadingIcon={<SyncIcon />} loading>
        Syncing
      </Button>
      <Button disabled>Unavailable</Button>
    </div>
  );
}
