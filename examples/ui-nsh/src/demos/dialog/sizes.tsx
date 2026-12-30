import { View } from "nsh";
import {
  Button,
  Dialog,
  DialogClose,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
  DialogTrigger,
} from "zerx-ui-nsh";

const sizes = [
  ["sm", "Small", 400],
  ["lg", "Large", 540],
  ["xl", "Extra large", 880],
] as const;

export default function Sizes() {
  return (
    <View class="flex-row flex-wrap gap-2">
      {sizes.map(([size, label, width]) => (
        <Dialog>
          <DialogTrigger asChild>
            <Button variant="tertiary">{label}</Button>
          </DialogTrigger>
          <DialogContent size={size} label={`${label} dialog`}>
            <DialogHeader>
              <DialogTitle>{label} dialog</DialogTitle>
              <DialogDescription>Up to {width}px wide.</DialogDescription>
            </DialogHeader>
            <DialogFooter>
              <DialogClose asChild>
                <Button variant="secondary">Done</Button>
              </DialogClose>
            </DialogFooter>
          </DialogContent>
        </Dialog>
      ))}
    </View>
  );
}
