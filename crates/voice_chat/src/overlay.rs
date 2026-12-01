//! The voice chat's own HUD and name tag icons, drawn through the mod API.
use crate::engine as vc;
use mod_api::{BlockEntityDrawContext, DrawContext, GuiBlitRegion, GuiCanvas, Identifier, Text};

const GAP: f32 = 2.0;

fn icon_texture(name: &str) -> Option<Identifier> {
    let (ns, path) = name.split_once(':')?;
    Identifier::parse(&format!("{ns}:textures/{path}.png")).ok()
}

fn icon(canvas: &mut dyn GuiCanvas, name: &str, dst: [f32; 4]) -> bool {
    icon_texture(name).is_some_and(|id| {
        canvas
            .texture(
                &id,
                dst,
                GuiBlitRegion::new([0.0, 0.0], [16, 16], [16, 16]),
                u32::MAX,
            )
            .is_ok()
    })
}

fn line(canvas: &mut dyn GuiCanvas, l: &vc::Line, [x, y]: [f32; 2], width: f32) {
    let _ = canvas.fill([x, y, width, 12.0], 0x9000_0000);
    let shift = if l
        .icon
        .is_some_and(|name| icon(canvas, name, [x + 1.0, y + 1.0, 10.0, 10.0]))
    {
        12.0
    } else {
        0.0
    };
    let _ = canvas.text(
        &Text::literal(l.text.clone()),
        [x + shift + 2.0, y + 2.0],
        l.rgb | 0xFF00_0000,
        true,
    );
}

/// The group in the top left corner and the status lines in the bottom left.
pub fn hud(draw: &mut dyn DrawContext) {
    let [_, height] = draw.size();
    let group = vc::hud_group();
    let lines = vc::hud();
    let width = |draw: &dyn DrawContext, l: &vc::Line| {
        draw.text_width(&l.text) + if l.icon.is_some() { 12.0 } else { 0.0 } + 4.0
    };
    let group_w = group.as_ref().map(|g| width(draw, g));
    let line_w: Vec<f32> = lines.iter().map(|l| width(draw, l)).collect();
    let _ = draw.draw_gui(&mut |canvas| {
        if let (Some(g), Some(w)) = (&group, group_w) {
            line(canvas, g, [GAP, GAP], w);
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

pub fn above_head(draw: &mut dyn BlockEntityDrawContext, uuid: u128, body_yaw: f32) {
    let Some(sprite) = vc::talking_icon(uuid)
        .and_then(|s| s.strip_prefix("voice_chat:gui/"))
        .map(|s| format!("voice_chat:entity/voice/{s}"))
    else {
        return;
    };
    let (up, left) = {
        let view = draw.view();
        (view.camera_up(), view.camera_left())
    };
    let (sin, cos) = body_yaw.to_radians().sin_cos();
    let local = |w: [f32; 3]| [w[0] * cos + w[2] * sin, w[1], -w[0] * sin + w[2] * cos];
    let (up, left) = (local(up), local(left));
    let half = 0.14;
    let o = [0.0, 2.55, 0.0];
    let point =
        |gx: f32, gy: f32| [0, 1, 2].map(|i| o[i] + left[i] * gx * half + up[i] * gy * half);
    let corners = [
        point(1.0, 1.0),
        point(1.0, -1.0),
        point(-1.0, -1.0),
        point(-1.0, 1.0),
    ];
    let light = draw.light();
    draw.set_light(0xF0F0);
    draw.quad(&sprite, corners, [0.0, 0.0, 16.0, 16.0], 0xFF_FFFF);
    draw.set_light(light);
}
