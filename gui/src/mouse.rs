//! The mouse page: target, presets, the assistant, sliders and the response curve.

use rune::tok::Theme;
use rune::{El, LineCap, Shape, canvas, col, row};
use tast2controller::config::MouseTarget;
use tast2controller_input::{MouseConfig, MouseEngine};

use crate::i18n::tr;
use crate::keys::profile_chips;
use crate::logic::*;
use crate::theme::*;
use crate::widgets::*;

struct Knob {
    name: (&'static str, &'static str),
    min: f32,
    max: f32,
    step: f32,
    get: fn(&MouseConfig) -> f32,
    set: fn(&mut MouseConfig, f32),
}

const KNOBS: &[Knob] = &[
    Knob { name: ("Empfindlichkeit", "Sensitivity"), min: 0.01, max: 0.30, step: 0.005, get: |m| m.sensitivity, set: |m, v| m.sensitivity = v },
    Knob { name: ("Kurve", "Curve"), min: 0.5, max: 3.0, step: 0.05, get: |m| m.curve, set: |m, v| m.curve = v },
    Knob { name: ("Anti-Deadzone", "Anti-deadzone"), min: 0.0, max: 0.4, step: 0.01, get: |m| m.anti_deadzone, set: |m, v| m.anti_deadzone = v },
    Knob { name: ("Beschleunigung", "Acceleration"), min: 0.0, max: 2.0, step: 0.1, get: |m| m.acceleration, set: |m, v| m.acceleration = v },
    Knob { name: ("Glättung (ms)", "Smoothing (ms)"), min: 1.0, max: 50.0, step: 1.0, get: |m| m.smoothing_ms, set: |m, v| m.smoothing_ms = v },
    Knob { name: ("Beim Zielen (L2)", "While aiming (L2)"), min: 0.1, max: 1.5, step: 0.05, get: |m| m.ads_multiplier, set: |m, v| m.ads_multiplier = v },
];

fn slider(n: usize, knob: &'static Knob, m: &MouseConfig, t: Theme) -> El {
    const WIDTH: f32 = 220.0;
    let value = (knob.get)(m);
    let share = ((value - knob.min) / (knob.max - knob.min)).clamp(0.0, 1.0);
    let x = 8.0 + share * (WIDTH - 16.0);
    let track = Shape::new()
        .line([8.0, 12.0], [WIDTH - 8.0, 12.0], 5.0, LineCap::Round, t.control_off)
        .line([8.0, 12.0], [x, 12.0], 5.0, LineCap::Round, accent())
        .stroke(arc(x, 12.0, 4.0), 7.0, t.text);
    row().key(format!("knob-{n}")).gap(12.0).center_y().h(30.0)
        .child(label(tr(knob.name.0, knob.name.1), t.text_secondary).w(130.0))
        .child(canvas(track).key(format!("slider-{n}")).size(WIDTH, 24.0).on_drag(move |s: &mut State, d, _| {
            let share = ((d.x - 8.0) / (d.w - 16.0).max(1.0)).clamp(0.0, 1.0);
            let raw = knob.min + share * (knob.max - knob.min);
            nudge(s, |m| (knob.set)(m, (raw / knob.step).round() * knob.step));
        }))
        .child(label(if knob.step >= 1.0 { format!("{value:.0}") } else { format!("{value:.2}") }, t.text).w(40.0))
}

/// Stick deflection (0..1) for a mouse speed in counts per millisecond, from the real engine.
fn deflection(m: &MouseConfig, speed: f32, aiming: bool) -> f32 {
    let mut cfg = m.clone();
    cfg.smoothing_ms = 100.0;
    cfg.sensitivity_x = 1.0;
    let mut engine = MouseEngine::new(cfg);
    engine.set_ads(aiming);
    engine.push(0, (speed * 100.0).round() as i32, 0);
    engine.tick(0).magnitude()
}

fn graph(m: &MouseConfig, t: Theme) -> El {
    const W: f32 = 300.0;
    const H: f32 = 190.0;
    const TOP_SPEED: f32 = 16.0;
    let line = |aiming: bool| {
        (0..=60).map(|i| {
            let speed = i as f32 / 60.0 * TOP_SPEED;
            [i as f32 / 60.0 * W, H - deflection(m, speed, aiming) * H]
        }).collect::<Vec<_>>()
    };
    let mut s = Shape::new();
    for i in 0..=4 {
        let y = H * i as f32 / 4.0;
        let x = W * i as f32 / 4.0;
        s = s.line([0.0, y], [W, y], 1.0, LineCap::Butt, t.separator).line([x, 0.0], [x, H], 1.0, LineCap::Butt, t.separator);
    }
    s = s.stroke(line(true), 2.0, violet()).stroke(line(false), 3.0, accent());
    card("graph", t)
        .child(heading(tr("Maus → Stick", "Mouse → stick"), t))
        .child(canvas(s).size(W, H))
        .child(row().gap(16.0).center_y()
            .child(row().gap(6.0).center_y().child(dot(accent())).child(label("normal", t.text_secondary)))
            .child(row().gap(6.0).center_y().child(dot(violet())).child(label(tr("beim Zielen", "aiming"), t.text_secondary)))
            .child(label(tr("→ Mausgeschwindigkeit", "→ mouse speed"), t.text_secondary)))
}

