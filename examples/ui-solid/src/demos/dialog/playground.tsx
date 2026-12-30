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
} from "@zerx-ui/solid";
import { mergeProps } from "solid-js";

interface Props {
  size?: DialogSize;
  position?: DialogPosition;
  showCloseButton?: boolean;
  modal?: boolean;
}

export default function Playground(input: Props) {
  const props = mergeProps(
    { size: "sm" as const, position: "center" as const, showCloseButton: true, modal: true },
    input,
  );

  return (
    <Dialog modal={props.modal}>
      <DialogTrigger
        asChild={(trigger) => (
          <Button {...trigger} variant="secondary">
            Open dialog
          </Button>
        )}
      />
      <DialogContent size={props.size} position={props.position} showCloseButton={props.showCloseButton}>
        <DialogHeader>
          <DialogTitle>Invite your team</DialogTitle>
          <DialogDescription>Everyone you invite can view and edit this project.</DialogDescription>
        </DialogHeader>
        <DialogFooter>
          <DialogClose
            asChild={(close) => (
              <Button {...close} variant="ghost">
                Cancel
              </Button>
            )}
          />
          <DialogClose asChild={(close) => <Button {...close}>Send invites</Button>} />
        </DialogFooter>
      </DialogContent>
    </Dialog>
  );
}
