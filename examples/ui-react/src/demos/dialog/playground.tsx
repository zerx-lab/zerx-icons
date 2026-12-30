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
  type DialogPosition,
  type DialogSize,
} from "@zerx-ui/react";

interface Props {
  size?: DialogSize;
  position?: DialogPosition;
  showCloseButton?: boolean;
  modal?: boolean;
}

export default function Playground({ size = "sm", position = "center", showCloseButton = true, modal = true }: Props) {
  return (
    <Dialog modal={modal}>
      <DialogTrigger asChild>
        <Button variant="secondary">Open dialog</Button>
      </DialogTrigger>
      <DialogContent size={size} position={position} showCloseButton={showCloseButton}>
        <DialogHeader>
          <DialogTitle>Invite your team</DialogTitle>
          <DialogDescription>Everyone you invite can view and edit this project.</DialogDescription>
        </DialogHeader>
        <DialogFooter>
          <DialogClose asChild>
            <Button variant="ghost">Cancel</Button>
          </DialogClose>
          <DialogClose asChild>
            <Button>Send invites</Button>
          </DialogClose>
        </DialogFooter>
      </DialogContent>
    </Dialog>
  );
}
