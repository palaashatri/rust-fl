//! Texts with a caret `^` and the other end of the selection `~`.

pub fn unescape(s: &str) -> (String, usize, usize) {
    let mut text = String::new();
    let (mut dot, mut mark, mut len) = (0, None, 0);
    let mut chars = s.chars();
    while let Some(c) = chars.next() {
        match c {
            '^' if dot == 0 => dot = len,
            '~' => mark = Some(len),
            '\\' => {
                len += 1;
                text.push(match chars.next() {
                    Some('n') => '\n',
                    Some('t') => '\t',
                    c => c.unwrap(),
                });
            }
            c => {
                len += 1;
                text.push(c);
            }
        }
    }
    (text, dot, mark.unwrap_or(dot))
}
pub fn escape(text: &str, dot: usize, mark: usize) -> String {
    let mut out = String::new();
    for (i, c) in text.chars().map(Some).chain([None]).enumerate() {
        if i == mark && mark != dot {
            out.push('~');
        }
        if i == dot {
            out.push('^');
        }
        match c {
            Some('\n') => out.push_str("\\n"),
            Some('\t') => out.push_str("\\t"),
            Some('\\') => out.push_str("\\\\"),
            Some(c) => out.push(c),
            None => {}
        }
    }
    out
}
