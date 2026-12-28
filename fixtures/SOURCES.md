# Fixture sources

`fixtures/` holds no audio. The recordings of these six fixtures are not in this repository.

| Fixture | Sound | Words here |
|---|---|---|
| `recordings/prayer-then-reprise` | A computer voice (Windows SAPI) reads two verses, a prayer, and the second verse again | Made up |
| `recordings/prayer-without-pause` | The same voice and parts, with the prayer straight after the verses | Made up |
| `recordings/prayer-before-first-song` | The same voice and parts, with the prayer first | Made up |
| `recordings/refrain` | "Microsoft Zira Desktop" reads three verses, with the refrain after each | Made up |
| `recordings/jump` | "Microsoft David Desktop" reads verses 1, 3, 4 and 1 | Made up |
| `recordings/prayer-between-songs` | David reads two verses, Zira a prayer and two verses of the next song | Made up |

The voice read verses from the public domain, and prayers written for voxxa. None of that text is here. The sets hold sample
songs that a script draws by a rule, and the logs hold those songs' words at the times of the recording
([Made-up words](README.md#made-up-words)).

Two sound files are in the repository, for the tests that need a voice, in `src-tauri/tests/fixtures/voxxad/`. The prayers
were written for voxxa, and two free computer voices read them. No installer holds these files.

| File | Voice | The voice learned from |
|---|---|---|
| `prayer.wav` | Piper `en_US-norman-medium` ([model card](https://huggingface.co/rhasspy/piper-voices/blob/main/en/en_US/norman/medium/MODEL_CARD)) | LibriVox recordings, public domain; trained from scratch |
| `prayer-second-voice.wav` | Piper `en_US-john-medium` ([model card](https://huggingface.co/rhasspy/piper-voices/blob/main/en/en_US/john/medium/MODEL_CARD)) | LibriVox recordings, public domain; trained on from the voice `kristin`, which learned from LibriVox recordings only |

The voices come from [rhasspy/piper-voices](https://huggingface.co/rhasspy/piper-voices), which is under the MIT licence.
Each voice has a model card there that names its dataset.

This is synthetic speech with no music. It tests the pipeline and the scoring, not how well voxxa follows a congregation.
Real singing is scored only on your own PC, from `fixtures/private/`
([Private fixtures](README.md#private-fixtures-licensed-songs)).
