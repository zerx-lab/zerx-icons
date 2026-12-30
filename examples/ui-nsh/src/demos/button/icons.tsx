import { View } from "nsh";
import { Button, Icon } from "zerx-ui-nsh";

export default function Icons() {
  return (
    <View class="flex-row flex-wrap gap-2">
      <Button leadingIcon={<Icon name="plus" />}>Add item</Button>
      <Button variant="secondary" trailingIcon={<Icon name="arrowRight" />}>
        Continue
      </Button>
      <Button variant="tertiary" leadingIcon={<Icon name="search" />} trailingIcon={<Icon name="arrowRight" />}>
        Filter
      </Button>
    </View>
  );
}
