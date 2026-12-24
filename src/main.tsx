import { getCurrentWindow } from "@tauri-apps/api/window";
import { createRoot } from "react-dom/client";
import App from "./App";
import Bar from "./Bar";
import Overlay from "./Overlay";
import "./styles.css";

// All of Jack's windows load this file. The label says which one we are in.
const label = getCurrentWindow().label;
document.documentElement.dataset.window = label;
document.documentElement.toggleAttribute("data-solid", navigator.userAgent.includes("Linux"));
const root = document.getElementById("root")!;
createRoot(root, {
  // Never leave a blank window behind after a crash.
  onUncaughtError(error) {
    console.error(error);
    if (label === "main") {
      root.textContent = "Jack's window hit a problem. Quit Jack from the tray and open it again.";
    }
  },
}).render(label === "overlay" ? <Overlay /> : label === "bar" ? <Bar /> : <App />);
