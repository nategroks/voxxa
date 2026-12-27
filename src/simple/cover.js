// A card over the window (the set-up guide, the help file, Resume, the suggestion, the Off question) makes both pages
// inert, so Tab stays in the card, and gives focus back once the last card closes. The check page is not on the list:
// it opens inside the page it belongs to, so an inert page would take the check with it. It makes
// what stands beside it there inert itself (health.js).
const CARDS = ["firstrun", "help", "resume", "suggest", "off-confirm"];
let up = false, from = null;

// Call it after a card is shown or hidden, before the card takes focus.
export function cover() {
  const on = CARDS.some((id) => { const card = document.getElementById(id); return !!card && !card.hidden; });
  if (on === up) return;
  up = on;
  if (on) { from = document.activeElement; from?.blur(); } // a card opens with nothing focused: no default button
  for (const id of ["simple", "app"]) document.getElementById(id).inert = on;
  if (!on && from?.isConnected && from.checkVisibility()) from.focus();
}
