//! Audio playback utilities and button image logic for TwitchYapBot
//!
//! This module provides sound arrays, audio playback, and button image loading for the TwitchYapBot GUI.

use rand::Rng;
use std::io::Cursor;
use eframe::egui;

// Include generated sound arrays for DeathScream and Angelic
include!(concat!(env!("OUT_DIR"), "/death_screams_generated.rs"));
include!(concat!(env!("OUT_DIR"), "/angelic_sounds_generated.rs"));

/// Play a random sound from the provided slice in a background thread.
pub fn play_random_sound(sounds: &[&[u8]]) {
    let idx = rand::thread_rng().gen_range(0..sounds.len());
    let sound = sounds[idx].to_vec();
    std::thread::spawn(move || {
        if let Ok((_stream, stream_handle)) = rodio::OutputStream::try_default() {
            if let Ok(sink) = rodio::Sink::try_new(&stream_handle) {
                let cursor = Cursor::new(sound);
                if let Ok(source) = rodio::Decoder::new(cursor) {
                    sink.append(source);
                    sink.sleep_until_end();
                }
            }
        }
    });
}

/// Returns a button image as a texture, decoding and uploading it only on first use.
/// The buttons are drawn every frame, so the handle is cached in egui's memory by name.
pub fn load_button_texture(ctx: &egui::Context, name: &str, image_bytes: &'static [u8]) -> egui::TextureHandle {
    let id = egui::Id::new(name);
    if let Some(texture) = ctx.data(|data| data.get_temp::<egui::TextureHandle>(id)) {
        return texture;
    }
    let image = image::load_from_memory(image_bytes).unwrap().to_rgba8();
    let (width, height) = image.dimensions();
    let size = [width as usize, height as usize];
    let texture = ctx.load_texture(
        name,
        egui::ColorImage::from_rgba_unmultiplied(size, &image.into_raw()),
        egui::TextureOptions::LINEAR,
    );
    ctx.data_mut(|data| data.insert_temp(id, texture.clone()));
    texture
}

/// Color of the toolbar icon buttons
const ICON_COLOR: egui::Color32 = egui::Color32::from_rgb(124, 102, 155);

/// A toolbar button drawn from a Phosphor icon glyph. Font glyphs are rasterized at the
/// display's real pixel density, so the icon stays sharp at any Windows scaling.
fn icon_button(icon: &str, size: f32) -> egui::Button<'static> {
    egui::Button::new(egui::RichText::new(icon).size(size * 0.8).color(ICON_COLOR))
}

/// Adds a square icon button vertically centered against the image buttons. Those sit in a
/// 45-tall slot but draw `button_padding.x` of frame padding on every side, so they start at
/// the slot's top and hang below it; this matches that offset.
pub fn add_centered_icon_button(ui: &mut egui::Ui, button: egui::Button<'static>, size: f32) -> egui::Response {
    let row_height = 45.0 + 2.0 * ui.spacing().button_padding.x;
    ui.allocate_ui_with_layout(
        egui::vec2(size, row_height),
        egui::Layout::top_down(egui::Align::Center),
        |ui| {
            ui.add_space(row_height - size);
            ui.add_sized([size, size], button)
        },
    )
    .inner
}

/// The settings cog button.
pub fn settings_cog_button(size: f32) -> egui::Button<'static> {
    icon_button(egui_phosphor::regular::GEAR_SIX, size)
}

/// Draws the revive button and returns true if clicked.
pub fn revive_button(ctx: &egui::Context) -> egui::ImageButton<'_> {
    let revive_image = include_bytes!("../../../resources/buttons/revive.png");
    let revive_texture = load_button_texture(ctx, "revive_button", revive_image);
    egui::ImageButton::new((revive_texture.id(), egui::vec2(121.0, 45.0)))
}

/// Draws the murder button and returns true if clicked.
pub fn murder_button(ctx: &egui::Context) -> egui::ImageButton<'_> {
    let murder_image = include_bytes!("../../../resources/buttons/murder.png");
    let murder_texture = load_button_texture(ctx, "murder_button", murder_image);
    egui::ImageButton::new((murder_texture.id(), egui::vec2(121.0, 45.0)))
}

/// Draws the yap button and returns true if clicked.
pub fn yap_button(ctx: &egui::Context) -> egui::ImageButton<'_> {
    let yap_image = include_bytes!("../../../resources/buttons/yap.png");
    let yap_texture = load_button_texture(ctx, "yap_button", yap_image);
    egui::ImageButton::new((yap_texture.id(), egui::vec2(121.0, 45.0)))
}

/// The minimize to tray button.
pub fn minimize_to_tray_button(size: f32) -> egui::Button<'static> {
    icon_button(egui_phosphor::regular::ARROW_SQUARE_DOWN_RIGHT, size)
}
