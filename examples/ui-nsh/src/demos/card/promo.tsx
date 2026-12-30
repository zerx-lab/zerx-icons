import { signal, View } from "nsh";
import { Card, CardButton, CardContent, CardFeature, CardFooter, CardHeader, CardImage, CardTitle, Icon } from "zerx-ui-nsh";
import art from "./art.svg";
import { brush, grid } from "./features";

const open = () => undefined;

export default function Promo() {
  const visible = signal(true);

  return (
    <View class="w-[300px] max-w-full items-center">
      <If when={visible()}>
        <Card dismissible onDismiss={() => visible.set(false)} class="w-full border border-border/60">
          <CardImage src={art} />
          <CardHeader>
            <CardTitle>Try the new Card</CardTitle>
          </CardHeader>
          <CardContent>
            <CardFeature
              icon={<Icon d={brush} />}
              title="Sharp at any size"
              description="Built from tokens, so light, dark and every radius match"
            />
            <CardFeature
              icon={<Icon d={grid} />}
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
      </If>
      <If when={!visible()}>
        <CardButton variant="link" class="underline" onClick={() => visible.set(true)}>
          Restore card
        </CardButton>
      </If>
    </View>
  );
}
