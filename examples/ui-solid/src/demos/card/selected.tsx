import type { Glyph } from "@zerx-ui/core/glyphs";
import { Card, CardDescription, CardGroup, CardHeader, CardMedia, CardTitle } from "@zerx-ui/solid";
import { createSignal, For } from "solid-js";
import { features } from "./features.ts";

function Icon(props: { glyph: Glyph }) {
  return (
    <svg viewBox={props.glyph.viewBox} fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
      <For each={props.glyph.paths}>{(d) => <path d={d} />}</For>
    </svg>
  );
}

export default function Selected() {
  const [selected, setSelected] = createSignal(1);

  return (
    <div style={{ width: "100%", "max-width": "520px" }}>
      <CardGroup orientation="inline">
        <For each={features}>
          {({ title, description, icon }, index) => (
            <Card label={title} selected={index() === selected()} onClick={() => setSelected(index())}>
              <CardMedia icon={<Icon glyph={icon} />} />
              <CardHeader>
                <CardTitle>{title}</CardTitle>
                <CardDescription>{description}</CardDescription>
              </CardHeader>
            </Card>
          )}
        </For>
      </CardGroup>
    </div>
  );
}
