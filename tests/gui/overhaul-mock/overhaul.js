// tests/gui/overhaul-mock/overhaul.js: the accent picker of the V19a overhaul mock (harness only, never shipped).
// The candidates are overhaul.css's [data-accent] blocks; B is the default (no attribute). FA-81.
(() => {
  const set = (value) => {
    if (value === "b") delete document.documentElement.dataset.accent;
    else document.documentElement.dataset.accent = value;
    for (const r of document.querySelectorAll('input[name="rm-accent"]')) r.checked = r.value === value;
  };
  for (const r of document.querySelectorAll('input[name="rm-accent"]')) r.onchange = () => set(r.value);
  window.__overhaul = { setAccent: set };
})();
