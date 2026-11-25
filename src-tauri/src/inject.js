(() => {
  const TILE_ID = "__CHATNEST_ID__";
  const TILE_TOKEN = "__CHATNEST_TOKEN__";
  const PREFIX = "\u2060CN|";

  function toHex(value) {
    const bytes = new TextEncoder().encode(value);
    let out = "";
    for (const byte of bytes) out += byte.toString(16).padStart(2, "0");
    return out;
  }

  let realTitle = document.title || "";
  function rememberTitle() {
    if (!document.title.startsWith(PREFIX)) realTitle = document.title;
  }

  function titleBus(data) {
    try {
      const prev = realTitle;
      document.title = PREFIX + toHex(data);
      setTimeout(() => {
        if (document.title.startsWith(PREFIX)) document.title = prev || "";
      }, 40);
    } catch (error) {
      /* the page can lock the title; the native title event is the other path */
    }
  }

  function send(partial) {
    const data = JSON.stringify({ id: TILE_ID, token: TILE_TOKEN, ...partial });
    const invoke = window.__TAURI_INTERNALS__ && window.__TAURI_INTERNALS__.invoke;
    if (!invoke) {
      titleBus(data);
      return;
    }
    let settled = false;
    const timer = setTimeout(() => {
      if (!settled) titleBus(data);
    }, 500);
    Promise.resolve()
      .then(() => invoke("report_tile", { payload: data }))
      .then(() => {
        settled = true;
        clearTimeout(timer);
      })
      .catch(() => {
        settled = true;
        clearTimeout(timer);
        titleBus(data);
      });
  }

  try {
    function Wrapped(title, options) {
      const body = options && options.body ? String(options.body).slice(0, 180) : "";
      send({ kind: "notification", title: title == null ? "" : String(title).slice(0, 120), body });
    }
    Wrapped.permission = "granted";
    Wrapped.requestPermission = () => Promise.resolve("granted");
    Wrapped.maxActions = 0;
    window.Notification = Wrapped;
  } catch (error) {
    /* keep the page's own Notification if the engine refuses the override */
  }

  window.addEventListener(
    "keydown",
    (event) => {
      const mod = event.ctrlKey || event.metaKey;
      if (!mod || event.altKey) return;
      const key = event.key;
      if (/^[1-9]$/.test(key) || key === "+" || key === "=" || key === "-" || key === "_" || key === "0" || key === ",") {
        send({ kind: "hotkey", key });
        event.preventDefault();
        event.stopPropagation();
      }
    },
    true,
  );

  function scan() {
    const nodes = document.querySelectorAll("[aria-label]");
    let found = null;
    const limit = Math.min(nodes.length, 250);
    for (let index = 0; index < limit; index += 1) {
      const label = nodes[index].getAttribute("aria-label") || "";
      const match = /(\d{1,4})\s+unread/i.exec(label) || /unread[^\d]{0,12}(\d{1,4})/i.exec(label);
      if (match) found = Math.max(found || 0, Number(match[1]));
    }
    if (found != null) send({ kind: "dom", count: found });
  }

  setInterval(() => {
    rememberTitle();
    try {
      scan();
    } catch (error) {
      /* a cross-origin frame can throw; the next tick tries again */
    }
  }, 4000);
  rememberTitle();
})();
