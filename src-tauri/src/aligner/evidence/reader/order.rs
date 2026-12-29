//! The order in which a song was sung on earlier days, in today's slides, and which slide it expects
//! next. How sure it is depends on how many days saw a step, and not on how often one day saw it.
//! Nothing of it is stored: `practice::carry` works it out from the runs.

use super::{pace::Ended, pace::Steps, ReaderConfig, HEARD};
use std::{cmp::Reverse, collections::BTreeMap};

/// How many slides back a step looks.
const BACK: usize = 3;

/// The slides that may come next, the likeliest first, and whether earlier days are sure of it.
type Next = (Vec<usize>, bool);

/// The slides before, the newest last, and the one that came next; `None` is one that today's song
/// does not have.
type Step = (Vec<Option<usize>>, Option<usize>);

/// One song of today's set, its slides by their numbers.
#[derive(Debug, Clone, Default)]
pub struct Order {
    /// For each slide the first one with the same words: in the steps they are one.
    pub(super) same: Vec<usize>,
    /// Which slides have words, but fewer than the learner asks for: it never hears them.
    unheard: Vec<bool>,
    /// Which slides are switched off: a step goes over them. Empty: none is.
    pub(super) off: Vec<bool>,
    /// Each step, and how many times each day saw it.
    steps: BTreeMap<Step, BTreeMap<String, u32>>,
    /// And how long it took.
    pub(super) took: Steps<usize>,
    /// On which days the song ended, and after which slides. No step says so.
    pub(super) ended: Ended,
    /// Where more than half of the days went from the slide shown, of all that came to it the same
    /// way, those on which the song ended there with them. The pace asks for it, and no other move.
    pub(super) most: Option<usize>,
    /// The slides shown, or sung, up to now; one that stays is there once.
    pub trail: Vec<Option<usize>>,
}

impl Order {
    /// For a song with these slides, each as its words.
    pub fn new(slides: &[Vec<String>]) -> Order {
        let first = |slide| slides.iter().position(|other| other == slide);
        let short = |slide: &Vec<String>| (1..HEARD).contains(&slide.len());
        Order {
            same: slides.iter().filter_map(first).collect(),
            unheard: slides.iter().map(short).collect(),
            ..Order::default()
        }
    }

    /// Add what was sung on this `day`, one after the other.
    pub fn learn(&mut self, day: &str, sung: impl IntoIterator<Item = Option<usize>>) {
        for next in sung {
            let next = next.map(|slide| self.same[slide]);
            for before in self.before() {
                let days = self.steps.entry((before, next)).or_default();
                *days.entry(day.into()).or_default() += 1;
            }
            self.reach(next);
        }
        self.end(day);
    }

    /// Whether one of the slides `to` came after one of the slides `from` before.
    pub fn knows(&self, from: &[usize], to: &[usize]) -> bool {
        let step = |a: usize, b: usize| (vec![Some(self.same[a])], Some(self.same[b]));
        (from.iter()).any(|&a| (to.iter()).any(|&b| self.steps.contains_key(&step(a, b))))
    }

    /// The last three slides up to now, then the last two, then the last.
    pub(super) fn before(&self) -> Vec<Vec<Option<usize>>> {
        let all = self.trail.len().saturating_sub(BACK)..self.trail.len();
        all.map(|from| self.trail[from..].to_vec()).collect()
    }

    fn reach(&mut self, slide: Option<usize>) {
        (self.trail).extend(Some(slide).filter(|slide| self.trail.last() != Some(slide)));
    }

    /// What may come after the slide `shown`; `print` is the next one in print.
    pub fn next(&mut self, shown: usize, print: Option<usize>, cfg: &ReaderConfig) -> Next {
        self.reach(self.same.get(shown).copied());
        let seen = self.before().into_iter().find_map(|before| {
            let steps = self.steps.iter().filter(|step| step.0 .0 == before);
            let all: u32 = steps.clone().map(|x| x.1.len() as u32).sum();
            // The days, and of as many days the times.
            let count = |days: &BTreeMap<_, u32>| (days.len() as u32, days.values().sum::<u32>());
            let mut seen = Vec::from_iter(steps.filter_map(|x| Some((count(x.1), x.0 .1?))));
            seen.sort_by_key(|&(n, slide)| (Reverse(n), slide));
            // More than one slide back only one leading answer counts.
            let level = before.len() > 1 && seen.len() > 1 && seen[0].0 == seen[1].0;
            (!level && !seen.is_empty()).then_some((seen, all, self.ended(&before)))
        });
        let (seen, all, ended) = seen.unwrap_or_default();
        // Of slides with the same words the one that comes next in print.
        let copy = |&(_, slide): &(_, usize)| {
            let mut later = shown + 1..self.same.len();
            later.find(|&i| self.same[i] == slide).unwrap_or(slide)
        };
        // The step leaves out a slide that the learner never hears: it stands right after the slide
        // shown, right before the one that came next, or between them. It may have been sung each
        // time, so the step counts as not seen often enough.
        let across = |slide: usize| {
            let mut near = (shown + 1..slide).chain([shown + 1, slide.wrapping_sub(1)]);
            slide != shown + 1 && near.any(|i| self.unheard.get(i) == Some(&true))
        };
        let first = (seen.first()).filter(|x| !across(copy(x)));
        let (days, times) = first.map_or((0, 0), |x| x.0);
        let sure = days >= cfg.mem_seen.max(1) && f64::from(days) / f64::from(all) >= cfg.mem_share;
        self.most = first.map(copy).filter(|_| 2 * days > all + ended);
        let mut next = Vec::from_iter(seen.iter().map(copy).take(cfg.mem_most));
        next.extend(print.filter(|slide| !next.contains(slide)));
        // A safe move inside a part is given up only for something seen often enough, on one day or
        // on several.
        if !sure && times < cfg.mem_other {
            let beside = (shown + 1..).find(|&i| self.off.get(i) != Some(&true));
            next.sort_by_key(|&slide| Some(slide) != beside);
        }
        (next, sure)
    }
}
