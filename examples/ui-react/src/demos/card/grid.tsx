import { Card, CardButton, CardDescription, CardFooter, CardGroup, CardHeader, CardImage, CardTitle } from "@zerx-ui/react";
import art from "./art.svg";
import { features } from "./features.ts";

const open = () => undefined;

export default function Grid() {
  return (
    <div style={{ width: "100%", maxWidth: 560 }}>
      <CardGroup columns={2} separated border="outlined">
        {features.map(({ title, description }) => (
          <Card key={title} onClick={open}>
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
        ))}
      </CardGroup>
    </div>
  );
}
