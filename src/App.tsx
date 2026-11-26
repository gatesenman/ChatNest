import { Catalog } from "./components/Catalog.tsx";
import { Pane, Sidebar, TitleBar } from "./components/Chrome.tsx";
import { SwapDialog, TileMenu } from "./components/Menus.tsx";
import { SettingsDialog } from "./components/Settings.tsx";
import { NetworkDialog } from "./components/Network.tsx";
import { themeStyle } from "./lib/themes.ts";
import { useStore } from "./state.tsx";
import { Guard } from "./components/Guard.tsx";
import { loadCatalog } from "./lib/catalog.ts";

void loadCatalog();
import { Inbox } from "./components/Inbox.tsx";
import { Assistant } from "./components/Assistant.tsx";

export function App() {
  const store = useStore();
  const snap = store.snap;
  if (!snap) return null;
  return (
    <div className={store.assistant ? "app assistant-open" : "app"} data-theme={snap.theme} data-plan={snap.plan} style={themeStyle(snap.theme)}>
      <Guard name="titlebar">
        <TitleBar />
      </Guard>
      <div className="frame">
        <Guard name="sidebar">
          <Sidebar />
        </Guard>
        <Pane />
        <Assistant />
      </div>
      <Guard name="catalog" resetKey={store.overlay} onClose={store.closeOverlay}>
        <Catalog />
      </Guard>
      <Guard name="settings" resetKey={store.overlay} onClose={store.closeOverlay}>
        <SettingsDialog />
      </Guard>
      <Guard name="menus" resetKey={store.overlay} onClose={store.closeOverlay}>
        <TileMenu />
        <SwapDialog />
      </Guard>
      <Guard name="network" resetKey={store.overlay} onClose={store.closeOverlay}>
        <NetworkDialog />
      </Guard>
      <Guard name="inbox" resetKey={store.overlay} onClose={store.closeOverlay}>
        <Inbox />
      </Guard>
    </div>
  );
}
