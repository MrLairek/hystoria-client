//! The voice chat's own HUD and name tag icons, drawn through the mod API.
use crate::engine as vc;
use mod_api::{BlockEntityDrawContext, DrawContext, GuiBlitRegion, GuiCanvas, Identifier, Text};

const GAP: f32 = 2.0;

fn icon_texture(name: &str) -> Option<Identifier> {
    let (ns, path) = name.split_once(':')?;
    Identifier::parse(&format!("{ns}:textures/{path}.png")).ok()
}

fn icon(canvas: &mut dyn GuiCanvas, name: &str, dst: [f32; 4]) -> bool {
    icon_texture(name).is_some_and(|id| canvas.texture(&id, dst, GuiBlitRegion::new([0.0, 0.0], [16, 16], [16, 16]), u32::MAX).is_ok())
}

fn line(canvas: &mut dyn GuiCanvas, l: &vc::Line, [x, y]: [f32; 2], width: f32) {
    let _ = canvas.fill([x, y, width, 12.0], 0x9000_0000);
    let shift = if l.icon.is_some_and(|name| icon(canvas, name, [x + 1.0, y + 1.0, 10.0, 10.0])) { 12.0 } else { 0.0 };
    let _ = canvas.text(&Text::literal(l.text.clone()), [x + shift + 2.0, y + 2.0], l.rgb | 0xFF00_0000, true);
}

/// The group, the speaking heads in the top left corner and the status lines in the bottom left.
pub fn hud(draw: &mut dyn DrawContext) {
    let [_, height] = draw.size();
    let group = vc::hud_group();
    let heads = vc::hud_heads(((height / 32.0).floor() as usize).max(3));
    let lines = vc::hud();
    let width = |draw: &dyn DrawContext, l: &vc::Line| draw.text_width(&l.text) + if l.icon.is_some() { 12.0 } else { 0.0 } + 4.0;
    let group_w = group.as_ref().map(|g| width(draw, g));
    let head_w: Vec<f32> = heads.iter().map(|h| draw.text_width(&h.name) + 24.0).collect();
    let line_w: Vec<f32> = lines.iter().map(|l| width(draw, l)).collect();
    let _ = draw.draw_gui(&mut |canvas| {
        let mut y = GAP;
        if let (Some(g), Some(w)) = (&group, group_w) {
            line(canvas, g, [GAP, y], w);
            y += 12.0 + GAP;
        }
        for (head, &w) in heads.iter().zip(&head_w) {
            let x = GAP;
            canvas.fill([x, y, w, 16.0], 0x7000_0000)?;
            canvas.player_face(head.uuid, [x + 1.0, y + 1.0], 14.0, true, false, u32::MAX)?;
            if !head.talking {
                canvas.fill([x + 1.0, y + 1.0, 14.0, 14.0], 0x4000_0000)?;
            }
            let frame = if head.talking { 0xFFFF_FFFF } else { 0x70AA_AAAA };
            for r in [[x, y, 16.0, 1.0], [x, y + 15.0, 16.0, 1.0], [x, y, 1.0, 16.0], [x + 15.0, y, 1.0, 16.0]] {
                canvas.fill(r, frame)?;
            }
            if head.muted {
                canvas.fill([x + 8.0, y + 8.0, 8.0, 8.0], 0xB010_1014)?;
                icon(canvas, "voice_chat:gui/icon_mute", [x + 8.0, y + 8.0, 8.0, 8.0]);
            }
            let color = if head.talking { 0xFFFF_FFFF } else { 0xFFAA_AAAA };
            canvas.text(&Text::literal(head.name.clone()), [x + 20.0, y + 4.0], color, true)?;
            y += 16.0 + GAP;
        }
        let mut y = height - GAP;
        for (l, &w) in lines.iter().zip(&line_w) {
            y -= 12.0;
            line(canvas, l, [GAP, y], w);
            y -= GAP;
        }
        Ok(())
    });
}

/// The talking, whispering or muted icon left of a player's name.
pub fn name_tag(draw: &mut dyn BlockEntityDrawContext, name: &str, attachment: [f64; 3]) {
    let Some(sprite) = vc::name_tag_icon(name) else {
        return;
    };
    let Some(sprite) = sprite.strip_prefix("voice_chat:gui/").map(|s| format!("voice_chat:entity/voice/{s}")) else {
        return;
    };
    let width = draw.text_width(&Text::literal(name));
    let (up, left, forward) = {
        let view = draw.view();
        (view.camera_up(), view.camera_left(), view.camera_forward())
    };
    let o = [attachment[0] as f32, attachment[1] as f32 + 0.5, attachment[2] as f32];
    let k = 0.025;
    let point = |gx: f32, gy: f32| [0, 1, 2].map(|i| o[i] - left[i] * gx * k - up[i] * gy * k - forward[i] * 0.002);
    let (x, y) = (-width / 2.0 - 10.0, if name == "deadmau5" { -10.0 } else { 0.0 });
    let corners = [point(x, y), point(x, y + 8.0), point(x + 8.0, y + 8.0), point(x + 8.0, y)];
    draw.quad(&sprite, corners, [0.0, 0.0, 16.0, 16.0], 0xFF_FFFF);
}
