import type { Glyph } from "@zerx-ui/core/glyphs";
import { Card, CardButton, CardContent, CardFeature, CardFooter, CardHeader, CardImage, CardTitle } from "@zerx-ui/solid";
import { createSignal, For, Show } from "solid-js";
import art from "./art.svg";
import { brush, grid } from "./features.ts";

function Icon(props: { glyph: Glyph }) {
  return (
    <svg viewBox={props.glyph.viewBox} fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
      <For each={props.glyph.paths}>{(d) => <path d={d} />}</For>
    </svg>
  );
}

const open = () => undefined;

export default function Promo() {
  const [visible, setVisible] = createSignal(true);

  return (
    <Show
      when={visible()}
      fallback={
        <CardButton variant="link" style={{ "text-decoration-line": "underline" }} onClick={() => setVisible(true)}>
          Restore card
        </CardButton>
      }
    >
      <div style={{ width: "100%", "max-width": "300px" }}>
        <Card
          dismissible
          onDismiss={() => setVisible(false)}
          style={{ border: "1px solid color-mix(in oklab, var(--zx-border) 60%, transparent)" }}
        >
          <CardImage src={art} />
          <CardHeader>
            <CardTitle>Try the new Card</CardTitle>
          </CardHeader>
          <CardContent>
            <CardFeature
              icon={<Icon glyph={brush} />}
              title="Sharp at any size"
              description="Built from tokens, so light, dark and every radius match"
            />
            <CardFeature
              icon={<Icon glyph={grid} />}
              title="Three layouts"
              description="Stacked, inline or grid from one set of parts"
            />
          </CardContent>
          <CardFooter>
            <CardButton variant="primary" onClick={open}>
              Start
            </CardButton>
            <CardButton onClick={open}>Details</CardButton>
          </CardFooter>
        </Card>
      </div>
    </Show>
  );
}
