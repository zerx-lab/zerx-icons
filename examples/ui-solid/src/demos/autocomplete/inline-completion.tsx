import { Autocomplete, AutocompleteContent, AutocompleteInput, AutocompleteList } from "@zerx-ui/solid";
import { For } from "solid-js";

const commands = ["git checkout", "git cherry-pick", "git commit", "git fetch", "git rebase", "git stash"];
const modes = [
  { inlineComplete: true, label: "With inline completion" },
  { inlineComplete: false, label: "Without" },
];

export default function InlineCompletion() {
  return (
    <div
      style={{
        display: "flex",
        "flex-direction": "column",
        "justify-content": "flex-start",
        "align-items": "center",
        gap: "16px",
        height: "428px",
      }}
    >
      <For each={modes}>
        {(mode) => (
          <Autocomplete items={commands} inlineComplete={mode.inlineComplete}>
            <AutocompleteInput aria-label={mode.label} placeholder={mode.label} style={{ width: "280px" }} />
            <AutocompleteContent>
              <AutocompleteList />
            </AutocompleteContent>
          </Autocomplete>
        )}
      </For>
    </div>
  );
}
