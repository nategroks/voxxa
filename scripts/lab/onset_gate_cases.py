# /// script
# requires-python = ">=3.9"
# dependencies = []
# ///
"""V3b task 1: the onset trigger's gate cases, synthetic and public (ADR-030). Standard library only, fixed seed.
  onset_gate_cases.py <folder>    write the 5 detector WAVs and cases.json (13 cases) into <folder>; never into the repo
  onset_gate_cases.py --self-test run the reference detector and decision rules below over every case in a temp folder
Detector cases: 16 kHz mono 16-bit WAV, `expect` = onset starts in ms (+- tol_ms) or floor limits. Decision cases: a made-up
slide list, heard-word updates [t_ms, slide, words_heard_so_far] (t is when the pass result arrives, pass_ms apart), onsets
[t_ms], quiet spans, and `expect` = [t_ms, slide, why] moves (+ the two clocks where named). The lab prototype reads the same files;
a case it cannot read is "not run". Words are made up; no real audio or lyrics. The reference code here is the spec the prototype
and V11's Rust tests must agree with, not the product."""
import json, math, os, random, statistics, struct, sys, tempfile, wave

SR, FRAME = 16000, 160                                      # 10 ms frames
TOL = 30                                                    # ms, onset timing
EXT = ".w" + "av"                                               # the synthetic files written next to cases.json


def biquad(x, kind, f0, q=0.7071):                          # RBJ cookbook high-pass / low-pass
    w = 2 * math.pi * f0 / SR
    a0 = 1 + math.sin(w) / (2 * q)
    c = math.cos(w)
    b = [(1 + c) / 2, -(1 + c), (1 + c) / 2] if kind == "hp" else [(1 - c) / 2, 1 - c, (1 - c) / 2]
    a1, a2, y, x1, x2, y1, y2 = -2 * c / a0, (1 - math.sin(w) / (2 * q)) / a0, [], 0.0, 0.0, 0.0, 0.0
    for v in x:
        o = (b[0] * v + b[1] * x1 + b[2] * x2) / a0 - a1 * y1 - a2 * y2
        y.append(o); x2, x1, y2, y1 = x1, v, y1, o
    return y


def db(ms):                                                 # mean square -> dBFS
    return 10 * math.log10(ms + 1e-12)


def frames_db(x):                                           # 300-4000 Hz band energy per 10 ms frame
    y = biquad(biquad(x, "hp", 300), "lp", 4000)
    return [db(sum(v * v for v in y[i:i + FRAME]) / FRAME) for i in range(0, len(y) - FRAME + 1, FRAME)]


def detect(x):
    """Floor: starts at the median of the first 100 real (non-digital-silence) frames, follows quiet down at once, rises at
    most 2 dB/s. Onset: above floor + 10 dB for 60 ms after >= 200 ms below floor + 5 dB. Returns (onset ms list, floor per frame)."""
    e, real, floor, floors, onsets = frames_db(x), [], None, [], []
    quiet = hi = before = 0
    fired = False
    for i, v in enumerate(e):
        if floor is None:
            if v > -90:
                real.append(v)
            if len(real) == 100:
                floor = statistics.median(real)
            floors.append(floor if floor is not None else -120.0)
            continue
        floor = v if v < floor else min(v, floor + 0.02)
        floors.append(floor)
        if v > floor + 10:
            if hi == 0:
                before = quiet
            hi += 1
            if hi == 6 and before >= 20 and not fired:
                onsets.append((i - 5) * 10); fired = True
        else:
            hi, fired = 0, False
        quiet = quiet + 1 if v < floor + 5 else 0
    return onsets, floors


def noise(rng, dbfs, ms):
    return [rng.gauss(0, 1) * 10 ** (dbfs / 20) for _ in range(ms * 16)]


def voice(dbfs, ms):                                        # 400 + 800 + 1200 Hz, all inside the band
    a = 10 ** (dbfs / 20) * math.sqrt(2 / 3)
    return [a * sum(math.sin(2 * math.pi * f * n / SR) for f in (400, 800, 1200)) for n in range(ms * 16)]


def hum(freqs, dbfs, ms):
    a = 10 ** (dbfs / 20) * math.sqrt(2)
    return [a * sum(math.sin(2 * math.pi * f * n / SR) for f in freqs) for n in range(ms * 16)]


def wav(path, x):
    with wave.open(path, "wb") as w:
        w.setnchannels(1); w.setsampwidth(2); w.setframerate(SR)
        w.writeframes(b"".join(struct.pack("<h", max(-32768, min(32767, round(v * 32767)))) for v in x))


