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

export default function Basic() {
  return (
    <Dialog>
      <DialogTrigger
        asChild={(props) => (
          <Button {...props} variant="secondary">
            New project
          </Button>
        )}
      />
      <DialogContent>
        <DialogHeader>
          <DialogTitle>Create project</DialogTitle>
          <DialogDescription>A project keeps related files and people together.</DialogDescription>
        </DialogHeader>
        <DialogFooter>
          <DialogClose
            asChild={(props) => (
              <Button {...props} variant="ghost">
                Cancel
              </Button>
            )}
          />
          <DialogClose asChild={(props) => <Button {...props}>Create</Button>} />
        </DialogFooter>
      </DialogContent>
    </Dialog>
  );
}