/// (German, English, sensitivity, curve, smoothing)
const FEELS: &[(&str, &str, f32, f32, f32)] = &[("Ruhig", "Calm", 0.05, 1.6, 18.0), ("Ausgewogen", "Balanced", 0.08, 1.3, 12.0), ("Flink", "Quick", 0.13, 1.1, 8.0)];

/// Applies an answer of the assistant, keeps every value on its slider and moves on.
fn answer(s: &mut State, change: Option<fn(&mut MouseConfig)>) {
    if let Some(change) = change {
        nudge(s, |m| {
            change(m);
            for knob in KNOBS {
                let v = (knob.get)(m).clamp(knob.min, knob.max);
                (knob.set)(m, v);
            }
        });
    }
    // "fits" moves on; an adjustment stays on the question so it can be tried again
    if change.is_none() {
        s.assistant = s.assistant.map(|q| q + 1).filter(|q| *q < QUESTIONS.len());
        if s.assistant.is_none() {
            s.message = tr("Maus eingestellt.", "Mouse is set up.").into();
        }
    }
}

fn assistant(s: &State, t: Theme) -> El {
    let Some((n, q)) = s.assistant.and_then(|n| QUESTIONS.get(n).map(|q| (n, q))) else {
        return row().key("assistant-closed").child(button(tr("Maus-Assistent starten", "Start mouse assistant"), "assistant-start", t, true, |s: &mut State| s.assistant = Some(0)));
    };
    let mut answers = row().gap(8.0).center_y();
    for (i, &(de, en, change)) in q.answers.iter().enumerate() {
        answers = answers.child(button(tr(de, en), &format!("answer-{i}"), t, false, move |s: &mut State| answer(s, Some(change))));
    }
    answers = answers
        .child(button(tr("Passt so", "Looks good"), "answer-fits", t, true, |s: &mut State| answer(s, None)))
        .child(row().grow(1.0))
        .child(button(tr("Beenden", "Close"), "assistant-stop", t, false, |s: &mut State| s.assistant = None));
    card("assistant", t).gap(10.0).border(1.0, accent().alpha(0.5))
        .child(heading(format!("{} {}/{} · {}", tr("Schritt", "Step"), n + 1, QUESTIONS.len(), tr(q.de, q.en)), t))
        .child(answers)
        .child(label(tr("Im Spiel probieren, antworten, wiederholen. Gilt ab der nächsten Verbindung.", "Try it in game, answer, repeat. Applies from the next connection."), t.text_secondary))
}

pub(crate) fn page(s: &State, t: Theme) -> El {
    let i = sel_index(s);
    let Some(p) = s.cfg.profiles.get(i) else {
        return col().child(label(tr("Kein Profil in der Config.", "No profile in the config."), t.text_secondary));
    };
    let m = p.mouse.engine.clone();
    let target = p.mouse.target;
    let mut targets = row().gap(8.0).flex_wrap().center_y().child(label(tr("Maus bewegt", "Mouse moves"), t.text_secondary));
    for (name, tg) in [(tr("Rechten Stick", "Right stick"), MouseTarget::RightStick), (tr("Linken Stick", "Left stick"), MouseTarget::LeftStick), ("Gyro", MouseTarget::Gyro), (tr("Nichts", "Nothing"), MouseTarget::None)] {
        targets = targets.child(chip(name, format!("tg-{name}"), target == tg, t, move |s: &mut State| {
            let i = sel_index(s);
            if let Some(p) = s.cfg.profiles.get_mut(i) {
                p.mouse.target = tg;
            }
        }));
    }
    let mut feels = row().gap(8.0).center_y();
    for &(de, en, sens, curve, smooth) in FEELS {
        let selected = (m.sensitivity - sens).abs() < 0.001 && (m.curve - curve).abs() < 0.01;
        feels = feels.child(chip(tr(de, en), format!("feel-{de}"), selected, t, move |s: &mut State| {
            nudge(s, |m| {
                m.sensitivity = sens;
                m.curve = curve;
                m.smoothing_ms = smooth;
            })
        }));
    }
    let mut tuning = card("tuning", t).child(heading(tr("Gefühl", "Feel"), t)).child(feels);
    for (n, knob) in KNOBS.iter().enumerate() {
        tuning = tuning.child(slider(n, knob, &m, t));
    }
    tuning = tuning.child(switch(tr("Y-Achse umkehren", "Invert Y axis"), "invert-y", m.invert_y, t, |s: &mut State| nudge(s, |m| m.invert_y = !m.invert_y)));
    col().gap(14.0)
        .child(profile_chips(s, t, "mprofile"))
        .child(targets)
        .child(assistant(s, t))
        .child(row().gap(16.0).items_start().child(tuning).child(graph(&m, t)))
}
