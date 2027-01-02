//! Small building blocks shared by the pages and the extra windows.

use rune::tok::{TextStyle, Theme, type_};
use rune::{Color, El, LineCap, Shape, TextEdit, canvas, col, row, text, text_input};

use crate::logic::State;
use crate::theme::*;

pub(crate) fn label(s: impl Into<String>, color: Color) -> El {
    text(s.into()).font(type_::LABEL).color(color)
}

pub(crate) fn sized(s: impl Into<String>, size: f32, weight: f32, color: Color) -> El {
    text(s.into()).font(TextStyle::new(size, weight)).color(color)
}

pub(crate) fn heading(s: impl Into<String>, t: Theme) -> El {
    sized(s, 15.0, 650.0, t.text)
}

pub(crate) fn button(caption: &str, key: &str, t: Theme, primary: bool, on: impl Fn(&mut State) + 'static) -> El {
    let fill = if primary { accent() } else { t.control_off };
    let fg = if primary { on_accent() } else { t.text };
    row().key(key.to_string()).h(34.0).px(16.0).radius(10.0).center().fill(fill).hover(if primary { accent().alpha(0.85) } else { t.hover })
        .child(label(caption, fg))
        .on_press(on)
}

pub(crate) fn big_button(caption: &str, key: &str, primary: bool, t: Theme, on: impl Fn(&mut State) + 'static) -> El {
    let fill = if primary { accent() } else { t.control_off };
    let fg = if primary { on_accent() } else { t.text };
    row().key(key.to_string()).h(44.0).px(26.0).radius(12.0).center().fill(fill)
        .child(sized(caption, 14.0, 650.0, fg))
        .on_press(on)
}

pub(crate) fn chip(caption: &str, key: String, selected: bool, t: Theme, on: impl Fn(&mut State) + 'static) -> El {
    row().key(key).h(30.0).px(13.0).radius(15.0).center()
        .fill(if selected { accent() } else { t.control_off })
        .child(label(caption, if selected { on_accent() } else { t.text }))
        .on_press(on)
}

pub(crate) fn switch(caption: &str, key: &str, on_state: bool, t: Theme, on: impl Fn(&mut State) + 'static) -> El {
    let knob = row().w(16.0).h(16.0).radius(8.0).fill(if on_state { on_accent() } else { t.text_secondary });
    let track = row().w(38.0).h(22.0).px(3.0).radius(11.0).center_y().fill(if on_state { accent() } else { t.control_off });
    let track = if on_state { track.justify_end() } else { track };
    row().key(key.to_string()).h(34.0).gap(12.0).center_y()
        .child(label(caption, t.text).grow(1.0))
        .child(track.child(knob))
        .on_press(on)
}

pub(crate) fn keycap(name: &str, t: Theme) -> El {
    row().h(26.0).px(9.0).radius(6.0).center().fill(t.control_off).border(1.0, t.card_border).child(label(name, t.text))
}

pub(crate) fn card(key: &str, t: Theme) -> El {
    col().key(key.to_string()).gap(12.0).padding(18.0).radius(16.0).fill(t.card).border(1.0, t.card_border)
}

pub(crate) fn field(key: &'static str, value: &TextEdit, hint: &str, t: Theme, f: fn(&mut State) -> &mut TextEdit) -> El {
    row().h(38.0).px(12.0).center_y().radius(10.0).fill(t.control_off).grow(1.0)
        .child(text_input(value, type_::BODY).key(key).single_line().grow(1.0).color(t.text)
            .placeholder(hint, t.text_secondary).on_edit(f))
}

pub(crate) fn dot(color: Color) -> El {
    row().w(9.0).h(9.0).radius(4.5).fill(color)
}

pub(crate) fn arc(cx: f32, cy: f32, r: f32) -> Vec<[f32; 2]> {
    (0..=24).map(|i| {
        let a = i as f32 / 24.0 * std::f32::consts::TAU;
        [cx + r * a.cos(), cy + r * a.sin()]
    }).collect()
}

/// A gamepad outline, `w` points wide.
pub(crate) fn gamepad(w: f32, line: f32, color: Color) -> El {
    let k = w / 100.0;
    let p = |pts: &[[f32; 2]]| pts.iter().map(|p| [p[0] * k, p[1] * k]).collect::<Vec<_>>();
    let body = p(&[[22.0, 8.0], [36.0, 6.0], [50.0, 9.0], [64.0, 6.0], [78.0, 8.0], [90.0, 20.0], [97.0, 46.0], [96.0, 62.0],
        [88.0, 66.0], [78.0, 58.0], [70.0, 48.0], [30.0, 48.0], [22.0, 58.0], [12.0, 66.0], [4.0, 62.0], [3.0, 46.0], [10.0, 20.0]]);
    let mut s = Shape::new().stroke_with(body, true, line, LineCap::Round, color)
        .stroke(p(&[[18.0, 26.0], [32.0, 26.0]]), line, color)
        .stroke(p(&[[25.0, 19.0], [25.0, 33.0]]), line, color);
    for (x, y) in [(75.0, 19.0), (82.0, 26.0), (75.0, 33.0), (68.0, 26.0)] {
        s = s.stroke(arc(x * k, y * k, 2.0 * k), line, color);
    }
    for x in [39.0, 61.0] {
        s = s.stroke(arc(x * k, 37.0 * k, 5.0 * k), line, color);
    }
    canvas(s).size(w, w * 0.72)
}
