import { Catalog } from "./components/Catalog.tsx";
import { Pane, Sidebar, TitleBar } from "./components/Chrome.tsx";
import { SwapDialog, TileMenu } from "./components/Menus.tsx";
import { SettingsDialog } from "./components/Settings.tsx";
import { NetworkDialog } from "./components/Network.tsx";
import { themeStyle } from "./lib/themes.ts";
import { useStore } from "./state.tsx";

export function App() {
  const store = useStore();
  const snap = store.snap;
  if (!snap) return null;
  return (
    <div className="app" data-theme={snap.theme} data-plan={snap.plan} style={themeStyle(snap.theme)}>
      <TitleBar />
      <div className="frame">
        <Sidebar />
        <Pane />
      </div>
      <Catalog />
      <SettingsDialog />
      <TileMenu />
      <SwapDialog />
      <NetworkDialog />
    </div>
  );
}
