//! How alike two texts are, letter by letter (0-100), and the longest common subsequence under it.
//! One step compares 64 letters (bit-parallel, Hyyrö 2004: a 0 bit marks a place of `a` where the
//! subsequence grows). The numbers are those of the table it replaced (`tests/text_score.rs`).

/// Sliding-window character similarity (rapidfuzz-style partial ratio). 0 for a text with no
/// letter or digit: blank slides joined are a space, which is in every heard text (100).
pub fn partial_ratio(s1: &str, s2: &str) -> f64 {
    if [s1, s2].iter().any(|s| !s.contains(char::is_alphanumeric)) {
        return 0.0;
    }
    let (shorter, longer) = if s1.len() <= s2.len() {
        (s1, s2)
    } else {
        (s2, s1)
    };
    let shorter: Vec<char> = shorter.chars().collect();
    let longer: Vec<char> = longer.chars().collect();
    // `longer` has more bytes but may have fewer letters: then one window, all of it.
    let window = shorter.len().min(longer.len());
    let places = places(&shorter);
    let longer = look_up(&places, &longer);
    let (mut best, mut i) = (0, 0);
    while i + window <= longer.len() {
        let found = common(shorter.len(), &longer[i..i + window]);
        best = best.max(found);
        // Each letter further adds one at most, so no window before this one beats `best`.
        i += best - found + 1;
    }
    (2.0 * best as f64 / (shorter.len() + window) as f64) * 100.0
}

/// The length of the longest common subsequence.
pub fn lcs_length<T: PartialEq>(a: &[T], b: &[T]) -> usize {
    common(a.len(), &look_up(&places(a), b))
}

/// The places of a longest common subsequence of two lists, `a` and `b` items long, the last pair
/// first; `same` compares an item of the one with an item of the other.
pub fn lcs_pairs(a: usize, b: usize, same: impl Fn(usize, usize) -> bool) -> Vec<(usize, usize)> {
    let mut most = vec![vec![0; b + 1]; a + 1];
    for i in 0..a {
        for j in 0..b {
            let one = most[i][j] + u32::from(same(i, j));
            most[i + 1][j + 1] = one.max(most[i][j + 1]).max(most[i + 1][j]);
        }
    }
    let (mut i, mut j, mut pairs) = (a, b, Vec::new());
    while most[i][j] > 0 {
        if most[i - 1][j] == most[i][j] {
            i -= 1;
        } else if most[i][j - 1] == most[i][j] {
            j -= 1;
        } else {
            (i, j) = (i - 1, j - 1);
            pairs.push((i, j));
        }
    }
    pairs
}

/// Each different item of `a` with the places it stands at, one bit a place.
fn places<T: PartialEq>(a: &[T]) -> Vec<(&T, Vec<u64>)> {
    let mut places: Vec<(&T, Vec<u64>)> = Vec::new();
    for (i, item) in a.iter().enumerate() {
        let known = places.iter().position(|(other, _)| *other == item);
        let at = known.unwrap_or(places.len());
        if known.is_none() {
            places.push((item, vec![0; a.len().div_ceil(64)]));
        }
        places[at].1[i / 64] |= 1 << (i % 64);
    }
    places
}

/// The places in `a` of each item of `b`; none for an item `a` does not have.
fn look_up<'p, T: PartialEq>(places: &'p [(&T, Vec<u64>)], b: &[T]) -> Vec<&'p [u64]> {
    let find = |item| places.iter().find(|(other, _)| *other == item);
    b.iter()
        .map(|item| find(item).map_or(&[][..], |(_, at)| at))
        .collect()
}

/// The longest common subsequence of `a`, `len` items long, and `b`, each item as its places in `a`.
fn common(len: usize, b: &[&[u64]]) -> usize {
    let mut row = vec![u64::MAX; len.div_ceil(64)];
    for at in b {
        let mut carry = false;
        for (block, at) in row.iter_mut().zip(*at) {
            let (sum, over) = block.overflowing_add(*block & at);
            let (sum, over_again) = sum.overflowing_add(u64::from(carry));
            carry = over || over_again;
            *block = sum | (*block & !at);
        }
    }
    row.iter().map(|block| block.count_zeros() as usize).sum()
}
