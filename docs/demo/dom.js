// A small DOM builder and a small comparison. Text always becomes a text node: the name of a
// program or of a file can never add markup here.

const SVG = "http://www.w3.org/2000/svg";
const LIVE = new Set(["value", "checked", "disabled"]);

function build(node, props, children) {
  node.props = props ?? {};
  for (const [key, value] of Object.entries(node.props)) set(node, key, value);
  node.append(...children.flat(4).filter((child) => child !== null && child !== undefined && child !== false && child !== ""));
  return node;
}

function set(node, key, value) {
  if (key === "key" || key === "mount") return;
  if (key.startsWith("on")) node[key] = value ?? null;
  // Through the style object, because the page forbids styles written in attributes.
  else if (key === "vars") for (const [name, number] of Object.entries(value)) node.style.setProperty(name, number);
  else if (LIVE.has(key)) node[key] = value ?? false;
  else if (value === null || value === undefined || value === false) node.removeAttribute(key);
  else node.setAttribute(key, value === true ? "" : value);
}

/** h("p", { class: "soft" }, "text", node) */
export const h = (tag, props, ...children) => build(document.createElement(tag), props, children);
export const s = (tag, props, ...children) => build(document.createElementNS(SVG, tag), props, children);

const same = (a, b) => a.nodeType === b.nodeType && a.nodeName === b.nodeName && a.props?.key === b.props?.key;

/** Makes the children of `target` look like `wanted`, and touches only what is different. */
export function morph(target, wanted) {
  const old = [...target.childNodes];
  let place = 0;
  for (const next of wanted) {
    let index = old.findIndex((node) => node && same(node, next));
    // Without a key, only the node at the same place can be the same one.
    if (index >= 0 && !next.props?.key && index !== old.findIndex(Boolean)) index = -1;
    const kept = index >= 0 ? old[index] : null;
    if (kept) {
      old[index] = null;
      update(kept, next);
    }
    const node = kept ?? next;
    if (target.childNodes[place] !== node) target.insertBefore(node, target.childNodes[place] ?? null);
    place++;
  }
  for (const node of old) node?.remove();
}

function update(node, next) {
  if (node.nodeType === Node.TEXT_NODE) {
    if (node.data !== next.data) node.data = next.data;
    return;
  }
  for (const key of Object.keys(node.props)) if (!(key in next.props)) set(node, key, null);
  for (const [key, value] of Object.entries(next.props)) {
    // What the person is typing or choosing belongs to them.
    if (LIVE.has(key) ? node[key] !== (value ?? false) : key.startsWith("on") || key === "vars" || node.props[key] !== value) set(node, key, value);
  }
  node.props = next.props;
  morph(node, [...next.childNodes]);
}

const ICONS = {
  back: "M19 12H5M11 6l-6 6 6 6",
  next: "M5 12h14M13 6l6 6-6 6",
  close: "M6 6l12 12M18 6 6 18",
  less: "M6 12h12",
  more: "M6 12h12M12 6v12",
  hidden: "M4 4l16 16M9.9 5.8A9.6 9.6 0 0 1 12 5.5c5 0 8 4 9 6.5a14 14 0 0 1-2.6 3.7M6.3 7.7A13.6 13.6 0 0 0 3 12c1 2.5 4 6.5 9 6.5 1.5 0 2.800-.3 4-.9",
};
export const icon = (name) => s("svg", { class: "icon", viewBox: "0 0 24 24", "aria-hidden": "true" }, s("path", { d: ICONS[name] }));

/** The mark: the peephole of a door, which is also the eye of the fish. */
export const mark = () => s("svg", { class: "mark", viewBox: "0 0 32 32", "aria-hidden": "true" },
  s("circle", { class: "mark-ring", cx: 16, cy: 16, r: 13 }), s("circle", { class: "mark-iris", cx: 16, cy: 16, r: 8.6 }), s("circle", { class: "mark-pupil", cx: 16, cy: 16, r: 4.6 }), s("circle", { class: "mark-light", cx: 18.4, cy: 13.6, r: 1.5 }));

export const plural = (count, one, many = `${one}s`) => `${count.toLocaleString("fr-FR")} ${count > 1 ? many : one}`;

const HOUR = new Intl.DateTimeFormat("fr-FR", { hour: "2-digit", minute: "2-digit", second: "2-digit" });
const DAY = new Intl.DateTimeFormat("fr-FR", { day: "numeric", month: "long", hour: "2-digit", minute: "2-digit" });
export const hour = (time) => HOUR.format(time);
export const day = (time) => DAY.format(time);

/** 3421 microseconds are easier to feel as 3,4 ms. */
export const duration = (us) => `${(us / 1000).toLocaleString("fr-FR", { maximumFractionDigits: us < 10_000 ? 1 : 0 })} ms`;

let hiding = 0;
export function say(text) {
  const news = document.getElementById("news");
  clearTimeout(hiding);
  news.replaceChildren(h("p", null, text));
  hiding = setTimeout(() => news.replaceChildren(), 7000);
}

/** Asks before doing something that cannot be undone. */
export function ask({ title, text, yes, danger = true }) {
  return new Promise((resolve) => {
    const close = (answer) => { box.close(); box.remove(); resolve(answer); };
    const box = h("dialog", { "aria-labelledby": "ask", oncancel: () => close(false) },
      h("h2", { id: "ask" }, title), h("p", { class: "soft" }, text),
      h("div", { class: "actions" }, h("button", { class: danger ? "danger" : "primary", onclick: () => close(true) }, yes), h("button", { onclick: () => close(false) }, "Annuler")));
    document.body.append(box);
    box.showModal();
  });
}
