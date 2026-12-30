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

export default function Basic() {
  return (
    <Dialog>
      <DialogTrigger asChild>
        <Button variant="secondary">New project</Button>
      </DialogTrigger>
      <DialogContent label="Create project">
        <DialogHeader>
          <DialogTitle>Create project</DialogTitle>
          <DialogDescription>A project keeps related files and people together.</DialogDescription>
        </DialogHeader>
        <DialogFooter>
          <DialogClose asChild>
            <Button variant="ghost">Cancel</Button>
          </DialogClose>
          <DialogClose asChild>
            <Button>Create</Button>
          </DialogClose>
        </DialogFooter>
      </DialogContent>
    </Dialog>
  );
}
