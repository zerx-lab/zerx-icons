import { Card, CardButton, CardDescription, CardFooter, CardGroup, CardHeader, CardImage, CardTitle } from "@zerx-ui/solid";
import { For } from "solid-js";
import art from "./art.svg";
import { features } from "./features.ts";

const open = () => undefined;

export default function Grid() {
  return (
    <div style={{ width: "100%", "max-width": "560px" }}>
      <CardGroup columns={2} separated border="outlined">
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
              </CardFooter>
            </Card>
          )}
        </For>
      </CardGroup>
    </div>
  );
}
