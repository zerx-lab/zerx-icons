import type { Glyph } from "@zerx-ui/core/glyphs";
import { Card, CardButton, CardDescription, CardFooter, CardGroup, CardHeader, CardMedia, CardTitle } from "@zerx-ui/solid";
import { For } from "solid-js";
import { features } from "./features.ts";

function Icon(props: { glyph: Glyph }) {
  return (
    <svg viewBox={props.glyph.viewBox} fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
      <For each={props.glyph.paths}>{(d) => <path d={d} />}</For>
    </svg>
  );
}

const open = () => undefined;

export default function Basic() {
  return (
    <div style={{ width: "100%", "max-width": "520px" }}>
      <CardGroup orientation="inline">
        <For each={features}>
          {({ title, description, icon }) => (
            <Card onClick={open}>
              <CardMedia icon={<Icon glyph={icon} />} />
              <CardHeader>
                <CardTitle>{title}</CardTitle>
                <CardDescription>{description}</CardDescription>
              </CardHeader>
              <CardFooter>
                <CardButton onClick={open}>Open</CardButton>
              </CardFooter>
            </Card>
          )}
        </For>
      </CardGroup>
    </div>
  );
}
