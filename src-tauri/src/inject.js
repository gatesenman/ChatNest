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
      // Restore what the page shows *now*; the cached title can be stale (it is ""
      // at document-start), and restoring that wiped "(3) …" unread counts.
      const prev = document.title.startsWith(PREFIX) ? realTitle : document.title;
      realTitle = prev;
      document.title = PREFIX + toHex(data);
      setTimeout(() => {
        if (document.title.startsWith(PREFIX)) document.title = prev || "";
      }, 40);
    } catch (error) {
      /* the page can lock the title; the native title event is the other path */
    }
  }

  if (window.__chatnestTile) return;
  window.__chatnestTile = true;

  function send(partial) {
    const data = JSON.stringify({ id: TILE_ID, token: TILE_TOKEN, ...partial });
    titleBus(data);
    const invoke = window.__TAURI_INTERNALS__ && window.__TAURI_INTERNALS__.invoke;
    if (!invoke) return;
    Promise.resolve()
      .then(() => invoke("report_tile", { payload: data }))
      .catch(() => {});
  }

  // Notifications. On Windows the host intercepts WebView2's own notifications
  // (page `new Notification` and service-worker `showNotification` alike), which keeps
  // real click semantics. Elsewhere this shim reports them and replays clicks.
  const NATIVE_NOTIFY = "__CHATNEST_NATIVE__" === "1";
  if (!NATIVE_NOTIFY) {
    const clickHandlers = new Map();
    let seq = 0;
    const report = (title, options, onClick) => {
      const nid = "p" + Date.now().toString(36) + "-" + (seq += 1);
      clickHandlers.set(nid, onClick);
      if (clickHandlers.size > 50) clickHandlers.delete(clickHandlers.keys().next().value);
      const body = options && options.body ? String(options.body).slice(0, 240) : "";
      send({ kind: "notification", title: title == null ? "" : String(title).slice(0, 120), body, nid });
    };
    window.__chatnestNotifyClick = (nid) => {
      const handler = clickHandlers.get(nid);
      clickHandlers.delete(nid);
      try {
        window.focus();
      } catch (error) {
        /* ignore */
      }
      if (handler) handler();
    };
    try {
      class ChatNestNotification extends EventTarget {
        constructor(title, options) {
          super();
          const opts = options || {};
          this.title = title == null ? "" : String(title);
          this.body = opts.body == null ? "" : String(opts.body);
          this.tag = opts.tag == null ? "" : String(opts.tag);
          this.data = opts.data === undefined ? null : opts.data;
          this.icon = opts.icon || "";
          this.silent = !!opts.silent;
          this.onclick = null;
          this.onclose = null;
          this.onshow = null;
          this.onerror = null;
          const fire = (type) => {
            const event = new Event(type, { cancelable: true });
            this.dispatchEvent(event);
            const own = this["on" + type];
            if (typeof own === "function") own.call(this, event);
          };
          report(this.title, opts, () => fire("click"));
          setTimeout(() => fire("show"), 0);
          this.close = () => fire("close");
        }
        static get permission() {
          return "granted";
        }
        static requestPermission(callback) {
          if (typeof callback === "function") callback("granted");
          return Promise.resolve("granted");
        }
        static get maxActions() {
          return 2;
        }
      }
      Object.defineProperty(window, "Notification", { value: ChatNestNotification, writable: true, configurable: true });
    } catch (error) {
      /* keep the page's own Notification if the engine refuses the override */
    }
    try {
      const proto = window.ServiceWorkerRegistration && window.ServiceWorkerRegistration.prototype;
      if (proto && typeof proto.showNotification === "function") {
        proto.showNotification = function showNotification(title, options) {
          report(title, options || {}, () => {});
          return Promise.resolve();
        };
      }
    } catch (error) {
      /* ignore */
    }
  }

  window.addEventListener(
    "keydown",
    (event) => {
      const mod = event.ctrlKey || event.metaKey;
      if (!mod || event.altKey) return;
      const key = /^Digit[1-9]$/.test(event.code) ? event.code.slice(5) : event.code === "Digit0" ? "0" : event.key;
      if (/^[1-9]$/.test(key) || key === "+" || key === "=" || key === "-" || key === "_" || key === "0" || key === ",") {
        send({ kind: "hotkey", key });
        event.preventDefault();
        event.stopPropagation();
      }
    },
    true,
  );

  // Per-site unread recipes (selectors in the spirit of Ferdium/Rambox recipes; the
  // title "(n)" path in Rust still runs for every site).
  function sumText(selector, root) {
    const nodes = (root || document).querySelectorAll(selector);
    let total = 0;
    let seen = false;
    for (const node of nodes) {
      const raw = (node.textContent || node.getAttribute("aria-label") || "").trim();
      const match = /(\d{1,4})/.exec(raw);
      if (match) {
        total += Number(match[1]);
        seen = true;
      } else if (raw === "" || raw === "•") {
        total += 1;
        seen = true;
      }
    }
    return seen ? total : 0;
  }
  const host = location.hostname;
  const RECIPES = [
    [/^web\.whatsapp\.com$/, () => sumText('#pane-side span[aria-label*="nread"], #pane-side span[aria-label*="未读"]')],
    [/^web\.telegram\.org$/, () => sumText(".chatlist .badge-unread:not(.is-muted), .chat-list .ChatBadge.unread:not(.muted), .chat-list .ChatBadge:not(.muted):not(.pinned):not(.mention)")],
    [/(^|\.)wx\.qq\.com$|^web\.wechat\.com$|^wx2\.qq\.com$/, () => sumText(".chat_item .web_wechat_reddot_middle, .chat_item .web_wechat_reddot")],
    [/^discord\.com$/, () => sumText('[class*="numberBadge"], [class*="lowerBadge"] [class*="numberBadge"]')],
    [/^app\.slack\.com$/, () => sumText(".p-channel_sidebar__badge, .p-channel_sidebar__channel--unread .p-channel_sidebar__badge")],
    [/^chat\.zalo\.me$/, () => sumText("#conversationList .z-noti-badge, .conv-item .unread-badge")],
    [/^im\.dingtalk\.com$/, () => sumText(".conv-item .unread-num, .conv-list .unread-num")],
    [/(^|\.)feishu\.cn$|(^|\.)larksuite\.com$/, () => sumText(".feed-card .ud__badge__count, .larkc-badge-count")],
    [/^app\.element\.io$/, () => sumText(".mx_RoomSublist .mx_NotificationBadge_count")],
    [/^web\.snapchat\.com$/, () => sumText('[class*="unread"] [class*="count"]')],
    [/^mail\.google\.com$/, () => null],
    [/^outlook\.(live|office)\.com$/, () => {
      const node = document.querySelector('[title="Inbox"] span[class*="count"], [title="收件箱"] span[class*="count"]');
      return node ? Number((node.textContent || "0").replace(/\D/g, "") || 0) : null;
    }],
  ];
  const recipe = (RECIPES.find(([pattern]) => pattern.test(host)) || [])[1];
  let lastRecipe = -1;

  function scan() {
    if (recipe) {
      const count = recipe();
      if (typeof count === "number" && Number.isFinite(count)) {
        if (count !== lastRecipe) {
          lastRecipe = count;
          send({ kind: "dom", count });
        }
        return;
      }
    }
    const nodes = document.querySelectorAll("[aria-label]");
    let found = null;
    const limit = Math.min(nodes.length, 250);
    for (let index = 0; index < limit; index += 1) {
      const label = nodes[index].getAttribute("aria-label") || "";
      const match = /(\d{1,4})\s+unread/i.exec(label) || /unread[^\d]{0,12}(\d{1,4})/i.exec(label) || /(\d{1,4})\s*条未读/.exec(label) || /未读[^\d]{0,6}(\d{1,4})/.exec(label);
      if (match) found = Math.max(found || 0, Number(match[1]));
    }
    if (found != null) send({ kind: "dom", count: found });
  }

  // Fit-to-width: tell the host when the document is wider than the pane so it can
  // zoom out a little instead of leaving a horizontal scrollbar (fixed min-width sites).
  if (window.top === window) {
    let lastNeed = 0;
    let lastHost = "";
    const measure = () => {
      const root = document.documentElement;
      if (!root || !document.body) return;
      if (location.host !== lastHost) {
        lastHost = location.host;
        lastNeed = 0;
        send({ kind: "page", host: location.host });
      }
      const rootX = getComputedStyle(root).overflowX;
      const bodyX = getComputedStyle(document.body).overflowX;
      if (rootX === "hidden" || rootX === "clip" || bodyX === "hidden" || bodyX === "clip") return;
      const need = root.scrollWidth;
      const have = root.clientWidth;
      // A minimized or collapsed window reports a few px; nothing to fit there.
      if (have < 320) return;
      if (need - have > 8 && need !== lastNeed) {
        lastNeed = need;
        send({ kind: "overflow", host: location.host, need, have });
      }
    };
    window.__chatnestMeasure = measure;
    window.addEventListener("resize", () => setTimeout(measure, 250));
    window.addEventListener("load", () => setTimeout(measure, 400));
    setInterval(measure, 2000);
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
