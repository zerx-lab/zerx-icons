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
} from "zerx-ui-nsh";

interface Props {
  size?: DialogSize;
  position?: DialogPosition;
  showCloseButton?: boolean;
  modal?: boolean;
}

export default function Playground(props: Props) {
  return (
    <Dialog modal={props.modal ?? true}>
      <DialogTrigger asChild>
        <Button variant="secondary">Open dialog</Button>
      </DialogTrigger>
      <DialogContent
        size={props.size ?? "sm"}
        position={props.position ?? "center"}
        showCloseButton={props.showCloseButton ?? true}
        label="Invite your team"
      >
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
