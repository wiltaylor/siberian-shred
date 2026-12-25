use super::*;
use crate::{
    course::GATE_SPACING,
    input::Pad,
    run::{Controls, Phase, BOOST_TIME, HEALTH, RELOAD_TIME, SHOT_TIME},
};

impl Ui<'_> {
    pub fn hud(&mut self, r: &Run, controls: Controls, reticle: Option<Vec2>) {
        let v = self.view;
        let (w, h) = (v.w, v.h);
        let cream = rgb(PAPER);
        let ink = fade(rgb(INK), 0.90);
        let gold = rgb(GOLD);
        let compact = v.portrait();
        let s = v.hud_scale();
        let edge = 23. * s;
        let btn = v.pause_button();
        if matches!(r.phase, Phase::Drop | Phase::Ride) {
            let hover = self.hit(btn, Action::Pause);
            panel(btn, if hover { rgb(SCARLET) } else { ink });
            symbol(Icon::Pause, btn.center(), btn.w * 0.45, cream);
        }

        if r.phase == Phase::Drop {
            let y = v.bottom - 89. * s;
            let x = v.left + edge;
            let cut = if compact { 1.25 } else { 1. };
            let f = (s * cut).min(v.safe_w() / 522.);
            let b = centered(x + 148. * f, y, 282. * f, 85. * f);
            panel(b, ink);
            text(
                &self.art.display,
                r.course.name(),
                vec2(b.center().x, y - 14. * f),
                38. * f,
                cream,
            );
            text(
                &self.art.body,
                &format!("{}  /  USSR  /  1986", r.course.region()),
                vec2(b.center().x, y + 19. * f),
                20. * f,
                gold,
            );
            let label = if v.touch {
                "TAP TO SKIP"
            } else {
                "SPACE   /   SKIP"
            };
            let skip = centered(v.right - 100. * f, y, 165. * f, 60. * f);
            panel(skip, ink);
            text(&self.art.body, label, skip.center(), 22. * f, cream);
            if r.drop_time > 0.21 && !self.input.taps.is_empty() && !self.input.tapped(btn) {
                self.action = Action::Skip;
            }
            return;
        }

        let red = rgb(0xff3823);
        let flash = (r.hurt - 1.46).max(0.) * 1.6;
        if flash > 0. || r.boost > 0. {
            let color = if flash > 0. {
                fade(red, flash)
            } else {
                fade(gold, 0.32 * r.boost.min(1.))
            };
            let clear = fade(color, 0.);
            gradient(Rect::new(0., 0., w * 0.122, h), color, clear, true);
            gradient(Rect::new(w * 0.878, 0., w * 0.122, h), clear, color, true);
            gradient(Rect::new(0., 0., w, h * 0.15), color, clear, false);
            gradient(Rect::new(0., h * 0.85, w, h * 0.15), clear, color, false);
        }

        let u = if compact {
            (v.safe_w() / 584.).clamp(0.53, 1.28)
        } else {
            s
        };
        let origin = vec2(v.left + edge, v.top + edge);
        let top_box = Rect::new(origin.x + 4. * u, origin.y, 223. * u, 58. * u);
        panel(top_box, ink);
        for i in 0..HEALTH {
            let p = origin + vec2(36. + 53. * i as f32, 29.) * u;
            let color = if r.health > i { red } else { rgb(0x476178) };
            heart(p, 39. * u, color);
        }
        let ammo = Rect::new(origin.x - 3. * u, origin.y + 63. * u, 142. * u, 53. * u);
        panel(ammo, ink);
        let drink = Rect::new(origin.x + 146. * u, origin.y + 63. * u, 74. * u, 53. * u);
        panel(drink, ink);
        let gun_text = if r.reload > 0. {
            "RELOAD".to_string()
        } else {
            format!("{:02}", r.ammo)
        };
        let mut gun_color = if r.ammo < 6 { gold } else { cream };
        if r.reload > 0. {
            let frac = 1. - r.reload / RELOAD_TIME;
            draw_rectangle(ammo.x, ammo.bottom() - 4. * u, ammo.w * frac, 4. * u, gold);
            gun_color = gold;
            text(
                &self.art.display,
                &gun_text,
                ammo.center(),
                27. * u,
                gun_color,
            );
        } else {
            text(
                &self.art.display,
                &gun_text,
                ammo.center() - Vec2::X * 32. * u,
                42. * u,
                gun_color,
            );
            text(
                &self.art.body,
                "AK-47",
                ammo.center() + Vec2::X * 29. * u,
                22. * u,
                cream,
            );
        }
        symbol(
            Icon::Bottle,
            drink.center() - Vec2::X * 14. * u,
            33. * u,
            cream,
        );
        text(
            &self.art.display,
            &r.drinks.to_string(),
            drink.center() + Vec2::X * 13. * u,
            35. * u,
            cream,
        );
        if r.boost > 0. {
            draw_rectangle(
                drink.x,
                drink.bottom() - 5. * u,
                drink.w * r.boost / BOOST_TIME,
                5. * u,
                gold,
            );
        }

        let score = centered(btn.x - 98. * u, v.top + edge + 29. * u, 169. * u, 58. * u);
        panel(score, ink);
        text(
            &self.art.display,
            &format!("{:06}", r.score),
            score.center(),
            44. * u,
            cream,
        );
        if r.multiplier() > 1 {
            let combo = centered(
                score.center().x,
                score.bottom() + 23. * u,
                110. * u,
                37. * u,
            );
            panel(combo, rgb(SCARLET));
            text(
                &self.art.display,
                &format!("{}×", r.multiplier()),
                combo.center(),
                31. * u,
                cream,
            );
        }

        let progress = r.s / r.course.length();
        let width = if compact {
            v.safe_w() - 2. * edge - 12. * u
        } else {
            393. * u
        };
        let y = if compact {
            origin.y + 152. * u
        } else {
            origin.y + 27. * u
        };
        let bar = centered(
            (v.left + v.right) * 0.5,
            y,
            width,
            if compact { 33. * u } else { 47. * u },
        );
        panel(bar, ink);
        text(
            &self.art.display,
            &clock(r.millis()),
            vec2(bar.x + 56. * u, y),
            22. * u,
            cream,
        );
        let inset = 14. * u;
        let x = bar.x + inset + 101. * u;
        let length = width - 2. * inset - 187. * u;
        draw_rectangle(x, y - 2.5 * u, length, 5. * u, rgb(0x7492ac));
        draw_rectangle(x, y - 2.5 * u, length * progress, 5. * u, red);
        for gate in (GATE_SPACING..r.course.length() as usize).step_by(GATE_SPACING) {
            let offset = length * gate as f32 / r.course.length();
            draw_rectangle(x + offset - 1.25 * u, y - 5. * u, 2.5 * u, 10. * u, cream);
        }
        symbol(Icon::Star, vec2(x + length * progress, y), 22. * u, gold);
        text(
            &self.art.display,
            &format!("{} M", r.s as u32),
            vec2(bar.right() - 47. * u, y),
            22. * u,
            cream,
        );

        let speed = format!("{:02}", (r.speed * 3.6).round() as i32);
        if !v.touch {
            let p = vec2(v.left + edge + 99. * s, v.bottom - 63. * s);
            panel(centered(p.x, p.y, 185. * s, 71. * s), ink);
            text(
                &self.art.display,
                &speed,
                p - Vec2::X * 34. * s,
                62. * s,
                cream,
            );
            text(
                &self.art.display,
                "KM/H",
                p + Vec2::X * 49. * s,
                25. * s,
                gold,
            );
            let p = vec2(v.right - edge - 175. * s, v.bottom - 62. * s);
            panel(centered(p.x, p.y, 349. * s, 53. * s), ink);
            text(
                &self.art.body,
                "J   FIRE        SPACE   JUMP        V   DRINK",
                p,
                21. * s,
                cream,
            );
        } else {
            let pt = vec2(
                v.left + edge + 62. * u,
                origin.y + if compact { 198. * u } else { 142. * u },
            );
            let r2 = centered(pt.x, pt.y, 126. * u, 34. * u);
            panel(r2, ink);
            text(
                &self.art.display,
                &format!("{speed} KM/H"),
                pt,
                23. * u,
                cream,
            );
            pads(v, controls, r);
        }

        if let (Some(p), Some(id)) = (reticle, r.target) {
            let size = (s * 44.).max(25.);
            let k = size * 0.5;
            let hit = r.cooldown > SHOT_TIME - 0.066 && r.beam.is_some_and(|b| b.hit);
            let col = if hit { gold } else { red };
            for x in [-1., 1.] {
                for y in [-1., 1.] {
                    let p = p + vec2(k * x, k * y);
                    draw_line(p.x, p.y, p.x - k * 0.5 * x, p.y, 0.075 * size, col);
                    draw_line(p.x, p.y, p.x, p.y - k * 0.5 * y, 0.075 * size, col);
                }
            }
            for j in 0..3 {
                let x = p.x + k * (0.65 * j as f32 - 0.936);
                let y = p.y - k * 1.45;
                draw_rectangle(x - 1., y - 1., k * 0.56 + 2., k * 0.18 + 2., ink);
                draw_rectangle(
                    x,
                    y,
                    k * 0.56,
                    k * 0.18,
                    if j < r.objects[id].hp { col } else { ink },
                );
            }
        }

        let mut note = None;
        if r.on_edge > 0.04 && r.hurt <= 0. && r.boost <= 0. {
            note = Some(("TURN BACK IN".to_owned(), gold));
        } else if let Some(trick) = r.flight.trick() {
            note = Some((trick, cream));
        } else if r.message_time > 0. {
            note = Some((r.message.clone(), gold));
        } else if r.time < 4. && r.target.is_some() && !controls.fire {
            note = Some((
                if v.touch {
                    "HOLD FIRE"
                } else {
                    "HOLD J TO FIRE"
                }
                .to_owned(),
                cream,
            ));
        } else if r.s > 85. && r.s < 115. {
            note = Some((
                if v.touch {
                    "HOLD JUMP TO SPIN"
                } else {
                    "HOLD SPACE TO SPIN"
                }
                .to_owned(),
                cream,
            ));
        }
        if let Some((label, color)) = note {
            let f = u * 32.;
            let w2 = dimensions(&self.art.display, &label, f).width + 46. * u;
            let pos = vec2(
                w * 0.5,
                if compact {
                    origin.y + 255. * u
                } else {
                    y + 78. * u
                },
            );
            panel(centered(pos.x, pos.y, w2, u * 49.), fade(rgb(INK), 0.83));
            text(&self.art.display, &label, pos, f, color);
        }
    }
}

