/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 20:33:43.494651
+ Revised: 	2026/12/22 20:33:43.494651
*/

//! A time someone typed into the converter: `9:30`, `09.30`, `930`, `21:05`, `9`, and on a 12-hour
//! clock `9:30 pm`, `9:30PM`, `9:30 p. m.`, `12 am`. Spaces and the dots of `p. m.` don't matter.

/// The hour (0–23) and minute typed, or `None` when it isn't a time.
pub fn parse_time(typed: &str) -> Option<(i8, i8)> {
    let compact: String = typed.chars().filter(|c| !c.is_whitespace() && *c != '.').collect::<String>().to_lowercase();
    let (digits, meridiem) = split_meridiem(&compact);
    let (hour, minute) = hour_and_minute(digits)?;
    let hour = match meridiem {
        None if hour <= 23 => hour,
        Some(afternoon) if (1..=12).contains(&hour) => hour % 12 + if afternoon { 12 } else { 0 },
        _ => return None,
    };
    (minute <= 59).then_some((hour, minute))
}

/// The digits and whether `am` (false) or `pm` (true) followed them.
fn split_meridiem(text: &str) -> (&str, Option<bool>) {
    if let Some(digits) = text.strip_suffix("am") {
        (digits, Some(false))
    } else if let Some(digits) = text.strip_suffix("pm") {
        (digits, Some(true))
    } else {
        (text, None)
    }
}

fn hour_and_minute(digits: &str) -> Option<(i8, i8)> {
    let number = |text: &str| -> Option<i8> {
        (!text.is_empty() && text.len() <= 2 && text.bytes().all(|byte| byte.is_ascii_digit()))
            .then(|| text.parse().ok())
            .flatten()
    };
    if let Some((hour, minute)) = digits.split_once([':', 'h']) {
        let minute = if minute.is_empty() { Some(0) } else { number(minute).filter(|_| minute.len() == 2) };
        return Some((number(hour)?, minute?));
    }
    match digits.len() {
        1 | 2 => Some((number(digits)?, 0)),
        3 | 4 => {
            let (hour, minute) = digits.split_at(digits.len() - 2);
            Some((number(hour)?, number(minute)?))
        }
        _ => None,
    }
}
