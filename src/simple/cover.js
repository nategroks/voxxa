// A card over the window makes the pages behind it inert, so Tab stays out of them, and gives focus back once the last card
// closes. The set-up guide, the help file and the rehearsal cover the whole window. The Run card's three (Resume, the suggestion, the Off
// question) leave STOP out, which works in every state: in Simple mode the group at the window's foot (STOP, Next, Back one),
// in Advanced mode the STOP of its Slides page. All that is inside an inert element is inert and nothing in it can opt out, so
// for those cards the two pages stay live, and what stands beside the way down to STOP is inert. Two cards can be up at once: the first
// of WHOLE is in front and has the keys, and every other card waits under it (run.css and rehearsal.css draw them in the same order).
const WHOLE = ["firstrun", "help", "rehearsal"], CARDS = ["resume", "suggest", "off-confirm"], LIVE = { simple: "run-bottom", app: "listen-btn" };
const $ = (id) => document.getElementById(id);
const shown = (id) => !!$(id) && !$(id).hidden;
const onStop = (el) => Object.values(LIVE).some((id) => $(id)?.contains(el));
function besideStop() {
  const list = [];
  for (const [page, id] of Object.entries(LIVE)) for (let el = $(id); el.id !== page; el = el.parentElement) list.push(...[...el.parentElement.children].filter((other) => other !== el));
  return list;
}
let up = false, from = null, front = null; // `front`: the card that has the keys

// Who holds what out of reach: a card, and the check page, which opens inside the page it belongs to and covers what stands
// beside it there, STOP too (health.js). An element both hold is live again only when neither does.
const held = { card: [], check: [] };
export function hold(who, list) {
  const was = held[who];
  held[who] = list;
  for (const el of [...was, ...list]) el.inert = Object.values(held).some((l) => l.includes(el));
}

// Is a card up? The window's own keys are off under one, as the page's controls are (main.js).
export const covered = () => up;

// Call it after a card is shown or hidden, before the card takes focus, and after the check page comes or goes.
export function cover() {
  const whole = WHOLE.find(shown), on = !!whole || CARDS.some(shown);
  if (on && !up) from = document.activeElement;
  if (whole && !up) from?.blur();
  hold("card", whole ? ["simple", "app", ...WHOLE, ...CARDS].filter((id) => id !== whole).map($).filter(Boolean) : on ? besideStop() : []);
  // A card opens with no button focused: none is the default. One of the three takes the focus on itself, so the first Tab goes
  // to its first answer and not to a button that moves the slide, but it never takes it from STOP, Next or Back one. The rehearsal takes it
  // too, so it has it when another card over it goes. The guide and the help file place it themselves. A card takes it when it comes to the
  // front, and then only when nothing has it: the window's poll calls this every second, and a person may have gone on to a notice.
  const card = $(whole || CARDS.find(shown))?.firstElementChild, at = document.activeElement;
  if (card && (card !== front || at === document.body) && !onStop(at) && !card.contains(at)) card.focus({ preventScroll: true });
  front = card;
  // The check page may have opened under the card. What had the focus before stands behind it then, and Esc closes it only from inside.
  const check = $("health"), back = check?.checkVisibility() && !check.contains(from) ? check : from;
  if (!on && up && !onStop(document.activeElement) && back?.isConnected && back.checkVisibility()) back.focus();
  up = on;
}
