// The moving wave of the light look (src/styles/wave.css): nine sheets of cut paper, one lying over the other. It
// shows how far a download is, or how loud the sound is. It moves only while news of that comes in and stands a second later, it never
// shows more than it was told, and with the animations of the PC off it stands still and only the number and the level change.
const SHEETS = 9, REST_MS = 1000, FRAME_MS = 30; // 30 pictures a second are enough for paper, and half the work

// The upper edge of sheet k, 1 at the back to 9 in front, as a part of the height from the top: u is the way along it, in heights, and
// t the time in seconds. One sheet slides to the left, the next to the right.
export function edge(k, u, t) {
  const d = k % 2 ? 1 : -1;
  const swing = Math.sin(u * (0.55 + 0.07 * k) + 1.9 * k + t * (0.55 + 0.05 * k) * d) + 0.55 * Math.sin(u * (1.25 - 0.06 * k) + 4.1 * k - 0.62 * t) + 0.18 * Math.sin(3.1 * u + 2.3 * k + 0.9 * t * d);
  return (k - 0.35) / SHEETS + 0.115 * swing;
}

// How high the wave stands for a sound (rms), in five steps: 0.3 fills it, as it fills Simple mode's line.
export const rise = (rms) => Math.max(0.25, Math.min(1, Math.round(Math.sqrt(rms / 0.3) * 5) / 5));

// What a wave shows (`done`, `high`, and `phase`: how far the sheets have slid) and what it was told (`toDone`, `toHigh`). `band`: it
// shows a sound, else a download.
export const start = (band = false) => ({ band, phase: 3, done: Number(band), high: band ? 0.25 : 1, toDone: Number(band), toHigh: band ? 0.25 : 1, line: !band, news: -REST_MS, at: 0 });

// News: how much of a download is there, null when nobody knows its size, or how loud the sound is. Silence is no news, nor is a number
// that was known before (`old`).
export function told(s, { percent, level, old }, at) {
  if (level === undefined) {
    s.line = percent !== null;
    s.toDone = s.line ? percent / 100 : 1;
    s.done = s.line ? Math.min(s.done, s.toDone) : 1;
  } else s.toHigh = rise(level);
  if (!old && (level === undefined || level >= 0.01)) s.news = at;
}

// The next picture; true while more of them come.
export function next(s, at, less) {
  const on = !less && at - s.news < REST_MS, nearer = (now, to) => (on ? now + (to - now) / 4 : to);
  if (on) s.phase += Math.min(100, Math.max(0, at - s.at)) / 1000;
  s.at = at;
  [s.done, s.high] = [nearer(s.done, s.toDone), nearer(s.high, s.toHigh)];
  return on;
}

function draw(canvas, s) {
  const [w, h] = [canvas.clientWidth, canvas.clientHeight], k = Math.min(devicePixelRatio, 2.5), size = [Math.round(w * k), Math.round(h * k)];
  if (canvas.width !== size[0] || canvas.height !== size[1]) [canvas.width, canvas.height] = size;
  const g = canvas.getContext("2d"), css = getComputedStyle(canvas), colour = (name) => css.getPropertyValue(`--wave-${name}`).trim();
  const x = w * s.done, step = Math.max(3, h / SHEETS);
  // `paper`: what is not done yet, blank sheets that lie still.
  const sheets = (paper) => {
    const high = paper ? 1 : s.high;
    g.fillStyle = colour(paper ? "paper" : s.band ? "air" : 0);
    g.fillRect(0, 0, w, h);
    for (let n = 1; n <= SHEETS; n++) {
      const top = new Path2D();
      for (let at = -step; at <= w + step; at += step) top.lineTo(at, h - h * (1 - edge(n, (at / h) * (s.band ? 0.62 : 1), paper ? 0 : s.phase)) * high);
      const sheet = new Path2D(top);
      sheet.lineTo(w + step, h * 2);
      sheet.lineTo(-step, h * 2);
      g.save();
      Object.assign(g, { shadowColor: paper ? "rgba(120, 100, 70, 0.16)" : `rgba(8, 40, 44, ${0.5 * high})`, shadowBlur: h * 0.16 * k * high, shadowOffsetY: h * -0.03 * k, fillStyle: colour(paper ? "paper" : n) });
      g.fill(sheet);
      g.restore();
      Object.assign(g, { strokeStyle: `rgba(255, 255, 255, ${paper ? 0.5 : 0.34})`, lineWidth: Math.max(s.band ? 0.4 : 1, h * 0.035 * high) });
      g.stroke(top);
    }
  };
  g.setTransform(k, 0, 0, k, 0, 0);
  if (s.done < 1) sheets(true);
  g.save();
  g.beginPath();
  g.rect(0, 0, x, h);
  g.clip();
  if (x) sheets(false);
  g.restore();
  if (!s.line || !x || s.done === 1) return;
  g.fillStyle = css.color; // the line that says how far, in ink: the colours alone do not say it to every eye
  g.fillRect(x - 0.75, 0, 1.5, h);
}

// The wave on `canvas`; what comes back takes its news. A look without the wave hides the canvas, and then nothing is drawn.
export function wave(canvas, band) {
  const s = start(band), less = matchMedia("(prefers-reduced-motion: reduce)");
  let going = false, drawn = 0;
  const picture = (at) => {
    if (at - drawn < FRAME_MS && going) return requestAnimationFrame(picture);
    drawn = at;
    going = canvas.clientWidth > 0 && next(s, at, less.matches);
    if (canvas.clientWidth) draw(canvas, s);
    if (going) requestAnimationFrame(picture);
  };
  const wake = () => { if (going) return; going = true; s.at = performance.now(); requestAnimationFrame(picture); };
  new ResizeObserver(wake).observe(canvas);
  return (news) => { told(s, news, performance.now()); wake(); };
}
