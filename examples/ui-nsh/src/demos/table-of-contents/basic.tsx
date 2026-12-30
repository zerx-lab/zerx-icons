import { Text, View } from "nsh";
import { TableOfContents, TableOfContentsAnchor, TableOfContentsScroll } from "zerx-ui-nsh";

const sections = [
  { id: "toc-basic-overview", label: "Overview", text: "A short tour of how releases move from a branch to your users." },
  { id: "toc-basic-branches", label: "Branches and reviews", text: "Every change starts on a branch and needs one approval." },
  { id: "toc-basic-checks", label: "Automated checks", text: "Types, tests and size budgets run before anything can merge." },
  { id: "toc-basic-previews", label: "Preview builds", text: "Each pull request gets its own address that lives for a week." },
  { id: "toc-basic-rollout", label: "Staged rollout", text: "Releases reach five percent of traffic first, then everyone." },
  { id: "toc-basic-rollback", label: "Rolling back", text: "One command restores the previous release in under a minute." },
];

const items = sections.map(({ id, label }) => ({ id, label }));

export default function Basic() {
  return (
    <View class="relative w-full h-[380px]">
      <TableOfContentsScroll focusable={false}>
        <View class="pl-[72px] pr-6">
          {sections.map((section) => (
            <View>
              <TableOfContentsAnchor id={section.id}>
                <Text class="pt-6 pb-2 text-base leading-5 font-bold text-foreground">{section.label}</Text>
              </TableOfContentsAnchor>
              <Text class="text-[13px] leading-5 text-muted-foreground">{section.text}</Text>
              <Text class="my-[13px] text-[13px] leading-5 text-muted-foreground">
                Teams usually adjust this step to match how often they ship. Keep the defaults until a release actually
                hurts, then change one thing at a time and write down why.
              </Text>
            </View>
          ))}
        </View>
      </TableOfContentsScroll>
      <View class="absolute top-0 bottom-0 left-6 justify-center">
        <TableOfContents items={items} />
      </View>
    </View>
  );
}
