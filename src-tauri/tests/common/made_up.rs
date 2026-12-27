//! Made-up words for the reader's tests, drawn by a fixed rule. No lyrics.

/// `n` made-up words of 6 letters. No two are near each other: at most 3 letters of one stand in the
/// same order in another, so no pair counts as a mishearing.
pub fn made_up(n: usize) -> Vec<String> {
    let mut seed = 12_u64;
    let mut words: Vec<String> = Vec::new();
    while words.len() < n {
        let word: String = (0..6)
            .map(|_| {
                seed = seed
                    .wrapping_mul(6_364_136_223_846_793_005)
                    .wrapping_add(1_442_695_040_888_963_407);
                char::from(b'a' + ((seed >> 33) % 26) as u8)
            })
            .collect();
        if words.iter().all(|w| common(w, &word) <= 3) {
            words.push(word);
        }
    }
    words
}

/// Letters two words have in common, in order.
fn common(a: &str, b: &str) -> usize {
    let b: Vec<char> = b.chars().collect();
    let mut row = vec![0; b.len() + 1];
    for c in a.chars() {
        let mut before = 0;
        for j in 0..b.len() {
            let above = row[j + 1];
            row[j + 1] = if c == b[j] {
                before + 1
            } else {
                above.max(row[j])
            };
            before = above;
        }
    }
    row[b.len()]
}
