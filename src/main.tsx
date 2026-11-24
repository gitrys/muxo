import { StrictMode } from "react";
import { createRoot } from "react-dom/client";
import App from "./App";
import { applyScheme, applyTheme, cachedScheme, cachedTheme } from "./lib/theme";
import "./index.css";

// The first paint in the theme and colour scheme of the last start. Following the system is left
// to useAppearance, which takes over with the setting (D32, D70), so this paint keeps no listener.
const stopFollowing = applyTheme(cachedTheme());
stopFollowing();
applyScheme(cachedScheme());

const root = document.getElementById("root");
if (!root) throw new Error("Missing #root element in index.html");

createRoot(root).render(
  <StrictMode>
    <App />
  </StrictMode>,
);