fn heart(p: Vec2, d: f32, c: Color) {
    let r = d * 0.25;
    draw_circle(p.x - r * 0.83, p.y - r * 0.54, r, c);
    draw_circle(p.x + r * 0.83, p.y - r * 0.54, r, c);
    draw_triangle(
        p + vec2(-1.65, 0.01) * r,
        p + vec2(1.65, 0.01) * r,
        p + vec2(0., 1.82) * r,
        c,
    );
    draw_rectangle(p.x - r, p.y - 0.72 * r, r * 2., r * 1.15, c);
}

fn pads(v: View, c: Controls, r: &Run) {
    let pad = Pad::layout(v);
    let size = pad.r;
    let cream = rgb(PAPER);
    let button = |p: Vec2, radius: f32, active: bool, primary: bool| {
        let col = if active {
            rgb(GOLD)
        } else if primary {
            rgb(SCARLET)
        } else {
            rgb(INK)
        };
        draw_circle(
            p.x,
            p.y,
            radius * size,
            fade(col, if primary || active { 0.91 } else { 0.71 }),
        );
        draw_circle_lines(p.x, p.y, radius * size, size * 0.09, fade(cream, 0.91));
        if active {
            rgb(INK)
        } else {
            cream
        }
    };
    for (sign, p) in [(-1., pad.left), (1., pad.right)] {
        let color = button(p, 1., sign * c.steer > 0., false);
        symbol(Icon::Arrow(sign), p, size * 1.05, color);
    }
    for (sign, p) in [(-1., pad.brake), (1., pad.tuck)] {
        let color = button(p, 0.78, sign * c.pace > 0., false);
        for j in [-1., 1.] {
            draw_line(
                p.x + j * size * 0.32,
                p.y + sign * size * 0.14,
                p.x - j * size * 0.047,
                p.y - sign * size * 0.20,
                size * 0.129,
                color,
            );
        }
    }
    let col = button(pad.jump, 1., c.spin, false);
    symbol(Icon::Jump, pad.jump, size * 0.98, col);
    let col = button(pad.drink, 0.878, r.boost > 0., false);
    symbol(
        Icon::Bottle,
        pad.drink,
        size * 1.03,
        if r.drinks > 0 { col } else { fade(col, 0.34) },
    );
    let col = button(pad.fire, 1.26, c.fire, true);
    symbol(Icon::Crosshair, pad.fire, size * 1.33, col);
}
