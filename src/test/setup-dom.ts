// Setup of the component tests (*.test.tsx, D171), which render into jsdom.
import { cleanup } from "@testing-library/react";
import { afterEach } from "vitest";

// Without Vitest's globals Testing Library does not clean up by itself: each test starts empty.
afterEach(() => {
  cleanup();
});
