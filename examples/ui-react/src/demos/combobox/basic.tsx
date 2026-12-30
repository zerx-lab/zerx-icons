import { Combobox, ComboboxContent, ComboboxEmpty, ComboboxInput, ComboboxList } from "@zerx-ui/react";

const frameworks = ["Next.js", "SvelteKit", "Nuxt", "Remix", "Astro", "SolidStart", "Qwik City", "TanStack Start"];

export default function Basic() {
  return (
    <div style={{ display: "flex", justifyContent: "center", alignItems: "flex-start", height: 328 }}>
      <Combobox items={frameworks}>
        <ComboboxInput aria-label="Framework" placeholder="Search frameworks…" style={{ width: 240 }} />
        <ComboboxContent>
          <ComboboxList />
          <ComboboxEmpty>No framework found</ComboboxEmpty>
        </ComboboxContent>
      </Combobox>
    </div>
  );
}
