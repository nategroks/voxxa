#!/usr/bin/env python3
"""The sample songs, drawn by a rule. No song and no recording goes in.

usage: made_up_songs.py            check that every sample set and example holds exactly what the rule draws
       made_up_songs.py --write    write them again

The rule is a row of numbers from one fixed seed. They choose how many words a line has, how long a word is, its letters,
and which word comes again. Nothing else is read, so there is no other text behind these words that anybody could get
back. Set by hand are only the numbers in the tables below, the shape of the one chorus (a call and its answer) and the
apostrophe before one word. The logs in fixtures/recordings hold the same words at the times at which a computer voice said a line: see
"Made-up words" in fixtures/README.md. Standard library only.
"""
import itertools
import json
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
SEED = 39  # the first that draws no word of an English dictionary, and whose logs move the slides when the recordings did
VOWELS, CONSONANTS, RARE = "aeiou", "bdfgjklmnprstvyz", "jqvxz"
# Song by song: its slides, the lines of a slide, and the fewest words of a line (up to three more are drawn).
SLIDES, LINES, WORDS, CHORUS = [4, 4, 5, 3, 4], [4, 4, 4, 7, 4], [6, 8, 7, 6, 7], (2, 1)  # and song 2's chorus is slide 1
PLACES = [("Song A", 0), ("Song B", 1), ("Song C with a Chorus", 2)]
RECORDINGS = {  # fixtures/recordings: its songs in order
    "jump": [1, 3, 0],
    "prayer-before-first-song": [0, 1, 2],
    "prayer-between-songs": [4, 3, 2],
    "prayer-then-reprise": [0, 1, 2],
    "prayer-without-pause": [1, 0, 2],
    "refrain": [2, 4, 1],
}
OPENLYRICS = """<?xml version="1.0" encoding="UTF-8"?>
<song xmlns="http://openlyrics.info/namespace/2009/song" version="0.8">
  <properties>
    <titles>
      <title>Song C with a Chorus</title>
    </titles>
    <authors>
      <author>A. Writer (words)</author>
      <author>B. Composer (music)</author>
    </authors>
    <copyright>Public Domain</copyright>
  </properties>
  <!-- The words are drawn by scripts/fixtures/made_up_songs.py. -->
  <lyrics>
"""


class Rule:
    """The numbers: a linear congruential generator, the same on every PC."""

    def __init__(self, seed):
        self.at = seed

    def below(self, n):
        self.at = (self.at * 6364136223846793005 + 1442695040888963407) % 2**64
        return (self.at >> 33) % n

    def one(self, of):
        return of[self.below(len(of))]


def alike(a, b):
    """The share of letters that two words have in common, in order: from 0.65 on voxxa takes them for one word."""
    row = [0] * (len(b) + 1)
    for x in a:
        before = 0
        for j, y in enumerate(b):
            before, row[j + 1] = row[j + 1], before + 1 if x == y else max(row[j], row[j + 1])
    return 2 * row[-1] / (len(a) + len(b))


class Words:
    """New words, none like another."""

    def __init__(self, rule):
        self.rule, self.all = rule, []
        self.small = [self.new(3) for _ in range(12)]

    def new(self, length):
        for tries in itertools.count(1):
            length += tries % 1000 == 0  # no short word is left that is not like another: take a longer one
            turn = self.rule.below(2)
            hard = RARE if length < 5 else CONSONANTS  # a short word of common letters would often be a real one
            word = "".join(self.rule.one(VOWELS if i % 2 == turn else hard) for i in range(length))
            if all(alike(word, other) < 0.65 for other in self.all):
                self.all.append(word)
                return word

    def line(self, count, own):
        """`count` words: a third are small ones that all songs share, some are the song's own, the others are new."""
        out = []
        while len(out) < count:
            dice = self.rule.below(20)
            word = self.rule.one(self.small) if dice < 7 else self.rule.one(own) if dice < 9 else self.new(4 + self.rule.below(6))
            out += [word] if word not in out[-2:] else []
        return out


def text(line, rule):
    """A line as people write it: a capital, and sometimes a comma."""
    at = 2 + rule.below(len(line) - 3)
    return " ".join([line[0].capitalize(), *line[1:at]]) + (", " if rule.below(2) else " ") + " ".join(line[at:])


