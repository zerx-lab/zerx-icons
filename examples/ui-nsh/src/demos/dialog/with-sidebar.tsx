import { Scroll, signal, Text, View } from "nsh";
import {
  Button,
  Dialog,
  DialogContent,
  DialogDescription,
  DialogSettings,
  DialogSettingsPart,
  DialogTitle,
  DialogTrigger,
  Switch,
} from "zerx-ui-nsh";

const sections = {
  General: {
    summary: "How the app starts and behaves.",
    rows: [
      ["Launch at login", "Open the app when you sign in."],
      ["Restore windows", "Reopen what you had open last time."],
      ["Spell checking", "Underline misspelled words as you type."],
    ],
  },
  Notifications: {
    summary: "What is worth interrupting you for.",
    rows: [
      ["Mentions", "Someone writes your name."],
      ["Replies", "Someone answers one of your threads."],
      ["Weekly digest", "A summary every Monday morning."],
    ],
  },
  Privacy: {
    summary: "What others can see about you.",
    rows: [
      ["Read receipts", "Show when you have read a message."],
      ["Online status", "Show when you are active."],
      ["Usage data", "Share anonymous statistics."],
    ],
  },
} as const;

type Section = keyof typeof sections;

const names = Object.keys(sections) as Section[];

export default function WithSidebar() {
  const section = signal<Section>("General");

  return (
    <Dialog>
      <DialogTrigger asChild>
        <Button variant="secondary">Open settings</Button>
      </DialogTrigger>
      <DialogContent size="xl" label="Settings">
        <DialogSettings>
          <DialogSettingsPart name="aside">
            <DialogSettingsPart name="aside-header">
              <DialogTitle>Settings</DialogTitle>
              <View class="absolute w-px h-px overflow-hidden">
                <DialogDescription>Preferences for this workspace.</DialogDescription>
              </View>
            </DialogSettingsPart>
            <View class="gap-0.5 p-2 items-start">
              {names.map((name) => (
                <Button variant="ghost" active={name === section()} onClick={() => section.set(name)}>
                  {name}
                </Button>
              ))}
            </View>
          </DialogSettingsPart>
          <DialogSettingsPart name="main">
            <DialogSettingsPart name="header">
              <DialogSettingsPart name="narrow">
                <Text>Settings</Text>
                <View class="flex-row gap-1" accessibilityLabel="Section">
                  {names.map((name) => (
                    <Button
                      variant="ghost"
                      size="compact"
                      active={name === section()}
                      onClick={() => section.set(name)}
                    >
                      {name}
                    </Button>
                  ))}
                </View>
              </DialogSettingsPart>
              <DialogSettingsPart name="heading">{section()}</DialogSettingsPart>
              <DialogSettingsPart name="subheading">{sections[section()].summary}</DialogSettingsPart>
            </DialogSettingsPart>
            <Scroll class="flex-1">
              <DialogSettingsPart name="body">
                {sections[section()].rows.map(([label, description], index) => (
                  <DialogSettingsPart name="row" last={index === sections[section()].rows.length - 1}>
                    <DialogSettingsPart name="row-text">
                      <DialogSettingsPart name="label">{label}</DialogSettingsPart>
                      <DialogSettingsPart name="description">{description}</DialogSettingsPart>
                    </DialogSettingsPart>
                    <Switch label={label} hideLabel defaultChecked />
                  </DialogSettingsPart>
                ))}
              </DialogSettingsPart>
            </Scroll>
          </DialogSettingsPart>
        </DialogSettings>
      </DialogContent>
    </Dialog>
  );
}
