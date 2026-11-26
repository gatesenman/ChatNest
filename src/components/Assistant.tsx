import { useState } from "react";
import { useStore } from "../state.tsx";
import { useT } from "../lib/i18n.ts";
import { Icon, Bot, Copy, Languages, ListTree, LoaderCircle, WandSparkles, X } from "./Icon.tsx";

export function Assistant() {
  const store = useStore();
  const { t } = useT();
  const snap = store.snap;
  const [out, setOut] = useState("");
  const [busy, setBusy] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);
  const open = store.assistant;
  if (!snap || !open) return null;
  const run = async (task: "summarize" | "translate" | "draft") => {
    const id = snap.activeId;
    if (!id) {
      setError(t("assistantNoTile"));
      return;
    }
    setBusy(task);
    setError(null);
    try {
      const context = await store.pageText(id);
      const text = await store.assistantRun(task, id, context);
      setOut(text);
    } catch (caught) {
      setError(String(caught));
    } finally {
      setBusy(null);
    }
  };
  const active = snap.tiles.find((tile) => tile.id === snap.activeId);
  return (
    <aside className="assistant-panel" aria-label={t("assistant")}>
      <header style={{ display: "flex", justifyContent: "space-between", alignItems: "center" }}>
        <h2>
          <Icon icon={Bot} size={18} /> {t("assistant")}
        </h2>
        <button type="button" className="icon-x" onClick={() => void store.setAssistant(false)} aria-label={t("close")}>
          <Icon icon={X} size={18} />
        </button>
      </header>
      <p className="muted">{t("assistantLead", { name: active?.name ?? "—" })}</p>
      {!snap.aiHasKey || !snap.settings.aiEnabled ? <p className="muted">{t("assistantSetup")}</p> : null}
      <div className="assistant-actions">
        <button type="button" className="ghost" disabled={!!busy} onClick={() => void run("summarize")}>
          <Icon icon={busy === "summarize" ? LoaderCircle : ListTree} size={16} /> {t("summarizePage")}
        </button>
        <button type="button" className="ghost" disabled={!!busy} onClick={() => void run("translate")}>
          <Icon icon={busy === "translate" ? LoaderCircle : Languages} size={16} /> {t("translatePage")}
        </button>
        <button type="button" className="ghost" disabled={!!busy} onClick={() => void run("draft")}>
          <Icon icon={busy === "draft" ? LoaderCircle : WandSparkles} size={16} /> {t("draftReply")}
        </button>
      </div>
      {error ? <p className="muted">{error}</p> : null}
      <div className="assistant-out">{out || t("assistantPlaceholder")}</div>
      <div className="assistant-actions">
        <button
          type="button"
          className="ghost"
          disabled={!out}
          onClick={() => {
            void navigator.clipboard.writeText(out);
            store.flash(t("copied"));
          }}
        >
          <Icon icon={Copy} size={16} /> {t("copy")}
        </button>
        <button
          type="button"
          className="primary"
          disabled={!out || !snap.activeId}
          onClick={() => snap.activeId && void store.pageInsert(snap.activeId, out)}
        >
          {t("insertPage")}
        </button>
      </div>
    </aside>
  );
}
