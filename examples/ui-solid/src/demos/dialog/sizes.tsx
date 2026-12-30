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
} from "@zerx-ui/solid";
import { For } from "solid-js";

const sizes = [
  ["sm", "Small", 400],
  ["lg", "Large", 540],
  ["xl", "Extra large", 880],
] as const;

export default function Sizes() {
  return (
    <div style={{ display: "flex", "flex-wrap": "wrap", gap: "8px" }}>
      <For each={sizes}>
        {([size, label, width]) => (
          <Dialog>
            <DialogTrigger
              asChild={(props) => (
                <Button {...props} variant="tertiary">
                  {label}
                </Button>
              )}
            />
            <DialogContent size={size}>
              <DialogHeader>
                <DialogTitle>{label} dialog</DialogTitle>
                <DialogDescription>Up to {width}px wide.</DialogDescription>
              </DialogHeader>
              <DialogFooter>
                <DialogClose
                  asChild={(props) => (
                    <Button {...props} variant="secondary">
                      Done
                    </Button>
                  )}
                />
              </DialogFooter>
            </DialogContent>
          </Dialog>
        )}
      </For>
    </div>
  );
}
