import { View } from "nsh";
import { Combobox, ComboboxContent, ComboboxEmpty, ComboboxInput, ComboboxList } from "zerx-ui-nsh";

const frameworks = ["Next.js", "SvelteKit", "Nuxt", "Remix", "Astro", "SolidStart", "Qwik City", "TanStack Start"];

export default function Basic() {
  return (
    <View class="h-[328px] flex-row items-start justify-center">
      <Combobox items={frameworks}>
        <ComboboxInput ariaLabel="Framework" placeholder="Search frameworks…" style={{ width: 240 }} />
        <ComboboxContent>
          <ComboboxList />
          <ComboboxEmpty>No framework found</ComboboxEmpty>
        </ComboboxContent>
      </Combobox>
    </View>
  );
}
