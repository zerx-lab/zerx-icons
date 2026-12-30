import { View } from "nsh";
import { Card, CardButton, CardDescription, CardFooter, CardGroup, CardHeader, CardImage, CardTitle } from "zerx-ui-nsh";
import art from "./art.svg";
import { features } from "./features";

const open = () => undefined;

export default function Separated() {
  return (
    <View class="w-[560px] max-w-full">
      <CardGroup orientation="inline" separated>
        {features.map(({ title, description }) => (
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
        ))}
      </CardGroup>
    </View>
  );
}
