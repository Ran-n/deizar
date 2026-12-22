/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 18:18:31.297941
+ Revised: 	2026/12/22 18:18:31.297941
*/

//! Renders the logo SVGs in `assets/`: the `deizar-logo` program writes the icon files from them, and
//! the tests check those files are up to date.

use std::fs;
use std::path::{Path, PathBuf};

use resvg::{tiny_skia, usvg};

/// The image sizes in `assets/logo.ico`; Windows picks the one it needs for each place.
pub const ICO_SIZES: [u32; 6] = [16, 24, 32, 48, 64, 256];
/// The tile colour of `logo.svg` near its top, the night sky.
pub const TILE: [u8; 3] = [0x15, 0x28, 0x51];
/// The globe's day side, between its light and deep gold.
pub const DAY: [u8; 3] = [0xf9, 0xbc, 0x49];
/// The globe's night side, between its light and deep blue.
pub const NIGHT: [u8; 3] = [0x2b, 0x4c, 0x86];

pub fn asset(name: &str) -> PathBuf {
    Path::new(env!("DEIZAR_REPO")).join("assets").join(name)
}

pub fn parse(path: &Path) -> Result<usvg::Tree, String> {
    let data = fs::read(path).map_err(|error| format!("could not read {}: {error}", path.display()))?;
    usvg::Tree::from_data(&data, &usvg::Options::default())
        .map_err(|error| format!("{} is not a valid SVG: {error}", path.display()))
}

/// The SVG drawn into a `size` × `size` square over `background` (transparent when `None`),
/// as straight (not premultiplied) RGBA bytes.
pub fn render(tree: &usvg::Tree, size: u32, background: Option<[u8; 3]>) -> Result<Vec<u8>, String> {
    let mut pixmap = tiny_skia::Pixmap::new(size, size).ok_or_else(|| format!("can't render at {size} px"))?;
    if let Some([red, green, blue]) = background {
        pixmap.fill(tiny_skia::Color::from_rgba8(red, green, blue, 255));
    }
    let scale = size as f32 / tree.size().width();
    resvg::render(tree, tiny_skia::Transform::from_scale(scale, scale), &mut pixmap.as_mut());
    Ok(pixmap
        .pixels()
        .iter()
        .flat_map(|pixel| {
            let straight = pixel.demultiply();
            [straight.red(), straight.green(), straight.blue(), straight.alpha()]
        })
        .collect())
}