def draw():
    """Five songs, each a list of slides and each slide a list of lines; and the words, to draw more from."""
    rule = Rule(SEED)
    words, out = Words(rule), []
    for number, slides in enumerate(SLIDES):
        own, song = [words.new(5 + rule.below(4)) for _ in range(3)], []
        for slide in range(slides):
            if (number, slide) == CHORUS:
                call, answer = words.line(2, own), words.line(4, own)
                hook = " ".join(answer)
                song.append([
                    f"{hook.capitalize()} ({hook})",
                    text(words.line(8, own), rule),
                    " ".join([call[0].capitalize(), call[1] + ",", *call, hook]),
                    " ".join([*call, hook]).capitalize(),
                ])
            else:
                song.append([text(words.line(WORDS[number] + rule.below(4), own), rule) for _ in range(LINES[number])])
        out.append(song)
    out[0][1][0] = "'" + out[0][1][0]  # an apostrophe before a word, as in 'tis
    return out, words


def setlist(places, all_songs):
    """The set's file as text. `places`: (title, song) in order."""
    parts, at = [], 0
    for title, number in places:
        slides = []
        for lines in all_songs[number]:
            slides.append(f'        {{ "id": {at}, "text": {json.dumps(chr(10).join(lines))} }}')
            at += 1
        labels = ""
        if places[0][1] == 2 and number == 2:  # `refrain` is the fixture with section labels
            rows = [("refrain" if i == CHORUS[1] else "verse", i) for i in range(SLIDES[2])]
            rows = ",\n".join(f'        {{ "kind": "{kind}", "slides": [{i}] }}' for kind, i in rows)
            labels = f',\n      "sections": [\n{rows}\n      ]'
        parts.append(f'    {{\n      "title": "{title}",\n      "slides": [\n' + ",\n".join(slides) + f"\n      ]{labels}\n    }}")
    return '{\n  "setlist": [\n' + ",\n".join(parts) + "\n  ]\n}\n"


def examples(all_songs):
    """The files of examples/. The chords are drawn too: they are no tune."""
    song_a, song_b, song_c = all_songs[:3]
    rule = Rule(SEED + 1)

    def chords(line):
        words = line.split()
        for at in (0, 2 + rule.below(len(words) - 2)):
            words[at] = f"[{rule.one(['G', 'C', 'D', 'Em'])}]{words[at]}"
        return " ".join(words)

    verses = [f"Verse {i}\n" + "\n".join(slide) for i, slide in enumerate(song_a, 1)]
    parts = ["{start_of_verse}\n" + "\n".join(map(chords, slide)) + "\n{end_of_verse}" for slide in song_b]
    names = ["v1", "c1", "v2", "v3", "v4"]
    lyrics = [f'    <verse name="{name}">\n      <lines>{"<br/>".join(slide)}</lines>\n    </verse>' for name, slide in zip(names, song_c)]
    return {
        "examples/song-a.txt": "Song A\n\n" + "\n\n".join(verses) + "\n",
        "examples/song-b.chordpro": "{title: Song B}\n{subtitle: Made-up words}\n{key: G}\n\n" + "\n\n".join(parts) + "\n",
        "examples/song-c.openlyrics": OPENLYRICS + "\n".join(lyrics) + "\n  </lyrics>\n</song>\n",
    }


def files():
    """{path: the text it must hold} of every sample set and example."""
    drawn, _ = draw()
    three = setlist(PLACES, drawn)
    out = dict.fromkeys(["setlist.example.json", "src-tauri/tests/fixtures/made-up-set.json", "src-tauri/tests/fixtures/voxxad/three-songs-setlist.json"], three)
    for name, numbers in RECORDINGS.items():
        out[f"fixtures/recordings/{name}/setlist.json"] = setlist([(f"Song {'ABC'[i]}", n) for i, n in enumerate(numbers)], drawn)
    return {**out, **examples(drawn)}


def main(args):
    if args not in ([], ["--write"]):
        sys.exit(__doc__)
    want = files()
    if args:
        for name, body in want.items():
            (ROOT / name).write_bytes(body.encode("utf-8"))
    wrong = [name for name, body in want.items() if (ROOT / name).read_bytes().replace(b"\r\n", b"\n") != body.encode("utf-8")]
    if wrong:
        sys.exit("These files are not what the rule draws. Run made_up_songs.py --write:\n" + "\n".join(wrong))
    print(f"{len(want)} files with sample songs: every word is drawn by the rule")


if __name__ == "__main__":
    main(sys.argv[1:])
