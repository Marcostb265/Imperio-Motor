use std::path::PathBuf;

use larp_ingame_ui::showcase::states;
use larp_ui::primitives::{FramePacket, OutputSpec};
use larp_ui::raster::{Image, render};
use larp_ui::shade::UiParams;
use larp_ui::text::{ATLAS_SIZE, TextSystem};

/// Draws the F9 and F10 menus without the game. With `MENU_SHOTS` set, it also writes them there as PNG.
#[test]
fn the_menus_draw_without_the_game() {
    let (w, h) = (1920u32, 1080u32);
    let rgba = (0..h).flat_map(|y| (0..w).flat_map(move |_| [70 + (y / 12) as u8, 90, 130, 255])).collect();
    let backdrop = Image { width: w, height: h, rgba };
    let spec = OutputSpec::new(w, h, 1);
    let out = std::env::var_os("MENU_SHOTS").map(PathBuf::from);
    let mut text = TextSystem::new();
    for (name, mut shell) in states(spec).unwrap() {
        let mut packet = FramePacket::with_capacity();
        assert_ne!(shell.build(&mut packet, &mut text, spec, 1).unwrap(), 0, "{name}");
        let image = render(&packet, &backdrop, text.atlas().pixels(), ATLAS_SIZE, UiParams::default());
        assert!(image.rgba != backdrop.rgba, "{name}");
        if let Some(dir) = &out {
            larp_ui::soft::write_png(&image, &dir.join(name)).unwrap();
        }
    }
}