def detector_cases(rng):
    q = lambda ms, d=-60: noise(rng, d, ms)
    s = [  # (name, samples, expect)
        ("onset_after_breath", q(1100) + q(400, -59) + voice(-34, 1000) + q(500), {"onsets_ms": [1500]}),
        ("no_onset_without_breath", q(1200) + voice(-34, 2000) + voice(-45, 120) + voice(-34, 2000), {"onsets_ms": [1200]}),
        ("hum_alone_never_onsets", hum([60, 180, 300, 420], -66, 5000), {"onsets_ms": []}),  # 4 sines at -66 = -60 dBFS together
        ("onset_floor_starts_from_real_audio", [0.0] * 16000 + q(1500) + voice(-34, 800), {"onsets_ms": [2500]}),
        ("floor_rises_at_most_2_db_per_s", q(1200) + voice(-34, 8000), {"floor_max_rise_db_per_s": 2.0, "step_ms": 1200}),
    ]
    return [{"name": n, "kind": "detector", "wav": n + EXT, "tol_ms": TOL, "expect": ex, "x": x} for n, x, ex in s]


W = [["nolen", "varrim", "teshad", "ouvel", "prinda", "calen"], ["morvik", "sael", "tobrun", "ilda", "quor", "fenmar"],
     ["jaxen", "wil", "dorvat", "pelm", "ruvo", "senti"], ["brask", "olim", "zevin", "harta", "lumo", "vask"]]
REP = ["kari", "dun", "mela", "tro", "sab", "pen", "kari", "dun", "mela"]       # closing 3 words occur 6 words earlier


def run(slides, heard=(), onsets=(), quiet=(), end=0, **kw):
    return dict(slides=slides, heard=[list(h) for h in heard], onsets=list(onsets), quiet=[list(q) for q in quiet], end=end, **kw)


def decision_cases():
    c = lambda n, runs: {"name": n, "kind": "decision", "pass_ms": 1000, "runs": runs}
    mv = lambda *m: {"moves": [list(x) for x in m]}
    return [
        c("fire_on_onset_after_arm", [dict(run(W, [[4200, 0, 5]], [4600], end=4700), expect=mv([4600, 1, "onset"])),
                                      dict(run(W[:3], [[900, 1, 6]], [1300], end=1400, song=[0, 0, 1]), start=1, expect=mv())]),
        c("onset_arms_only_on_last_two_words", [dict(run(W, [[1000, 0, 2]], [1500, 2500], end=2600), expect=mv()),
                                                 dict(run(W, [[1000, 0, 2], [3000, 0, 5]], [1500, 3400], end=3500), expect=mv([3400, 1, "onset"]))]),
        c("no_onset_on_slide_with_repeated_closing_words", [dict(run([REP, W[1]], [[2000, 0, 9]], [2400], end=2500), expect=mv())]),
        c("onset_move_keeps_word_search_width", [dict(run(W, [[4200, 0, 6]], [4700], end=4800),
                                                      expect=dict(mv([4700, 1, "onset"]), word_clock_ms=4200, pace_clock_ms=4700)),
                                                 dict(run(W, [[1000, 0, 5]], [1500], end=5000),   # no dr move 3.5 s after the onset
                                                      expect=dict(mv([1500, 1, "onset"]), word_clock_ms=1000, pace_clock_ms=1500))]),
        c("no_dr_through_quiet", [dict(run(W, [[1000, 0, 4]], [], [[1500, 11500]], end=12000), expect=mv())]),
        c("first_slide_onset_needs_cue_and_quiet",
          [dict(run([[]] + W, [], [3000], end=3100, cue=True, quiet_ms=2600), expect=mv([3000, 1, "onset"])),
           dict(run([[]] + W, [], [3000], end=3100, cue=False, quiet_ms=2600), expect=mv()),
           dict(run([[]] + W, [], [3000], end=3100, cue=True, quiet_ms=1500), expect=mv())]),
        c("no_onset_moves_on_words", [dict(run(W, [[4200, 0, 5], [6200, 1, 2]], [], end=6300), expect=mv([6200, 1, "words"])),
                                      dict(run(W, [[1000, 0, 2]], [1500], end=1600), expect=mv())]),
        c("at_most_3_steps_never_left", [dict(run(W + W, [[1000, 1, 3], [2000, 7, 2]], [], end=2100), start=1, expect=mv([2000, 4, "words"])),
                                         dict(run(W, [[1000, 0, 3]], [], end=1100), start=2, expect=mv())]),
    ]


def repeats(w):                                             # final 3 words occur earlier, more than an echo (4 words) away
    t = w[-3:]
    return any(w[i:i + 3] == t and len(w) - 3 - i > 4 for i in range(len(w) - 3))


