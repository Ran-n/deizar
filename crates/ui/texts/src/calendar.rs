/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 18:59:01.097988
+ Revised: 	2026/12/22 19:26:04.151403
*/

//! Dates in words: the converter's `Tue 22 Dec 2026` (`mar. 22 dic. 2026`, `mar. 22 dec. 2026`).

use deizar_config::Language;
use jiff::civil::{Date, Weekday};

pub fn date_line(language: Language, date: Date) -> String {
    let weekday = weekday(language, date.weekday());
    let month = month(language, date.month());
    format!("{weekday} {} {month} {}", date.day(), date.year())
}

fn weekday(language: Language, weekday: Weekday) -> &'static str {
    let index = usize::try_from(weekday.to_monday_zero_offset()).unwrap_or_default();
    let names: [&str; 7] = match language {
        Language::English => ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"],
        Language::Spanish => ["lun.", "mar.", "mié.", "jue.", "vie.", "sáb.", "dom."],
        Language::Galician => ["luns", "mar.", "mér.", "xov.", "ven.", "sáb.", "dom."],
    };
    names[index]
}

fn month(language: Language, month: i8) -> &'static str {
    let index = usize::try_from(month - 1).unwrap_or_default().min(11);
    let names: [&str; 12] = match language {
        Language::English => ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"],
        Language::Spanish => {
            ["ene.", "feb.", "mar.", "abr.", "may.", "jun.", "jul.", "ago.", "sept.", "oct.", "nov.", "dic."]
        }
        Language::Galician => {
            ["xan.", "feb.", "mar.", "abr.", "maio", "xuñ.", "xul.", "ago.", "set.", "out.", "nov.", "dec."]
        }
    };
    names[index]
}
