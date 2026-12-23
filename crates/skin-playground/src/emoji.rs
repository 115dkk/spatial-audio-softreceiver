//! Overblown copy begins with an emoji. Where there is room it stands beside
//! the words, large, as a picture would.

fn is_emoji(word: &str) -> bool {
    word.chars()
        .next()
        .is_some_and(|char| u32::from(char) >= 0x2300 && !char.is_alphanumeric())
}

/// The emoji a line begins with, and the line after it.
pub(crate) fn split(line: &str) -> (Option<&str>, &str) {
    match line.split_once(' ') {
        Some((first, rest)) if is_emoji(first) => (Some(first), rest),
        _ => (None, line),
    }
}

/// A last line of fewer letters than this looks forgotten, and so does a
/// single word.
const TAIL: usize = 7;

/// The same paragraph with its words held together where a line should not
/// end: the last emoji and the words before it, so that no word stands on a
/// line by itself, and a Korean word of one syllable with the word it is
/// about (큰 힘, 한 끼).
pub(crate) fn hold(paragraph: &str) -> String {
    let words: Vec<&str> = paragraph.split(' ').collect();
    // The words after `tail` stay together.
    let mut tail = words.len() - 1;
    let (mut letters, mut whole) = (0, 0);
    while tail > 0 && (letters < TAIL || whole < 2) {
        let more = words[tail]
            .chars()
            .filter(|it| it.is_alphanumeric())
            .count();
        letters += more;
        whole += usize::from(more > 0);
        tail -= 1;
    }
    let mut held = String::with_capacity(paragraph.len() + words.len());
    for (at, word) in words.iter().enumerate() {
        if at > 0 {
            let short = is_syllable(words[at - 1]);
            held.push(if at > tail + 1 || short {
                '\u{a0}'
            } else {
                ' '
            });
        }
        held.push_str(word);
    }
    held
}

fn is_syllable(word: &str) -> bool {
    let mut letters = word.chars();
    letters.next().is_some_and(|it| ('가'..='힣').contains(&it)) && letters.next().is_none()
}

#[cfg(test)]
mod tests {
    use super::{hold, split};

    #[test]
    fn only_an_emoji_is_taken_off() {
        assert_eq!(split("🎉 축하합니다!"), (Some("🎉"), "축하합니다!"));
        assert_eq!(split("⚠️ Warning"), (Some("⚠️"), "Warning"));
        assert_eq!(split("가지 마세요"), (None, "가지 마세요"));
        assert_eq!(split("Wait! Before"), (None, "Wait! Before"));
        assert_eq!(split("🎉"), (None, "🎉"));
    }

    #[test]
    fn a_paragraph_does_not_end_on_a_word_by_itself() {
        assert_eq!(
            hold("여러분의 의견이 더 나은 제품을 만듭니다."),
            "여러분의 의견이 더\u{a0}나은 제품을\u{a0}만듭니다."
        );
        assert_eq!(
            hold("누군가에게는 따뜻한 한 끼가 됩니다. 🍜"),
            "누군가에게는 따뜻한\u{a0}한\u{a0}끼가\u{a0}됩니다.\u{a0}🍜"
        );
        assert_eq!(
            hold("Your feedback helps us build a better product."),
            "Your feedback helps us build a better\u{a0}product."
        );
        assert_eq!(hold("감사합니다"), "감사합니다");
    }

    #[test]
    fn a_word_of_one_syllable_stays_with_the_next() {
        assert_eq!(
            hold("개발자에게 큰 힘이 됩니다. 정말로 그렇습니다. 🙏"),
            "개발자에게 큰\u{a0}힘이 됩니다. 정말로\u{a0}그렇습니다.\u{a0}🙏"
        );
    }
}