def decide(r):
    """Reference rules: the words move the slide (<= 3 steps, never back); an onset moves it one step only when armed (the slide's
    last 2 words heard, no repeated closing words, same song); a leading blank takes an onset only when cued after >= 2 s quiet;
    dead reckoning counts only sounding time. The word clock moves on heard words, the pace clock on any move."""
    S, cur, pos, moves, wclk, pclk, last = r["slides"], r.get("start", 0), 0, [], 0, 0, 0
    song = r.get("song", [0] * len(S))
    sounding = lambda a, b: (b - a) - sum(max(0, min(b, q1) - max(a, q0)) for q0, q1 in r["quiet"])
    ev = sorted([(h[0], 0, h[1], h[2]) for h in r["heard"]] + [(t, 1, 0, 0) for t in r["onsets"]] + [(r["end"], 2, 0, 0)])
    for t, k, s, u in ev:
        dr = pos + 2.0 * sounding(last, t) / 1000                          # 2 words/s while something sounds
        if k != 0 and cur + 1 < len(S) and S[cur] and dr >= len(S[cur]) + 2:
            moves.append([t, cur + 1, "dr"]); cur, pos, pclk, last = cur + 1, 0, t, t
        if k == 0:
            wclk, last = t, t
            if s > cur:
                cur, pos, pclk = min(s, cur + 3), u if s <= cur + 3 else 0, t
                moves.append([t, cur, "words"])
            elif s == cur:
                pos = max(pos, u)
        elif k == 1:
            armed = len(S[cur]) > 0 and pos >= len(S[cur]) - 1 and not repeats(S[cur])
            blank = not S[cur] and r.get("cue") and r.get("quiet_ms", 0) >= 2000
            if (armed or blank) and cur + 1 < len(S) and song[cur + 1] == song[cur]:
                cur, pos, pclk, last = cur + 1, 0, t, t              # dead reckoning restarts at the onset (ADR-030 3)
                moves.append([t, cur, "onset"])
    out = {"moves": moves}
    out.update({"word_clock_ms": wclk, "pace_clock_ms": pclk} if "word_clock_ms" in r["expect"] else {})
    return out


def build(folder):
    rng = random.Random(30)                                  # fixed seed: the same bytes every run
    os.makedirs(folder, exist_ok=True)
    cases = detector_cases(rng) + decision_cases()
    for c in cases:
        if c["kind"] == "detector":
            wav(os.path.join(folder, c["wav"]), c.pop("x"))
    with open(os.path.join(folder, "cases.json"), "w") as f:
        json.dump({"sr": SR, "cases": cases}, f, indent=1, sort_keys=True)
    return cases


def check(folder, cases):
    for c in cases:
        if c["kind"] == "detector":
            with wave.open(os.path.join(folder, c["wav"])) as w:
                assert (w.getframerate(), w.getnchannels(), w.getsampwidth()) == (SR, 1, 2), c["name"]
                x = [v / 32767 for v, in struct.iter_unpack("<h", w.readframes(w.getnframes()))]
            onsets, floors = detect(x)
            ex = c["expect"]
            if "onsets_ms" in ex:
                ok = len(onsets) == len(ex["onsets_ms"]) and all(abs(a - b) <= c["tol_ms"] for a, b in zip(onsets, ex["onsets_ms"]))
                assert ok, (c["name"], onsets, ex)
            else:                                            # floor_rises_at_most_2_db_per_s
                f0, t0 = floors[ex["step_ms"] // 10 - 1], ex["step_ms"]
                assert all(fl <= f0 + ex["floor_max_rise_db_per_s"] * (i * 10 - t0) / 1000 + 0.1 for i, fl in enumerate(floors) if i * 10 > t0), c["name"]
                assert onsets == [t0], (c["name"], onsets)
        else:
            for n, r in enumerate(c["runs"]):
                assert decide(r) == r["expect"], (c["name"], n, decide(r), r["expect"])


def self_test():
    with tempfile.TemporaryDirectory() as a, tempfile.TemporaryDirectory() as b:
        cases = build(a)
        check(a, cases)
        build(b)
        same = all(open(os.path.join(a, n), "rb").read() == open(os.path.join(b, n), "rb").read() for n in sorted(os.listdir(a)))
        assert same and len(cases) == 13 and len(os.listdir(a)) == 6, "not deterministic or the wrong number of files"
        words = {w for s in W + [REP] for w in s}
        assert all(w.isalpha() for w in words)
    print("onset_gate_cases self-test ok")


if __name__ == "__main__":
    if sys.argv[1:] == ["--self-test"]:
        self_test()
    elif len(sys.argv) == 2 and not sys.argv[1].startswith("-"):
        print(f"wrote {len(build(sys.argv[1]))} cases to {sys.argv[1]}")
    else:
        sys.exit("usage: onset_gate_cases.py <folder> | --self-test")
