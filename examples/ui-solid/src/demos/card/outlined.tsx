import { Card, CardButton, CardDescription, CardFooter, CardGroup, CardHeader, CardMedia, CardTitle } from "@zerx-ui/solid";
import { For } from "solid-js";
import { features } from "./features.ts";
import logo from "./logo.svg";

const open = () => undefined;

export default function Outlined() {
  return (
    <div style={{ width: "100%", "max-width": "520px" }}>
      <CardGroup orientation="inline" border="outlined">
        <For each={features}>
          {({ title, description }) => (
            <Card onClick={open}>
              <CardMedia logo={logo} />
              <CardHeader>
                <CardTitle>{title}</CardTitle>
                <CardDescription>{description}</CardDescription>
              </CardHeader>
              <CardFooter>
                <CardButton variant="primary" onClick={open}>
                  Start
                </CardButton>
              </CardFooter>
            </Card>
          )}
        </For>
      </CardGroup>
    </div>
  );
}
