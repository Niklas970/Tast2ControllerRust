//! The live page: a controller that shows what is being sent to the PS5.

use rune::tok::Theme;
use rune::{Color, El, LineCap, Shape, canvas, col, row};
use tast2controller::controller::{ControllerState, button};

use crate::i18n::tr;
use crate::logic::State;
use crate::theme::*;
use crate::widgets::*;

const W: f32 = 620.0;
const H: f32 = 390.0;

fn disk(s: Shape, x: f32, y: f32, r: f32, color: Color) -> Shape {
    s.stroke(arc(x, y, r / 2.0), r, color)
}

fn bar(s: Shape, x: f32, y: f32, value: u8) -> Shape {
    let end = x + 120.0 * f32::from(value) / 255.0;
    let s = s.line([x, y], [x + 120.0, y], 18.0, LineCap::Round, solid());
    if value == 0 { s } else { s.line([x, y], [end, y], 18.0, LineCap::Round, accent()) }
}

fn pad(c: &ControllerState, t: Theme) -> El {
    let on = |b: u32| c.buttons & b != 0;
    let lit = |b: u32| if on(b) { accent() } else { solid() };
    let ink = |b: u32| if on(b) { on_accent() } else { t.text };
    let line = solid();
    let body = vec![[140.0, 78.0], [225.0, 70.0], [310.0, 82.0], [395.0, 70.0], [480.0, 78.0], [555.0, 140.0], [600.0, 275.0], [592.0, 355.0],
        [545.0, 378.0], [480.0, 330.0], [435.0, 285.0], [185.0, 285.0], [140.0, 330.0], [75.0, 378.0], [28.0, 355.0], [20.0, 275.0], [65.0, 140.0]];
    let mut s = Shape::new().stroke_with(body, true, 3.0, LineCap::Round, line);
    // triggers and shoulder buttons
    s = bar(s, 130.0, 18.0, c.l2);
    s = bar(s, 370.0, 18.0, c.r2);
    s = s.line([135.0, 52.0], [245.0, 52.0], 14.0, LineCap::Round, lit(button::L1));
    s = s.line([375.0, 52.0], [485.0, 52.0], 14.0, LineCap::Round, lit(button::R1));
    // face buttons with their symbols
    for (x, y, b) in [(490.0, 130.0, button::TRIANGLE), (535.0, 172.0, button::CIRCLE), (490.0, 214.0, button::CROSS), (445.0, 172.0, button::SQUARE)] {
        s = disk(s, x, y, 21.0, lit(b));
    }
    s = s.stroke_with(vec![[490.0, 120.0], [499.0, 136.0], [481.0, 136.0]], true, 2.5, LineCap::Round, ink(button::TRIANGLE));
    s = s.stroke(arc(535.0, 172.0, 8.5), 2.5, ink(button::CIRCLE));
    s = s.stroke(vec![[483.0, 207.0], [497.0, 221.0]], 2.5, ink(button::CROSS)).stroke(vec![[497.0, 207.0], [483.0, 221.0]], 2.5, ink(button::CROSS));
    s = s.stroke_with(vec![[438.0, 165.0], [452.0, 165.0], [452.0, 179.0], [438.0, 179.0]], true, 2.5, LineCap::Round, ink(button::SQUARE));
    // d-pad
    for (a, b, bit) in [([130.0, 150.0], [130.0, 130.0], button::DPAD_UP), ([130.0, 194.0], [130.0, 214.0], button::DPAD_DOWN),
        ([108.0, 172.0], [88.0, 172.0], button::DPAD_LEFT), ([152.0, 172.0], [172.0, 172.0], button::DPAD_RIGHT)] {
        s = s.line(a, b, 22.0, LineCap::Round, lit(bit));
    }
    // create, options, touchpad, PS
    s = s.line([196.0, 112.0], [196.0, 130.0], 12.0, LineCap::Round, lit(button::SHARE));
    s = s.line([424.0, 112.0], [424.0, 130.0], 12.0, LineCap::Round, lit(button::OPTIONS));
    s = s.line([262.0, 130.0], [358.0, 130.0], 56.0, LineCap::Round, lit(button::TOUCHPAD));
    s = disk(s, 310.0, 196.0, 12.0, lit(button::PS));
    // sticks
    for (x, xv, yv, b) in [(220.0, c.left_x, c.left_y, button::L3), (400.0, c.right_x, c.right_y, button::R3)] {
        let (dx, dy) = (f32::from(xv) / 32767.0, f32::from(yv) / 32767.0);
        s = s.stroke(arc(x, 240.0, 42.0), 3.0, if on(b) { accent() } else { line });
        s = disk(s, x + dx * 30.0, 240.0 + dy * 30.0, 20.0, if dx != 0.0 || dy != 0.0 || on(b) { accent() } else { t.text_secondary });
    }
    canvas(s).key("pad").size(W, H)
}

pub(crate) fn page(s: &State, t: Theme) -> El {
    let c = &s.live;
    let percent = |v: i16| (f32::from(v) / 327.67).round() as i32;
    let trigger = |v: u8| (f32::from(v) / 2.55).round() as i32;
    let hint = if s.runner.is_some() {
        tr("Zeigt, was gerade an die PS5 geht.", "Shows what is sent to the PS5 right now.")
    } else {
        tr("Erst verbinden, dann bewegt sich der Controller hier mit.", "Connect first, then the controller moves along here.")
    };
    col().gap(14.0)
        .child(label(hint, t.text_secondary))
        .child(card("live", t).child(row().center().child(pad(c, t)))
            .child(row().gap(22.0).center()
                .child(label(format!("L2 {} %", trigger(c.l2)), t.text))
                .child(label(format!("{} {} / {} %", tr("Links", "Left"), percent(c.left_x), percent(c.left_y)), t.text))
                .child(label(format!("{} {} / {} %", tr("Rechts", "Right"), percent(c.right_x), percent(c.right_y)), t.text))
                .child(label(format!("R2 {} %", trigger(c.r2)), t.text))))
}
