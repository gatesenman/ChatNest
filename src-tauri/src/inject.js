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

  function cssEscape(value) {
    if (typeof CSS !== "undefined" && CSS.escape) return CSS.escape(value);
    return String(value).replace(/\\/g, "\\\\").replace(/"/g, '\\"');
  }

  // Open a captured thread when the user clicks it in the messages page.
  window.__chatnestOpen = (link, thread) => {
    try {
      if (thread) {
        const el = document.querySelector(
          '[data-chatnest-thread="' + cssEscape(thread) + '"], [data-thread="' + cssEscape(thread) + '"]',
        );
        if (el) {
          el.click();
          return;
        }
      }
      if (link) {
        const abs = link.startsWith("http") ? link : new URL(link, location.href).href;
        const nodes = document.querySelectorAll("a[href]");
        for (let i = 0; i < nodes.length; i += 1) {
          const href = nodes[i].href;
          if (href === abs || href === link || nodes[i].getAttribute("href") === link) {
            nodes[i].click();
            return;
          }
        }
        if (abs.startsWith(location.origin)) location.href = abs;
      }
    } catch (error) {
      /* click-through is best-effort */
    }
  };

  // Notifications. On Windows, WebView2 NotificationReceived is the native path
  // (page `new Notification` and service-worker `showNotification`). This shim
  // still reports as a fallback; the host dedupes. showNotification calls through
  // to the original so SW notificationclick can still fire via ReportClicked.
  const NATIVE_NOTIFY = "__CHATNEST_NATIVE__" === "1";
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
  if (!NATIVE_NOTIFY) {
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
  }
  try {
    const proto = window.ServiceWorkerRegistration && window.ServiceWorkerRegistration.prototype;
    if (proto && typeof proto.showNotification === "function") {
      const original = proto.showNotification;
      proto.showNotification = function showNotification(title, options) {
        const result = original.apply(this, arguments);
        report(title, options || {}, () => {});
        return result;
      };
    }
  } catch (error) {
    /* ignore */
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

  function textOf(node) {
    if (!node) return "";
    return (node.getAttribute && (node.getAttribute("title") || node.getAttribute("aria-label"))) || node.textContent || "";
  }
  function firstText(root, selector) {
    if (!root) return "";
    const node = selector ? root.querySelector(selector) : root;
    return (textOf(node) || "").replace(/\s+/g, " ").trim();
  }
  function unreadOf(root, selector) {
    if (!root) return 0;
    const node = selector ? root.querySelector(selector) : null;
    const raw = node ? textOf(node) : "";
    const match = /(\d{1,4})/.exec(raw);
    if (match) return Number(match[1]);
    if (node) return 1;
    const label = (root.getAttribute && (root.getAttribute("aria-label") || root.getAttribute("title"))) || "";
    const hit = /(\d{1,4})\s*(unread|未读|条未读)/i.exec(label) || /(unread|未读)[^\d]{0,8}(\d{1,4})/i.exec(label);
    if (hit) return Number(hit[1] && /\d/.test(hit[1]) ? hit[1] : hit[2] || 1);
    if (/未读|unread/i.test(label)) return 1;
    return 0;
  }
  function pack(title, body, link, thread, unread) {
    const item = {
      title: String(title || "").slice(0, 160),
      body: String(body || "").slice(0, 400),
      link: String(link || "").slice(0, 500),
      thread: String(thread || "").slice(0, 200),
      unread: typeof unread === "number" && unread > 0 ? unread : 1,
    };
    if (!item.title && !item.body) return null;
    return item;
  }
  function list(root, rowSel, pick) {
    const rows = (root || document).querySelectorAll(rowSel);
    const items = [];
    const limit = Math.min(rows.length, 40);
    for (let i = 0; i < limit; i += 1) {
      try {
        const item = pick(rows[i]);
        if (item) items.push(item);
      } catch (error) {
        /* a detached node is fine; the next row is tried */
      }
    }
    return items;
  }
  function hrefOf(node) {
    const a = node && (node.closest && node.closest("a[href]")) || (node && node.querySelector && node.querySelector("a[href]"));
    if (!a) return "";
    const href = a.getAttribute("href") || "";
    if (!href || href === "#" || href.startsWith("javascript:")) return "";
    try {
      return new URL(href, location.href).href;
    } catch (error) {
      return href;
    }
  }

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

  // In-app (站内信) adapters: read the page's own visible conversation / inbox
  // rows. Selectors follow each product's public web UI. Fixture pages in
  // selftest use the same contracts so a capture is proven from real DOM, not
  // a pre-seeded database.
  const ADAPTERS = [
    [
      /(^|\.)wx\.qq\.com$|^web\.wechat\.com$|^wx2\.qq\.com$/,
      () =>
        list(document, ".chat_item", (row) => {
          const title = firstText(row, ".nickname");
          const body = firstText(row, ".info .msg, .ext .msg, .msg");
          const unread = unreadOf(row, ".web_wechat_reddot_middle, .web_wechat_reddot");
          if (!unread) return null;
          return pack(title, body, hrefOf(row), row.getAttribute("data-chatnest-thread") || title, unread);
        }),
    ],
    [
      /^web\.whatsapp\.com$/,
      () =>
        list(document, '#pane-side [role="listitem"], #pane-side [role="row"], #pane-side [data-chatnest-thread]', (row) => {
          const title = firstText(row, '[data-chatnest-name], span[title], [dir="auto"]');
          const body = firstText(row, "[data-chatnest-body], span[title] + span, span[dir=ltr], span[dir=auto]:last-of-type");
          const unread = unreadOf(row, 'span[aria-label*="nread"], span[aria-label*="未读"], [data-chatnest-unread]');
          if (!unread) return null;
          return pack(title, body === title ? "" : body, hrefOf(row), row.getAttribute("data-chatnest-thread") || title, unread);
        }),
    ],
    [
      /^web\.telegram\.org$/,
      () =>
        list(document, ".chatlist-chat, .Chat, .chat-list .chat-item, [data-chatnest-thread]", (row) => {
          const title = firstText(row, ".peer-title, .ChatInfo .title, .user-title, [data-chatnest-name], .dialog-title");
          const body = firstText(row, ".dialog-subtitle, .ChatMessage, [data-chatnest-body], .message-text");
          const unread = unreadOf(row, ".badge-unread, .ChatBadge.unread, .unread, [data-chatnest-unread]");
          if (!unread) return null;
          return pack(title, body, hrefOf(row), row.getAttribute("data-chatnest-thread") || title, unread);
        }),
    ],
    [
      /^mail\.google\.com$/,
      () =>
        list(document, 'tr.zA, div[role="main"] div[role="row"][data-legacy-message-id], [data-chatnest-thread]', (row) => {
          const title = firstText(row, ".yW, [data-chatnest-name], span[email], span[name]");
          const subject = firstText(row, ".y6, [data-legacy-thread-id] span, [data-chatnest-body]");
          const snippet = firstText(row, ".y2");
          const unread = row.classList.contains("zE") || row.getAttribute("data-unread") === "1" || unreadOf(row, "[data-chatnest-unread]") > 0;
          if (!unread) return null;
          const body = [subject, snippet].filter(Boolean).join(" — ");
          return pack(title, body, hrefOf(row), row.getAttribute("data-legacy-thread-id") || row.getAttribute("data-chatnest-thread") || title, 1);
        }),
    ],
    [
      /^outlook\.(live|office|office365)\.com$/,
      () =>
        list(document, '[role="option"][aria-label], [data-convid], [data-chatnest-thread]', (row) => {
          const label = (row.getAttribute("aria-label") || "").trim();
          const title = firstText(row, "[data-chatnest-name]") || (label.split(",")[0] || "").trim();
          const body = firstText(row, "[data-chatnest-body]") || label;
          const unread = /unread|未读/i.test(label) || unreadOf(row, "[data-chatnest-unread]") > 0;
          if (!unread) return null;
          return pack(title, body === title ? "" : body, hrefOf(row), row.getAttribute("data-convid") || row.getAttribute("data-chatnest-thread") || title, 1);
        }),
    ],
    [
      /^(www\.)?messenger\.com$/,
      () =>
        list(document, 'a[href*="/t/"], [data-chatnest-thread]', (row) => {
          const title = firstText(row, "span[dir=auto], [data-chatnest-name]");
          const body = firstText(row, "[data-chatnest-body], span[dir=auto]:last-of-type");
          const unread = unreadOf(row, '[aria-label*="unread"], [data-chatnest-unread]');
          if (!unread) return null;
          return pack(title, body === title ? "" : body, hrefOf(row), row.getAttribute("data-chatnest-thread") || title, unread);
        }),
    ],
    [
      /^(www\.)?instagram\.com$/,
      () =>
        list(document, 'a[href*="/direct/t/"], [data-chatnest-thread]', (row) => {
          const title = firstText(row, "span, [data-chatnest-name]");
          const body = firstText(row, "[data-chatnest-body]");
          const unread = unreadOf(row, "[data-chatnest-unread]") || (/未读|unread/i.test(textOf(row)) ? 1 : 0);
          if (!unread) return null;
          return pack(title, body, hrefOf(row), row.getAttribute("data-chatnest-thread") || title, unread);
        }),
    ],
    [
      /^(www\.)?facebook\.com$/,
      () =>
        list(document, '[data-chatnest-thread], a[href*="/messages/t/"]', (row) => {
          const title = firstText(row, "[data-chatnest-name], span");
          const body = firstText(row, "[data-chatnest-body]");
          const unread = unreadOf(row, "[data-chatnest-unread]");
          if (!unread) return null;
          return pack(title, body, hrefOf(row), row.getAttribute("data-chatnest-thread") || title, unread);
        }),
    ],
    [
      /^(x|twitter)\.com$/,
      () =>
        list(document, '[data-testid="conversation"], [data-chatnest-thread]', (row) => {
          const title = firstText(row, "[data-chatnest-name], span");
          const body = firstText(row, "[data-chatnest-body]");
          const unread = unreadOf(row, "[data-chatnest-unread]");
          if (!unread) return null;
          return pack(title, body, hrefOf(row), row.getAttribute("data-chatnest-thread") || title, unread);
        }),
    ],
    [
      /^(web|im)\.qq\.com$|(^|\.)qq\.com$/,
      () =>
        list(document, ".list_item, .chat-item, [data-chatnest-thread]", (row) => {
          const title = firstText(row, ".member_nick, .nickname, [data-chatnest-name]");
          const body = firstText(row, ".member_msg, .msg, [data-chatnest-body]");
          const unread = unreadOf(row, ".un-read, .unread, [data-chatnest-unread]");
          if (!unread) return null;
          return pack(title, body, hrefOf(row), row.getAttribute("data-chatnest-thread") || title, unread);
        }),
    ],
    [
      /^im\.dingtalk\.com$/,
      () =>
        list(document, ".conv-item, [data-chatnest-thread]", (row) => {
          const title = firstText(row, ".conv-name, .name, [data-chatnest-name]");
          const body = firstText(row, ".conv-msg, .last-msg, [data-chatnest-body]");
          const unread = unreadOf(row, ".unread-num, [data-chatnest-unread]");
          if (!unread) return null;
          return pack(title, body, hrefOf(row), row.getAttribute("data-chatnest-thread") || title, unread);
        }),
    ],
    [
      /(^|\.)feishu\.cn$|(^|\.)larksuite\.com$/,
      () =>
        list(document, ".feed-card, .larkc-list-item, [data-chatnest-thread]", (row) => {
          const title = firstText(row, ".feed-card-title, .title, [data-chatnest-name]");
          const body = firstText(row, ".feed-card-content, .content, [data-chatnest-body]");
          const unread = unreadOf(row, ".ud__badge__count, .larkc-badge-count, [data-chatnest-unread]");
          if (!unread) return null;
          return pack(title, body, hrefOf(row), row.getAttribute("data-chatnest-thread") || title, unread);
        }),
    ],
    [
      /^(www\.)?weibo\.com$/,
      () =>
        list(document, ".notice-item, [class*='NoticeItem'], [data-chatnest-thread]", (row) => {
          const title = firstText(row, ".name, [data-chatnest-name]");
          const body = firstText(row, ".text, [data-chatnest-body]");
          const unread = unreadOf(row, ".woo-badge-num, [data-chatnest-unread]");
          if (!unread) return null;
          return pack(title, body, hrefOf(row), row.getAttribute("data-chatnest-thread") || title, unread);
        }),
    ],
  ];

  function genericItems() {
    return list(document, "[data-chatnest-inbox] [data-chatnest-thread], [data-chatnest-inbox] li, [data-chatnest-inbox] [data-title]", (row) => {
      const title = firstText(row, "[data-chatnest-name]") || row.getAttribute("data-title") || firstText(row, ".title, .name");
      const body = firstText(row, "[data-chatnest-body]") || row.getAttribute("data-body") || firstText(row, ".body, .msg");
      const unread = unreadOf(row, "[data-chatnest-unread]") || Number(row.getAttribute("data-unread") || "1") || 1;
      if (!unread) return null;
      return pack(title, body, hrefOf(row), row.getAttribute("data-chatnest-thread") || title, unread);
    });
  }

  const path = location.pathname || "";
  const pathAdapter = (
    path.startsWith("/inbox-wechat") ? ADAPTERS[0][1] :
    path.startsWith("/inbox-whatsapp") ? ADAPTERS[1][1] :
    path.startsWith("/inbox-telegram") ? ADAPTERS[2][1] :
    path.startsWith("/inbox-gmail") ? ADAPTERS[3][1] :
    path.startsWith("/inbox-outlook") ? ADAPTERS[4][1] :
    path.startsWith("/inbox-messenger") ? ADAPTERS[5][1] :
    path.startsWith("/inbox-instagram") ? ADAPTERS[6][1] :
    path.startsWith("/inbox-facebook") ? ADAPTERS[7][1] :
    path.startsWith("/inbox-x") ? ADAPTERS[8][1] :
    path.startsWith("/inbox-qq") ? ADAPTERS[9][1] :
    path.startsWith("/inbox-dingtalk") ? ADAPTERS[10][1] :
    path.startsWith("/inbox-feishu") ? ADAPTERS[11][1] :
    path.startsWith("/inbox-weibo") ? ADAPTERS[12][1] :
    null
  );
  const adapter = pathAdapter || (ADAPTERS.find(([pattern]) => pattern.test(host)) || [])[1];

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
  let lastInpage = "";

  function scanItems() {
    let items = [];
    if (adapter) {
      try {
        items = adapter() || [];
      } catch (error) {
        items = [];
      }
    }
    if (!items.length) {
      try {
        items = genericItems();
      } catch (error) {
        items = [];
      }
    }
    items = items.filter(Boolean);
    const sig = JSON.stringify(items.map((item) => [item.thread, item.title, item.body, item.unread]));
    if (sig !== lastInpage && items.length) {
      lastInpage = sig;
      send({ kind: "inpage", items });
    }
    return items;
  }

  function scanCount() {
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

  function identityOf() {
    const marked = document.querySelector("[data-chatnest-identity]");
    if (marked) {
      return {
        name: marked.getAttribute("data-chatnest-name") || firstText(marked, "[data-chatnest-name], span") || "",
        email: marked.getAttribute("data-chatnest-email") || "",
        avatar: marked.getAttribute("data-chatnest-avatar") || "",
        platform: marked.getAttribute("data-chatnest-platform") || "",
        protocol: marked.getAttribute("data-chatnest-protocol") || "cookie",
      };
    }
    if (host.indexOf("wx.qq.com") !== -1 || host.indexOf("wechat.com") !== -1) {
      const name = firstText(document, ".header .nickname, .panel .nickname, .nickname");
      if (name) return { name, email: "", avatar: "", platform: "wechat", protocol: "cookie" };
    }
    if (host.indexOf("mail.google.com") !== -1 || host.indexOf("accounts.google.com") !== -1) {
      const email = (document.querySelector('a[aria-label*="@"]') || {}).getAttribute?.("aria-label") || "";
      const name = firstText(document, "img[src*='lh3.googleusercontent'] + *, img[alt]");
      if (email || name) return { name: name || email, email, avatar: "", platform: "google", protocol: "cookie" };
    }
    if (host.indexOf("github.com") !== -1) {
      const login = (document.querySelector('meta[name="user-login"]') || {}).content || firstText(document, ".login, img.avatar");
      if (login) return { name: login, email: "", avatar: "", platform: "github", protocol: "cookie" };
    }
    return null;
  }

  function samlPresent() {
    if (/SAMLResponse=/.test(location.search + location.hash)) return true;
    return !!document.querySelector('input[name="SAMLResponse"], textarea[name="SAMLResponse"]');
  }

  let lastIdentity = "";
  function scanIdentity() {
    const identity = identityOf();
    const saml = samlPresent();
    const key = JSON.stringify(identity || {}) + (saml ? "|saml" : "");
    if (key === lastIdentity) return;
    lastIdentity = key;
    if (identity) {
      send({
        kind: saml ? "saml" : "identity",
        name: identity.name,
        email: identity.email,
        avatar: identity.avatar,
        platform: identity.platform,
        protocol: saml ? "saml-site" : identity.protocol,
      });
    } else if (saml) {
      send({ kind: "saml", name: "", email: "", platform: "", protocol: "saml-site" });
    }
  }

  function scan() {
    scanItems();
    scanCount();
    scanIdentity();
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

  try {
    const observer = new MutationObserver(() => {
      if (window.__chatnestScanSoon) return;
      window.__chatnestScanSoon = true;
      setTimeout(() => {
        window.__chatnestScanSoon = false;
        try {
          scan();
        } catch (error) {
          /* ignore */
        }
      }, 400);
    });
    const startObs = () => {
      if (document.documentElement) observer.observe(document.documentElement, { subtree: true, childList: true, characterData: true });
    };
    if (document.readyState === "loading") document.addEventListener("DOMContentLoaded", startObs);
    else startObs();
  } catch (error) {
    /* MutationObserver can be missing in odd documents */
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
  setTimeout(() => {
    try {
      scan();
    } catch (error) {
      /* first paint may be empty */
    }
  }, 600);
})();
