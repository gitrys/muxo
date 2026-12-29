import { describe, expect, it } from "vitest";
import { hostKeyCommand, removeKeyCommand, serverSteps } from "./ssh-guide";

describe("serverSteps", () => {
  it("fills in the user and allows only suspend by polkit", () => {
    const steps = serverSteps({ sshUser: "media", suspendVia: "polkit" });
    expect(steps).toHaveLength(2);
    const rule = steps[0].command ?? "";
    expect(rule).toContain('subject.user == "media"');
    expect(rule).toContain("org.freedesktop.login1.suspend-multiple-sessions");
    expect(
      rule.startsWith("sudo tee /etc/polkit-1/rules.d/50-muxo-suspend.rules"),
    ).toBe(true);
    expect(steps[1].command).toBe("systemctl suspend");
  });

  it("gives the sudoers rule and the sudo command for sudo", () => {
    const steps = serverSteps({ sshUser: "media", suspendVia: "sudo" });
    expect(steps[0].command).toContain(
      "media ALL=(root) NOPASSWD: /usr/bin/systemctl suspend",
    );
    expect(steps[0].command).toContain("visudo -cf /etc/sudoers.d/muxo");
    expect(steps[1].command).toBe("sudo -n systemctl suspend");
  });

  it("shows the placeholder until the SSH user is entered", () => {
    const steps = serverSteps({ sshUser: "", suspendVia: "polkit" });
    expect(steps[0].command).toContain(`subject.user == "<user>"`);
    expect(steps[0].text).toContain("as <user>");
  });
});

describe("removeKeyCommand", () => {
  it("removes only the line of this server's key", () => {
    const command = removeKeyCommand(7);
    expect(command).toBe(
      "sed -i '/^restrict,command=.* muxo-server-7$/d' ~/.ssh/authorized_keys",
    );
    const pattern = new RegExp(/\/(.*)\/d/.exec(command)?.[1] ?? "");
    const line =
      'restrict,command="systemctl suspend" ssh-ed25519 AAAA muxo-server-7';
    expect(pattern.test(line)).toBe(true);
    expect(pattern.test(line.replace("server-7", "server-17"))).toBe(false);
    // Muxo's key hanging on the user's own (D228): the user's key must stay.
    expect(pattern.test(`ssh-ed25519 BBBB${line}`)).toBe(false);
  });
});

describe("hostKeyCommand (D250)", () => {
  it("reads the key file of the algorithm the server showed", () => {
    expect(hostKeyCommand("ssh-ed25519")).toBe("ssh-keygen -lf /etc/ssh/ssh_host_ed25519_key.pub");
    expect(hostKeyCommand("ecdsa-sha2-nistp256")).toBe("ssh-keygen -lf /etc/ssh/ssh_host_ecdsa_key.pub");
  });
});
