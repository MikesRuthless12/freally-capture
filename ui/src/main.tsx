import { StrictMode } from "react";
import { createRoot } from "react-dom/client";
import { getCurrentWindow } from "@tauri-apps/api/window";

import App from "./App";
import { Projector } from "./panels/Projector";
import { TeleprompterProjector } from "./panels/Teleprompter";
import { MultiviewWindow } from "./panels/MultiviewWindow";
import { initLocale } from "./i18n/t";
import "./styles/global.css";
// Settings ▸ Accessibility: the UI kit's colour-vision, contrast, motion and forced-colours layer.
import "./ui-kit/a11y.css";
// Capture's own meaning colours in each mode, and its high-contrast room.
import "./styles/a11y.css";

const root = document.getElementById("root");
if (!root) {
  throw new Error("index.html is missing #root");
}

// A projector window (CAP-M07) shares this bundle but renders only its clean
// feed. Its target is its window label; it has no settings, so it follows the OS
// language. Any non-Tauri context (tests import App directly) falls back to main.
const label = (() => {
  try {
    return getCurrentWindow().label;
  } catch {
    return "main";
  }
})();
const isProjector = label.startsWith("projector-");
// CAP-N58: the teleprompter projector renders the scrolling script (not a
// compositor feed), so it takes its own branch.
const isTeleprompter = label === "projector-teleprompter";
// The multiview-on-display window (CAP-M07 extension) shares this bundle too.
const isMultiview = label === "multiview";

// The projector/multiview windows have no settings, so they follow the OS language.
if (isProjector || isMultiview) {
  initLocale("auto");
}

createRoot(root).render(
  <StrictMode>
    {isTeleprompter ? (
      <TeleprompterProjector />
    ) : isProjector ? (
      <Projector label={label} />
    ) : isMultiview ? (
      <MultiviewWindow />
    ) : (
      <App />
    )}
  </StrictMode>,
);
