import { describe, expect, it } from "vitest";
import { removeKeyCommand, serverSteps } from "./ssh-guide";

describe("serverSteps", () => {
  it("fills in the user and allows only suspend by polkit", () => {
    const steps = serverSteps({ sshUser: "media", suspendVia: "polkit" });
    expect(steps).toHaveLength(2);
    const rule = steps[0].command ?? "";
    expect(rule).toContain('subject.user == "media"');
    expect(rule).toContain("org.freedesktop.login1.suspend-multiple-sessions");
    expect(rule.startsWith("sudo tee /etc/polkit-1/rules.d/50-muxo-suspend.rules")).toBe(true);
    expect(steps[1].command).toBe("systemctl suspend");
  });

  it("gives the sudoers rule and the sudo command for sudo", () => {
    const steps = serverSteps({ sshUser: "media", suspendVia: "sudo" });
    expect(steps[0].command).toContain("media ALL=(root) NOPASSWD: /usr/bin/systemctl suspend");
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
    expect(removeKeyCommand(7)).toBe("sed -i '/ muxo-server-7$/d' ~/.ssh/authorized_keys");
  });
});
