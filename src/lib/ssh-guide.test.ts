import { describe, expect, it } from "vitest";
import { guideSteps, removeKeyCommand } from "./ssh-guide";

describe("guideSteps", () => {
  it("fills in the user and allows only suspend by polkit", () => {
    const steps = guideSteps({ id: 3, sshUser: "media", suspendVia: "polkit" });
    expect(steps).toHaveLength(5);
    const rule = steps[1].command ?? "";
    expect(rule).toContain('subject.user == "media"');
    expect(rule).toContain("org.freedesktop.login1.suspend-multiple-sessions");
    expect(rule.startsWith("sudo tee /etc/polkit-1/rules.d/50-muxo-suspend.rules")).toBe(true);
    expect(steps[2].command).toBe("systemctl suspend");
  });

  it("gives the sudoers rule and the sudo command for sudo", () => {
    const steps = guideSteps({ id: 3, sshUser: "media", suspendVia: "sudo" });
    expect(steps[1].command).toContain("media ALL=(root) NOPASSWD: /usr/bin/systemctl suspend");
    expect(steps[1].command).toContain("visudo -cf /etc/sudoers.d/muxo");
    expect(steps[2].command).toBe("sudo -n systemctl suspend");
  });
});

describe("removeKeyCommand", () => {
  it("removes only the line of this server's key", () => {
    expect(removeKeyCommand(7)).toBe("sed -i '/ muxo-server-7$/d' ~/.ssh/authorized_keys");
  });
});
