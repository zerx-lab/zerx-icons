import { Kbd, KbdGroup } from "@zerx-ui/solid";

export default function Prose() {
  return (
    <p style={{ "max-width": "384px", margin: 0, "font-size": "14px", "line-height": "24px" }}>
      Open search with <KbdGroup keys="mod+k" />, or tap <Kbd>/</Kbd> when no field has focus.
    </p>
  );
}
