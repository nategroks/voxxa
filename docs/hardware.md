# What PC does voxxa need?

For the person who buys or chooses the PC. Every number here is marked. "Measured" means that somebody
timed it, on one PC. "Estimate" means that nobody has tried it.

## What every church needs

| Thing | What | How we know |
|---|---|---|
| PC | Windows 11, 64-bit, 4 processor cores | voxxa runs on one PC like this; other PCs are an estimate |
| Processor | Intel or AMD with AVX2, which most PCs sold since about 2015 have | voxxa is built for it; the year is an estimate |
| Memory | 16 GB | measured with 16 GB; whether 8 GB is enough is not measured |
| Sound | a feed of the singers from the sound desk, into USB or a line input; or, without a desk, a USB microphone near the singers (not measured) | see the [set-up day](playbooks/new-church-set-up-day.md) |
| Screens | one for you, one for the projector | voxxa's window must never be on the projector |
| Internet | once, for the installation and the voice model (75 MB), and for updates | not needed during a service |
| Pedal or Stream Deck | needed if voxxa presses keys for your app ([set-up day](playbooks/new-church-set-up-day.md), part 2); optional for the other apps | it sends F13, F14 and F20. With an app that gets keys, the buttons in voxxa's window cannot move the slides |

## How fast it listens

voxxa listens to a few seconds of sound at a time. One listen is a "pass". A shorter pass lets the slide move sooner. The voice models are,
from small to big, Tiny, Base, Small and Medium. A bigger one hears better and takes longer.

All rows are from one PC with 4 cores and an older graphics card with 2 GB.

| Runs on | Model | Typical pass | 95 of 100 passes are under | How we know |
|---|---|---|---|---|
| processor | Tiny | 1,506 ms | not noted | measured |
| processor, with no graphics driver | Tiny | 1,732 ms | 1,874 ms | measured |
| processor | Small | 12,929 ms, too slow to use | not noted | measured |
| graphics card | Base | 224 ms | 376 ms | measured |
| graphics card | Small | 641 ms | 707 ms | measured |
| graphics card | Medium | did not fit on 2 GB; voxxa used Small | | measured |
| From the first sung word to the slide | all | | | no number yet |

We do not promise how fast a slide follows the singing. A short pass is only a part of that time: voxxa also waits until it has heard
enough words. So a faster PC alone does not make the slides quick (estimate).

The card's memory that voxxa took: Base 371 MiB, Small 795 MiB (measured). The first start after an install takes 15 to 24 seconds on a
graphics card, then 2 to 4 seconds (measured). We have not measured voxxa on the card with a presentation app open beside it.

The setup file for churches runs voxxa on the processor. It does not use a graphics card yet: the one that does is
[only to try](RELEASING.md#8-the-local-way-a-windows-setup-file-from-your-own-pc), and you make it yourself with the
Vulkan SDK. Do not buy a card for it now.

The card can fail during a service, most of all when another program draws on it too: then the driver takes it away from one of them.
A voxxa with a card goes on: the smallest voice model on the PC listens on the processor, so the slides change late, and voxxa tries the
card again by itself. The third failure within ten minutes ends that: the card stays unused until you choose **Songs** more than ten
minutes later, or start voxxa again.

## Which PC for which church

| Church | PC | How we know |
|---|---|---|
| One laptop, one person | the laptop you have, if it meets the first table; Tiny | estimate; we have timed no laptop |
| A slides PC and a few volunteers | 6 cores, 16 GB; room for a graphics card later | estimate |
| A stream, video and a team | 8 cores, 32 GB, a graphics card with 6 GB or more once the setup file for churches can use it | estimate |

Mac and Linux: nothing is measured. Use Windows for a service.

## Check the PC you have

1. Install voxxa and do the [set-up day](playbooks/new-church-set-up-day.md).
2. Sing one song with it, then choose **Off**, then **Songs**.
3. The check now has one more line. **This PC is fast enough.** means that one listen takes a second or less: good. **This PC is slow,
   so I may change slides late.** means that it takes longer. A PC without a graphics card gets that line with Tiny too, so look at the
   slides: if they change too late for your church, this PC is too slow.
4. Do it again with your presentation app open and a video playing. That is how the PC works on a Sunday.

## What not to buy

- A new PC only to make the slides quicker. Wait until the last row of the table has a number.
- A microphone for the room, if the sound desk can give you a feed.
- A second PC for voxxa alone, if your slides app runs on Windows. voxxa runs beside it. If you have ProPresenter on a Mac, it is the
  other way round: voxxa needs a Windows PC on the same network.
