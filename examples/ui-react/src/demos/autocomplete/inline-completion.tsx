import { Autocomplete, AutocompleteContent, AutocompleteInput, AutocompleteList } from "@zerx-ui/react";

const commands = ["git checkout", "git cherry-pick", "git commit", "git fetch", "git rebase", "git stash"];
const modes = [
  { inlineComplete: true, label: "With inline completion" },
  { inlineComplete: false, label: "Without" },
];

export default function InlineCompletion() {
  return (
    <div style={{ display: "flex", flexDirection: "column", justifyContent: "flex-start", alignItems: "center", gap: 16, height: 428 }}>
      {modes.map(({ inlineComplete, label }) => (
        <Autocomplete key={label} items={commands} inlineComplete={inlineComplete}>
          <AutocompleteInput aria-label={label} placeholder={label} style={{ width: 280 }} />
          <AutocompleteContent>
            <AutocompleteList />
          </AutocompleteContent>
        </Autocomplete>
      ))}
    </div>
  );
}
