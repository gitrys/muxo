import type { SuspendVia } from "@/bindings";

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

/** The steps to run on the server and in Muxo, with the server's user filled in (or `<user>`). */
export function guideSteps(server: GuideServer): GuideStep[] {
  const user = server.sshUser === "" ? USER_PLACEHOLDER : server.sshUser;
  const sudo = server.suspendVia === "sudo";
  return [
    {
      title: "Check systemd",
      text: `Log in to the server by SSH as ${user} and run this. It prints the systemd version and where systemctl is (usually /usr/bin/systemctl).`,
      command: "systemctl --version && command -v systemctl",
    },
    sudo
      ? {
          title: `Let ${user} run only "systemctl suspend" with sudo`,
          text: "Adds a sudoers rule for this one command and checks it. If step 1 printed another path for systemctl, use that path.",
          command: sudoersRule(user),
        }
      : {
          title: `Let ${user} suspend without a password`,
          text: "Adds a polkit rule that allows only suspend, only for this user. Needs polkit with rules.d (Debian 12, Ubuntu 23.04, Fedora, Arch and newer).",
          command: polkitRule(user),
        },
    {
      title: "Try it on the server",
      text: "It must not ask for a password. The server goes to sleep; wake it with Wake on LAN.",
      command: sudo ? "sudo -n systemctl suspend" : "systemctl suspend",
    },
    {
      title: "Enter the password in Muxo",
      text: `Edit the server, enter the password of ${user} under "SSH password" once and click Save. Muxo adds its own key, which may only suspend, and does not keep the password.`,
    },
    {
      title: "Test",
      text: 'Click "Test": Muxo logs in with its key and leaves without running anything. Suspend then works with one click from the header.',
    },
  ];
}

/** Removes Muxo's key for this server from authorized_keys again (run on the server). */
export function removeKeyCommand(id: number): string {
  return `sed -i '/ muxo-server-${id}$/d' ~/.ssh/authorized_keys`;
}
