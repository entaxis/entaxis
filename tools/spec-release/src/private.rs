//! What a published file must not name: a path of the computer that built it, a private
//! repository, an internal document or record. Each rule is a general form, so this list tells
//! nothing private. A finding names the form and the place, never the text.

/// A path only a build computer has, or where a private dependency comes from.
const PLACES: [&str; 9] = [
    "/home/",
    "/Users/",
    "/root/",
    "/.cargo/",
    "/.rustup/",
    "/.local/",
    "/.config/",
    "git+https://",
    "git@",
];

/// Text around a place: at least this many characters without a control character, so that
/// machine code is not read as text.
const TEXT: usize = 16;

/// The first thing `data` must not name.
pub(super) fn find(data: &[u8]) -> Option<&'static str> {
    String::from_utf8_lossy(data)
        .split(|c: char| c == '\u{fffd}' || (c.is_control() && !matches!(c, '\n' | '\t' | '\r')))
        .filter(|text| text.len() >= TEXT)
        .find_map(in_text)
}

fn in_text(text: &str) -> Option<&'static str> {
    if PLACES.iter().any(|p| text.contains(p)) {
        return Some("a path of a build computer");
    }
    let after = |what: &'static str| {
        text.match_indices(what)
            .map(move |(i, _)| &text[i + what.len()..])
    };
    if after("github.com/entaxis/").any(|r| word(r) != "entaxis") {
        return Some("a private repository");
    }
    if after("docs/").any(|r| r.starts_with(|c: char| c.is_ascii_lowercase()))
        || text
            .match_indices('§')
            .any(|(i, _)| !cites_a_standard(&text[..i]))
        || text
            .match_indices('0')
            .any(|(i, _)| numbers_a_document(&text[..i], &text[i + 1..]))
    {
        return Some("an internal document");
    }
    if text.contains("crate map")
        || after("the owner").any(|r| !r.starts_with(" "))
        || after("adr-").any(|r| r.starts_with(|c: char| c.is_ascii_digit()))
        || after("(").any(|r| r.split(')').next().is_some_and(names_a_record))
        || text
            .match_indices(": ")
            .any(|(i, _)| ends_with_a_record(&text[..i]))
        || after("slice ")
            .any(|r| r.starts_with(|c: char| c.is_ascii_uppercase() || c.is_ascii_digit()))
        || after("gap ").any(|r| {
            let id = word(r.trim_start_matches('`')).split('-');
            id.filter(|part| !part.is_empty()).count() > 2
        })
    {
        return Some("an internal record");
    }
    None
}

/// The name `text` starts with.
fn word(text: &str) -> &str {
    let end = text.find(|c: char| !c.is_ascii_alphanumeric() && c != '-' && c != '_');
    &text[..end.unwrap_or(text.len())]
}

/// Whether `before` ends as a citation of a public standard does: `RFC 3261 `, `RFC 7518, `.
fn cites_a_standard(before: &str) -> bool {
    let number = before.trim_end_matches([' ', ',', ':']);
    let name = number.trim_end_matches(|c: char| c.is_ascii_digit());
    name.len() < number.len() && name.trim_end().ends_with("RFC")
}

/// Whether the `0` between `before` and `after` starts the number of an internal document:
/// `01's`, `03 would`, `(07:5)`.
fn numbers_a_document(before: &str, after: &str) -> bool {
    let named = after.trim_start_matches(|c: char| ('1'..='9').contains(&c));
    let lower = |c: char| c.is_ascii_lowercase();
    after.len() - named.len() == 1
        && !before.ends_with(|c: char| c.is_ascii_alphanumeric() || ".:-+/,".contains(c))
        && (named.starts_with("'s ")
            || named
                .strip_prefix(' ')
                .is_some_and(|n| n.starts_with(lower))
            || before.ends_with('(') && named.starts_with(':'))
}

/// Whether one item of a bracket is nothing but the id of an internal record (`B7, N10`).
fn names_a_record(bracket: &str) -> bool {
    bracket
        .split([',', ';'])
        .any(|id| id.trim().len() < 5 && ends_with_a_record(id))
}

/// Whether `text` ends with the id of an internal record (`D123`). The codes of diagnostics
/// (`ES301`) and the layers of a network (`L4`) are public.
fn ends_with_a_record(text: &str) -> bool {
    let before = text.trim_end_matches(|c: char| c.is_ascii_digit());
    let rest = before.trim_end_matches(|c: char| c.is_ascii_uppercase());
    let letters = &before[rest.len()..];
    (1..=3).contains(&(text.len() - before.len()))
        && (1..=2).contains(&letters.len())
        && !rest.ends_with(|c: char| c.is_ascii_digit())
        && !["ES", "L"].contains(&letters)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_form_is_found_between_machine_code_and_public_text_is_not() {
        let around = |text: &str| {
            [
                b"\x00\xe8\xc2\xa7\x01",
                text.as_bytes(),
                b"\xff\x00(D12)\x01",
            ]
            .concat()
        };
        for text in [
            "failed at /home/someone/a.rs",
            "see /Users/someone/project",
            "at /build/.cargo/registry/x",
            "from https://github.com/entaxis/other",
            "put elsewhere by the crate map",
            "waits for a word of the owner.",
            "written in docs/other.md, at the end",
            "as defined there (04 §4.3) for it",
            "decided for all of it by adr-0042",
            "is not checked here (D123) at all",
            "waits for the next one (B7, N10)",
            "a clock rule needs more (D8, open)",
            "D8: a state field at every instant",
            "waits for the next (slice LS1) here",
            "the text is not that of 01's operand",
            "03 would search for a later step",
            "a requirement is its text (07:436)",
            "the known gap spec-some-open-point",
        ] {
            assert!(find(&around(text)).is_some(), "{text}");
        }
        for text in [
            "https://github.com/entaxis/entaxis/releases",
            "no such value of an enum (ES301, ES409)",
            "signs nothing (RFC 7518 §3.6) and RFC 3261, §17",
            "f(X, Y) and the SHA (SHA-256) of a file (B)",
            "a gap log is read with the option `--gaps`",
            // Two texts the compiler put side by side.
            "ambiguous gap idunplaced-package--------",
            "every day at 09:00:00 of the zone, or 01:30",
            "the layer enforces it only at L4: say so there",
        ] {
            assert_eq!(find(&around(text)), None, "{text}");
        }
    }
}
