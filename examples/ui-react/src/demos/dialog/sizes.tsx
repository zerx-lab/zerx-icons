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
} from "@zerx-ui/react";

const sizes = [
  ["sm", "Small", 400],
  ["lg", "Large", 540],
  ["xl", "Extra large", 880],
] as const;

export default function Sizes() {
  return (
    <div style={{ display: "flex", flexWrap: "wrap", gap: 8 }}>
      {sizes.map(([size, label, width]) => (
        <Dialog key={size}>
          <DialogTrigger asChild>
            <Button variant="tertiary">{label}</Button>
          </DialogTrigger>
          <DialogContent size={size}>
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
    </div>
  );
}
