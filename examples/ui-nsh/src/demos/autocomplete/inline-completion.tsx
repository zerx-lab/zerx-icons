import { View } from "nsh";
import { Autocomplete, AutocompleteContent, AutocompleteInput, AutocompleteList } from "zerx-ui-nsh";

const commands = ["git checkout", "git cherry-pick", "git commit", "git fetch", "git rebase", "git stash"];
const modes = [
  { inlineComplete: true, label: "With inline completion" },
  { inlineComplete: false, label: "Without" },
];

export default function InlineCompletion() {
  return (
    <View class="h-[428px] items-center gap-4">
      {modes.map(({ inlineComplete, label }) => (
        <Autocomplete items={commands} inlineComplete={inlineComplete}>
          <AutocompleteInput ariaLabel={label} placeholder={label} style={{ width: 280 }} />
          <AutocompleteContent>
            <AutocompleteList />
          </AutocompleteContent>
        </Autocomplete>
      ))}
    </View>
  );
}
