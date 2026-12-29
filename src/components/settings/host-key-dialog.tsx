import { CopyButton } from "@/components/copy-button";
import { Button } from "@/components/ui/button";
import { Dialog, DialogContent, DialogDescription, DialogTitle } from "@/components/ui/dialog";
import type { HostKeyQuestion } from "@/hooks/use-host-key-question";
import { hostKeyCommand } from "@/lib/ssh-guide";
import { Command } from "./server-ssh";

/** The fingerprint of a server Muxo meets for the first time, to compare before it logs in (D250). */
export function HostKeyDialog({ server, hostKey, onAnswer }: HostKeyQuestion) {
  return (
    <Dialog open onOpenChange={(open) => !open && onAnswer(false)}>
      <DialogContent
        keepOnOutsideClick
        className="flex w-[34rem] max-w-[calc(100vw-2rem)] flex-col gap-3 px-5 pt-4 pb-4"
      >
        <div className="flex flex-col gap-2 pr-8">
          <DialogTitle>Is this {server.name}?</DialogTitle>
          <DialogDescription>
            Muxo connects to {server.address}:{server.sshPort} for the first time and has not sent anything yet. Compare
            the fingerprint of the machine that answered with the one on the server.
          </DialogDescription>
        </div>
        <div className="flex flex-col gap-1">
          <span className="text-xs font-medium">Fingerprint ({hostKey.algorithm})</span>
          <div className="flex items-start gap-1">
            <span className="min-w-0 flex-1 rounded-md bg-muted px-2 py-1.5 font-mono text-xs break-all select-text">
              {hostKey.fingerprint}
            </span>
            <CopyButton text={hostKey.fingerprint} label="Copy the fingerprint" className="shrink-0" />
          </div>
        </div>
        <div className="flex flex-col gap-1">
          <span className="text-xs text-muted-foreground">On the server itself, this command shows it:</span>
          <Command text={hostKeyCommand(hostKey.algorithm)} />
        </div>
        <p className="text-xs text-muted-foreground">
          Muxo remembers it and from then on accepts only this server. If it differs, another machine is answering.
        </p>
        <div className="mt-1 flex justify-end gap-2">
          <Button size="sm" variant="outline" autoFocus onClick={() => onAnswer(false)}>
            Cancel
          </Button>
          <Button size="sm" onClick={() => onAnswer(true)}>
            It matches
          </Button>
        </div>
      </DialogContent>
    </Dialog>
  );
}
