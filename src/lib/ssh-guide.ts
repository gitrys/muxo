import { SSH_KEY_COMMENT_PREFIX, type SuspendVia } from "@/bindings";

/** One step of the setup guide in Settings › Servers (D51); `command` is shown with "Copy". */
export type GuideStep = { title: string; text: string; command?: string };

type GuideServer = { sshUser: string; suspendVia: SuspendVia };

/** Stands for the SSH user in the commands until one is entered. */
export const USER_PLACEHOLDER = "<user>";

/** The polkit rule: only suspend, only for this user (also with others logged in). */
function polkitRule(user: string): string {
  return [
    "sudo tee /etc/polkit-1/rules.d/50-muxo-suspend.rules > /dev/null <<'EOF'",
    "polkit.addRule(function (action, subject) {",
    '  if ((action.id == "org.freedesktop.login1.suspend" ||',
    '       action.id == "org.freedesktop.login1.suspend-multiple-sessions") &&',
    `      subject.user == "${user}") {`,
    "    return polkit.Result.YES;",
    "  }",
    "});",
    "EOF",
  ].join("\n");
}

/** The sudoers rule: only `systemctl suspend`, checked by visudo before it counts. */
function sudoersRule(user: string): string {
  return [
    `echo '${user} ALL=(root) NOPASSWD: /usr/bin/systemctl suspend' | sudo tee /etc/sudoers.d/muxo > /dev/null`,
    "sudo chmod 440 /etc/sudoers.d/muxo && sudo visudo -cf /etc/sudoers.d/muxo",
  ].join("\n");
}

/** The user in the commands: the server's, or `<user>` until one is entered. */
export function guideUser(sshUser: string): string {
  return sshUser === "" ? USER_PLACEHOLDER : sshUser;
}

/**
 * What to do on the server, once (D51): the rule that lets the user suspend without a password,
 * then a suspend by hand to try it. With the server's user filled in (or `<user>`).
 */
export function serverSteps(server: GuideServer): GuideStep[] {
  const user = guideUser(server.sshUser);
  const sudo = server.suspendVia === "sudo";
  return [
    sudo
      ? {
          title: `Let ${user} run only "systemctl suspend" with sudo`,
          text: `Log in to the server by SSH as ${user} and run this. It adds a sudoers rule for this one command and checks it. Needs systemd; if \`command -v systemctl\` shows another path than /usr/bin/systemctl, use that one.`,
          command: sudoersRule(user),
        }
      : {
          title: `Let ${user} suspend without a password`,
          text: `Log in to the server by SSH as ${user} and run this. It adds a polkit rule that allows only suspend, only for this user. Needs systemd and polkit with rules.d (Debian 12, Ubuntu 23.04, Fedora, Arch and newer).`,
          command: polkitRule(user),
        },
    {
      title: "Try it",
      text: "It must not ask for a password. The server goes to sleep; wake it with Wake on LAN.",
      command: sudo ? "sudo -n systemctl suspend" : "systemctl suspend",
    },
  ];
}

/**
 * Removes Muxo's key for this server from authorized_keys again (run on the server). Only a line
 * that starts as Muxo writes it (`ssh::authorized_line`): an earlier version could hang the key on
 * the user's own, and that line must stay (D228).
 */
export function removeKeyCommand(id: number): string {
  // The key's name comes from the backend (`ssh::key_comment`, D86).
  return `sed -i '/^restrict,command=.* ${SSH_KEY_COMMENT_PREFIX}${id}$/d' ~/.ssh/authorized_keys`;
}

/** Shows the fingerprint of the server's host key, run on the server itself (D250). */
export function hostKeyCommand(algorithm: string): string {
  const kind = algorithm === "ssh-ed25519" ? "ed25519" : algorithm.startsWith("ecdsa-") ? "ecdsa" : "*";
  return `ssh-keygen -lf /etc/ssh/ssh_host_${kind}_key.pub`;
}
