import { cleanup, signal, View } from "nsh";
import { Button, Icon } from "zerx-ui-nsh";

export default function Loading() {
  const publishing = signal(false);
  let timer: number | undefined;
  cleanup(() => clearTimeout(timer));

  const publish = () => {
    publishing.set(true);
    timer = setTimeout(() => publishing.set(false), 2000);
  };

  return (
    <View class="flex-row flex-wrap gap-2">
      <Button loading={publishing()} onClick={publish}>
        Publish
      </Button>
      <Button
        variant="secondary"
        leadingIcon={<Icon d="M20 12a8 8 0 0 1-14 5.3M4 12a8 8 0 0 1 14-5.3M18 3v4h-4M6 21v-4h4" />}
        loading
      >
        Syncing
      </Button>
      <Button disabled>Unavailable</Button>
    </View>
  );
}
