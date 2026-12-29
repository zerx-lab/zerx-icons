import { mount, Text, View } from "nsh";
import { Window } from "nsh/desktop";
import { Icon } from "nsh-icon";
import { FileImage as ColorImage, FileLock as ColorLock, Folder as ColorFolder } from "zerx-icons-nsh/color";
import { FileImage as DuotoneImage, FileLock as DuotoneLock, Folder as DuotoneFolder } from "zerx-icons-nsh/duotone";
import { FileImage, FileLock, Folder } from "zerx-icons-nsh/line";
import { FileImage as SolidImage, FileLock as SolidLock, Folder as SolidFolder } from "zerx-icons-nsh/solid";

const STYLES = [
  { name: "line", icons: [Folder, FileImage, FileLock] },
  { name: "solid", icons: [SolidFolder, SolidImage, SolidLock] },
  { name: "duotone", icons: [DuotoneFolder, DuotoneImage, DuotoneLock] },
  { name: "color", icons: [ColorFolder, ColorImage, ColorLock] },
];
const SIZES = [16, 24, 48];

function Samples(props: { label: string }) {
  return (
    <View class="gap-4 p-6 bg-background">
      <Each of={STYLES}>
        {(style) => (
          <View class="flex-row items-center gap-4">
            <Text class="w-20 text-sm text-muted-foreground">{style().name}</Text>
            <Each of={SIZES}>
              {(size) => (
                <View class="flex-row items-center gap-3">
                  <Each of={style().icons}>
                    {(icon) => <Icon icon={icon()} size={size()} class="text-foreground" />}
                  </Each>
                </View>
              )}
            </Each>
          </View>
        )}
      </Each>
      <Icon icon={Folder} size={24} strokeWidth={1.5} label={props.label} class="text-primary" />
    </View>
  );
}

mount(() => (
  <Window id="main" title="Zerx Icons">
    {() => <Samples label="Folder" />}
  </Window>
));
