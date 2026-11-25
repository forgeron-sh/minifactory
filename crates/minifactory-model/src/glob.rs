//! Matching a path against a glob of a mission's `touches` (DEC-0015). Two wildcards
//! only: `*` stands for any characters but `/`, `**` for any characters, `/` included,
//! and `**/` also for no segment at all, so `a/**/b` matches `a/b`.

/// One piece of a glob.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Token {
    Char(char),
    /// `*`: any characters but `/`.
    Star,
    /// `**` not followed by `/`: any characters.
    Any,
    /// `**/`: nothing, or any characters ending with `/`.
    AnyDir,
}

fn tokens(glob: &str) -> Vec<Token> {
    let mut tokens = Vec::new();
    let mut chars = glob.chars().peekable();
    while let Some(c) = chars.next() {
        if c != '*' {
            tokens.push(Token::Char(c));
            continue;
        }
        let mut stars = 1_usize;
        while chars.next_if_eq(&'*').is_some() {
            stars += 1;
        }
        if stars == 1 {
            tokens.push(Token::Star);
        } else if chars.next_if_eq(&'/').is_some() {
            tokens.push(Token::AnyDir);
        } else {
            tokens.push(Token::Any);
        }
    }
    tokens
}

/// Whether `path` matches `glob`, whole.
pub fn matches(glob: &str, path: &str) -> bool {
    let tokens = tokens(glob);
    let path: Vec<char> = path.chars().collect();
    let n = path.len();
    // `next[j]`: the tokens after the current one match `path[j..]`. Filled from the
    // last token back, so the match takes time in the product of the two lengths,
    // whatever the stars.
    let mut next: Vec<bool> = (0..=n).map(|j| j == n).collect();
    for token in tokens.iter().rev() {
        let mut current = vec![false; n + 1];
        // Walking the path backwards, so `current[j + 1]` is known when `j` is filled.
        let mut later_slash = false;
        for j in (0..=n).rev() {
            let here = path.get(j).copied();
            let rest = |k: usize| next.get(k).copied().unwrap_or(false);
            let further = current.get(j + 1).copied().unwrap_or(false);
            if here == Some('/') && rest(j + 1) {
                later_slash = true;
            }
            let matched = match token {
                Token::Char(c) => here == Some(*c) && rest(j + 1),
                Token::Star => rest(j) || (here.is_some_and(|c| c != '/') && further),
                Token::Any => rest(j) || (here.is_some() && further),
                Token::AnyDir => rest(j) || later_slash,
            };
            if let Some(slot) = current.get_mut(j) {
                *slot = matched;
            }
        }
        next = current;
    }
    next.first().copied().unwrap_or(false)
}

#[cfg(test)]
mod tests;
