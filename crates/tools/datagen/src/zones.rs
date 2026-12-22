/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 20:33:44.635926
+ Revised: 	2026/12/23 00:56:58.499216
*/

//! Reads the IANA time zone table `zone.tab`: country code, the zone's main place as ISO 6709
//! coordinates (`±DDMM±DDDMM` or `±DDMMSS±DDDMMSS`), the zone name and a comment. Lines starting
//! with `#` are comments.

use std::path::Path;

use crate::read_text;

#[derive(Debug, Clone, PartialEq)]
pub struct ZoneRow {
    pub country: String,
    pub latitude: f64,
    pub longitude: f64,
    pub zone: String,
}

pub fn read_zone_tab(path: &Path) -> Result<Vec<ZoneRow>, String> {
    let text = read_text(path)?;
    let lines = text.lines().enumerate().filter(|(_, line)| !line.starts_with('#') && !line.trim().is_empty());
    lines
        .map(|(index, line)| {
            parse_line(line).map_err(|error| format!("{} line {}: {error}", path.display(), index + 1))
        })
        .collect()
}

pub fn parse_line(line: &str) -> Result<ZoneRow, String> {
    let columns: Vec<&str> = line.split('\t').collect();
    if columns.len() < 3 {
        return Err(format!("{} columns, at least 3 expected", columns.len()));
    }
    let (latitude, longitude) = parse_coordinates(columns[1])?;
    Ok(ZoneRow { country: columns[0].to_owned(), latitude, longitude, zone: columns[2].to_owned() })
}

/// `+4023-00341` → (40.383…, -3.683…); `-690022+0393524` → (-69.006…, 39.59).
pub fn parse_coordinates(text: &str) -> Result<(f64, f64), String> {
    let split = text[1..].find(['+', '-']).map(|at| at + 1).ok_or_else(|| format!("{text:?} has no longitude"))?;
    let (latitude, longitude) = text.split_at(split);
    Ok((parse_angle(latitude, 2)?, parse_angle(longitude, 3)?))
}

/// One signed angle with `degree_digits` digits of degrees, then minutes and maybe seconds.
fn parse_angle(text: &str, degree_digits: usize) -> Result<f64, String> {
    let sign = match text.as_bytes().first() {
        Some(b'+') => 1.0,
        Some(b'-') => -1.0,
        _ => return Err(format!("{text:?} has no sign")),
    };
    let digits = &text[1..];
    if !digits.bytes().all(|byte| byte.is_ascii_digit())
        || ![degree_digits + 2, degree_digits + 4].contains(&digits.len())
    {
        return Err(format!("{text:?} isn't ±D…MM or ±D…MMSS"));
    }
    let part = |range: std::ops::Range<usize>| digits[range].parse::<f64>().unwrap_or(0.0);
    let degrees = part(0..degree_digits);
    let minutes = part(degree_digits..degree_digits + 2);
    let seconds = if digits.len() > degree_digits + 2 { part(degree_digits + 2..digits.len()) } else { 0.0 };
    Ok(sign * (degrees + minutes / 60.0 + seconds / 3600.0))
}
