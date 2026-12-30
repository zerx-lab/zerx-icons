import { Card, CardButton, CardDescription, CardFooter, CardGroup, CardHeader, CardImage, CardTitle } from "@zerx-ui/solid";
import { For } from "solid-js";
import art from "./art.svg";
import { features } from "./features.ts";

const open = () => undefined;

export default function Separated() {
  return (
    <div style={{ width: "100%", "max-width": "560px" }}>
      <CardGroup orientation="inline" separated>
        <For each={features}>
          {({ title, description }) => (
            <Card onClick={open}>
              <CardImage src={art} />
              <CardHeader>
                <CardTitle>{title}</CardTitle>
                <CardDescription>{description}</CardDescription>
              </CardHeader>
              <CardFooter>
                <CardButton variant="primary" onClick={open}>
                  Start
                </CardButton>
                <CardButton variant="secondary" onClick={open}>
                  Details
                </CardButton>
                <CardButton onClick={open}>Open</CardButton>
              </CardFooter>
            </Card>
          )}
        </For>
      </CardGroup>
    </div>
  );
}
