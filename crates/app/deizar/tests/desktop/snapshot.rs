/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 19:53:25.161509
+ Revised: 	2026/12/23 01:21:14.238644
*/

//! Whole-window snapshots: each capture is compared with its reviewed PNG in `baselines/`. A pixel counts
//! as changed when one of its channels moves by more than the margin's tolerance, and a capture fails when more
//! than the margin's share of its pixels changed (see `Margin`). A failure leaves the capture and a diff in the test
//! target folder. `DEIZAR_UPDATE_BASELINES=1` records the baselines instead: open every rewritten one
//! and check it for clipped text and misplaced controls before committing it.

use std::fs::{self, File};
use std::io::{BufReader, BufWriter};
use std::path::{Path, PathBuf};

use deizar_desktop::test_window::Capture;

/// How much a capture may differ from its baseline.
#[derive(Clone, Copy)]
struct Margin {
    /// how far one channel may move and still count as the same colour
    tolerance: u8,
    /// how many pixels in a thousand may change before the snapshot fails
    changed_per_mille: usize,
}

/// On the kind of PC the baselines were recorded on: anti-aliasing can shift a little, nothing else.
const SAME_RENDERER: Margin = Margin { tolerance: 12, changed_per_mille: 1 };
/// On a computer that smooths edges differently, as GitHub's virtual machines do: the edges of letters, flags
/// and corners fall half a pixel away (up to 2.6 in a thousand pixels by more than 120), the layout doesn't.
const OTHER_RENDERER: Margin = Margin { tolerance: 120, changed_per_mille: 5 };
/// Set to `1` where the baselines were not recorded on this kind of computer (`.github/workflows/ci.yml`).
const OTHER_RENDERER_VAR: &str = "DEIZAR_OTHER_RENDERER";
const UPDATE_VAR: &str = "DEIZAR_UPDATE_BASELINES";

fn baselines() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests").join("desktop").join("baselines")
}

/// Compares `frame` with the baseline called `name`, or records it when the run updates the baselines.
pub fn check(name: &str, frame: &Capture) {
    let path = baselines().join(format!("{name}.png"));
    if std::env::var(UPDATE_VAR).as_deref() == Ok("1") {
        write_png(&path, frame);
        eprintln!("recorded {}", path.display());
        return;
    }
    let reference = read_png(&path);
    assert_eq!(
        (reference.width, reference.height),
        (frame.width, frame.height),
        "{name}: the window is {}x{}, its baseline {}x{}",
        frame.width,
        frame.height,
        reference.width,
        reference.height
    );
    let margin = margin();
    let changed = changed_pixels(frame, &reference.rgba, margin);
    let total = (frame.width * frame.height) as usize;
    if changed * 1000 > total * margin.changed_per_mille {
        let out = Path::new(env!("CARGO_TARGET_TMPDIR"));
        write_png(&out.join(format!("{name}-actual.png")), frame);
        write_png(&out.join(format!("{name}-diff.png")), &diff(frame, &reference.rgba, margin));
        panic!("{name}: {changed} of {total} pixels changed; see {}", out.display());
    }
}

fn margin() -> Margin {
    if std::env::var(OTHER_RENDERER_VAR).as_deref() == Ok("1") { OTHER_RENDERER } else { SAME_RENDERER }
}

/// Whether two pixels (RGBA bytes) differ by more than the margin's tolerance in some channel.
fn differs(a: &[u8; 4], b: &[u8; 4], margin: Margin) -> bool {
    a.iter().zip(b).take(3).any(|(x, y)| x.abs_diff(*y) > margin.tolerance)
}

fn changed_pixels(frame: &Capture, reference: &[u8], margin: Margin) -> usize {
    frame
        .rgba
        .as_chunks::<4>()
        .0
        .iter()
        .zip(reference.as_chunks::<4>().0)
        .filter(|(a, b)| differs(a, b, margin))
        .count()
}

/// The capture with the changed pixels in red and the rest faded, so the change shows where it lands.
fn diff(frame: &Capture, reference: &[u8], margin: Margin) -> Capture {
    let mut rgba = Vec::with_capacity(frame.rgba.len());
    for (a, b) in frame.rgba.as_chunks::<4>().0.iter().zip(reference.as_chunks::<4>().0) {
        if differs(a, b, margin) {
            rgba.extend_from_slice(&[255, 0, 0, 255]);
        } else {
            let grey = (u16::from(a[0]) + u16::from(a[1]) + u16::from(a[2])) / 3;
            let faded = (grey / 3 + 170) as u8;
            rgba.extend_from_slice(&[faded, faded, faded, 255]);
        }
    }
    Capture { width: frame.width, height: frame.height, rgba }
}

/// A baseline as it was recorded: its size and RGBA rows.
struct Reference {
    width: u32,
    height: u32,
    rgba: Vec<u8>,
}

fn read_png(path: &Path) -> Reference {
    let file = File::open(path)
        .unwrap_or_else(|error| panic!("no baseline {}: {error}; record it with {UPDATE_VAR}=1", path.display()));
    let mut reader = png::Decoder::new(BufReader::new(file)).read_info().unwrap();
    let mut rgba = vec![0; reader.output_buffer_size().unwrap()];
    let info = reader.next_frame(&mut rgba).unwrap();
    rgba.truncate(info.buffer_size());
    assert_eq!(info.color_type, png::ColorType::Rgba, "{} is not RGBA", path.display());
    Reference { width: info.width, height: info.height, rgba }
}

fn write_png(path: &Path, frame: &Capture) {
    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder).unwrap();
    }
    let file = BufWriter::new(File::create(path).unwrap());
    let mut encoder = png::Encoder::new(file, frame.width, frame.height);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    encoder.write_header().unwrap().write_image_data(&frame.rgba).unwrap();
}

/// The wider margin forgives smoothing, not a real change: the same page in another language still
/// fails, and so does a page shifted by one pixel.
#[test]
fn the_wider_margin_still_catches_a_changed_page() {
    let page = |name: &str| read_png(&baselines().join(format!("{name}.png")));
    let share = |a: Reference, b: &[u8]| {
        let frame = Capture { width: a.width, height: a.height, rgba: a.rgba };
        changed_pixels(&frame, b, OTHER_RENDERER) * 1000 / (frame.width * frame.height) as usize
    };
    let english = page("settings-en-light-420x320");
    let limit = OTHER_RENDERER.changed_per_mille;
    assert!(share(page("settings-es-light-420x320"), &english.rgba) > limit, "another language passes");
    let row = english.width as usize * 4;
    let mut shifted = english.rgba[row..].to_vec();
    shifted.extend_from_slice(&english.rgba[..row]);
    assert!(share(page("settings-en-light-420x320"), &shifted) > limit, "a page one pixel higher passes");
}
