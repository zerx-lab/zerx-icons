import { Kbd, KbdGroup } from "@zerx-ui/react";

export default function Prose() {
  return (
    <p style={{ maxWidth: 384, margin: 0, fontSize: 14, lineHeight: "24px" }}>
      Open search with <KbdGroup keys="mod+k" />, or tap <Kbd>/</Kbd> when no field has focus.
    </p>
  );
}
