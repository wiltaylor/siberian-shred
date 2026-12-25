use super::*;
use crate::render::flurries;
use crate::run::Phase;

impl Ui<'_> {
    pub fn lobby(&mut self, p: &Profile, t: f32, guide: bool) {
        let v = self.view;
        let (w, h) = (v.w, v.h);
        let (cx, top, s, logo_width);
        let paint = |x, y, w, h| {
            draw_texture_ex(
                &self.art.cover,
                x,
                y,
                WHITE,
                DrawTextureParams {
                    dest_size: Some(vec2(w, h)),
                    ..Default::default()
                },
            )
        };
        if v.portrait() {
            let height = (h * 0.55).max(w * 0.697);
            let width = height * 1.778;
            paint((w - width) * 0.989, 0., width, height);
            gradient(
                Rect::new(0., height * 0.61, w, height * 0.39),
                fade(rgb(INK), 0.),
                rgb(INK),
                false,
            );
            draw_rectangle(0., height - 0.5, w, (h - height + 1.).max(0.), rgb(INK));
            cx = (v.left + v.right) * 0.5;
            s = (v.safe_w() / 499.).min(v.safe_h() / 948.);
            top = v.bottom - 766. * s;
            logo_width = 496. * s;
        } else {
            let width = (w * 0.972).min(h * 2.24);
            let height = (width / 1.777).max(h.min(width / 1.5));
            let x = w - width;
            let y = 0.;
            paint(x, y, width, height);
            // Extend the dark edge of the poster on unusually wide screens.
            if x > 0. {
                gradient(
                    Rect::new(x - 1., 0., width * 0.153, h),
                    rgb(INK),
                    fade(rgb(INK), 0.),
                    true,
                );
            }
            if height < h {
                gradient(
                    Rect::new(0., height * 0.76, w, height * 0.24),
                    fade(rgb(INK), 0.),
                    rgb(INK),
                    false,
                );
                draw_rectangle(0., height - 0.5, w, h - height + 1., rgb(INK));
            }
            // Fade the snow smoothly into the ink below the course selector.
            let clear = fade(rgb(INK), 0.);
            let ink = fade(rgb(INK), 0.74);
            let vtx = |x, y, c| Vertex::new(x, y, 0., 0., 0., c);
            draw_mesh(&Mesh {
                vertices: vec![
                    vtx(0., h * 0.45, clear),
                    vtx(w * 0.46, h * 0.41, clear),
                    vtx(w * 0.46, h, clear),
                    vtx(w * 0.289, h, ink),
                    vtx(0., h, ink),
                ],
                indices: vec![0, 1, 3, 0, 3, 4, 1, 2, 3],
                texture: None,
            });
            s = (v.safe_h() / 900.).min(v.safe_w() / 1380.);
            cx = v.left + v.safe_w() * 0.217;
            top = v.top + (v.safe_h() - 812. * s) * 0.5;
            logo_width = 612. * s;
        }
        flurries(v, t, 0., false);
        if guide {
            self.guide();
            return;
        }

        let cream = rgb(PAPER);
        let portrait = v.portrait();
        let lx = cx + if portrait { 0. } else { 9. * s };
        let ly = top + if portrait { 26. * s } else { 47. * s };
        let logo_height = logo_width * 406. / 680.;
        let caption_y = top + if portrait { 14. * s } else { 39. * s };
        if !portrait {
            let x = cx + 6. * s;
            let y = caption_y;
            text(
                &self.art.body,
                "U S S R",
                vec2(x - 64. * s, y),
                24. * s,
                cream,
            );
            symbol(Icon::Star, vec2(x, y - 1.5 * s), 32. * s, rgb(SCARLET));
            text(
                &self.art.body,
                "1 9 8 6",
                vec2(x + 65. * s, y),
                24. * s,
                cream,
            );
            for dir in [-1., 1.] {
                let a = x + dir * 119. * s;
                for i in 0..2 {
                    let b = a + dir * (74. - i as f32 * 19.) * s;
                    let y = y + (i as f32 * 6. - 3.) * s;
                    draw_line(a, y, b, y, s * 2.62, rgb(SCARLET));
                }
            }
        }
        draw_texture_ex(
            &self.art.title,
            lx - logo_width * 0.5,
            ly,
            WHITE,
            DrawTextureParams {
                dest_size: Some(vec2(logo_width, logo_height)),
                ..Default::default()
            },
        );
        let button_w = s * 402.;
        let (course, start, how, best) = if portrait {
            (379., 483., 588., 695.)
        } else {
            (472., 572., 683., 784.)
        };
        let y = top + course * s;
        let selector = centered(cx, y, button_w, 78. * s);
        let current = p.course();
        if portrait {
            text(
                &self.art.body,
                "USSR   /   1986",
                vec2(cx, ly + logo_height * 0.947),
                20. * s,
                cream,
            );
        }
        for dir in [-1., 1.] {
            let x = cx + dir * button_w * 0.439;
            let hit = centered(x, y, selector.h.max(38.), selector.h.max(38.));
            let hover = self.hit(hit, Action::Select(dir as isize));
            symbol(
                Icon::Arrow(dir),
                vec2(x, y),
                s * 33.,
                if hover { rgb(SCARLET) } else { cream },
            );
        }
        let name = current.name();
        let size = 32. * s;
        let label_width = dimensions(&self.art.display, name, size).width;
        let ix = cx - label_width * 0.5 - 16. * s;
        symbol(Icon::Mountain, vec2(ix, y - 10. * s), 33. * s, cream);
        text(
            &self.art.display,
            name,
            vec2(cx + 24. * s, y - 10. * s),
            size,
            cream,
        );
        let detail = format!(
            "{:.1} KM    /    {}",
            current.length() / 1000.,
            current.difficulty()
        );
        text(
            &self.art.body,
            &detail,
            vec2(cx, y + 19. * s),
            20. * s,
            rgb(0xc1d5db),
        );
        self.button(
            centered(cx, top + start * s, button_w, 98. * s),
            "START RUN",
            Action::Play,
            Icon::Play,
            true,
        );
        self.button(
            centered(cx, top + how * s, button_w, 78. * s),
            "HOW TO PLAY",
            Action::Guide,
            Icon::Controller,
            false,
        );
        let (cx, pby) = if portrait {
            (
                cx - 96. * s,
                v.bottom - (v.safe_w() / 9.8).clamp(35., 53.) * 1.14,
            )
        } else {
            (cx, top + best * s)
        };
        let record = p.record();
        let score = format!("{:06}", record.score);
        let gold = rgb(GOLD);
        symbol(Icon::Cup, vec2(cx - 124. * s, pby), 27. * s, gold);
        if record.millis == 0 {
            text(
                &self.art.body,
                "BEST SCORE",
                vec2(cx - 41. * s, pby),
                22. * s,
                cream,
            );
            text(
                &self.art.display,
                &score,
                vec2(cx + 77. * s, pby),
                28. * s,
                gold,
            );
        } else {
            text(
                &self.art.display,
                &score,
                vec2(cx - 61. * s, pby),
                26. * s,
                cream,
            );
            symbol(Icon::Stopwatch, vec2(cx + 13. * s, pby), 29. * s, gold);
            text(
                &self.art.display,
                &clock(record.millis),
                vec2(cx + 85. * s, pby),
                25. * s,
                cream,
            );
        }
        self.settings(p, true);
    }

    pub fn guide(&mut self) {
        let v = self.view;
        let tall = v.portrait();
        let width = if tall { 486. } else { 780. };
        let height = if tall { 765. } else { 718. };
        let s = (v.safe_w() / (width + 32.)).min(v.safe_h() / (height + 48.));
        let mid = vec2((v.right + v.left) * 0.5, (v.bottom + v.top) * 0.5);
        let r = centered(mid.x, mid.y, width * s, height * s);
        draw_rectangle(0., 0., v.w, v.h, fade(rgb(INK), 0.65));
        draw_rectangle(r.x, r.y, r.w, r.h, fade(rgb(INK), 0.976));
        draw_rectangle(r.x, r.y, r.w, 7. * s, rgb(SCARLET));
        let color = rgb(PAPER);
        let title_size = if tall { 52. } else { 62. };
        text(
            &self.art.display,
            "HOW TO PLAY",
            vec2(mid.x, r.y + 66. * s),
            title_size * s,
            color,
        );
        let close = centered(r.right() - 34. * s, r.y + 36. * s, 58. * s, 58. * s);
        let over = self.hit(close, Action::Back);
        symbol(
            Icon::Close,
            close.center(),
            26. * s,
            if over { rgb(SCARLET) } else { color },
        );
        let intro = if tall {
            "Reach the finish. Survive the bears."
        } else {
            "Reach the finish. Dodge trees, rocks and logs. Survive the bears."
        };
        text(
            &self.art.body,
            intro,
            vec2(mid.x, r.y + 125. * s),
            25. * s,
            rgb(0xc1dbe7),
        );
        let guide = if v.touch {
            [
                ("LEFT / RIGHT", "Carve across the slope"),
                ("UP / DOWN", "Tuck or brake. Flip off ramps"),
                ("JUMP", "Hold to spin. Hit ramps for a 1080°"),
                ("FIRE", "Hold to shoot. Auto-aim and reload"),
                ("DRINK", "Four seconds of speed and armour"),
                ("STARS", "Build a streak for up to 5× points"),
                ("BOTTLES", "Restock vodka. Carry up to three"),
                ("PAUSE", "Resume, restart or change course"),
            ]
        } else {
            [
                ("A / D", "Carve left or right. Arrow keys work too"),
                ("W / S", "Tuck or brake. Frontflip or backflip off ramps"),
                ("SPACE", "Jump. Hold to spin up to 1080° on ramps"),
                ("J / CLICK", "Hold to fire. Auto-aim locks on bears"),
                ("R", "Reload. Empty magazines refill automatically"),
                ("V", "Drink vodka for four seconds of speed and armour"),
                ("STARS", "Build a streak for up to 5× points"),
                ("ESC / P", "Pause the run and see more options"),
            ]
        };
        let gap = if tall { 60. } else { 55. };
        for (i, (left, right)) in guide.into_iter().enumerate() {
            let y = r.y + (188. + gap * i as f32) * s;
            let kx = r.x + if tall { 90. * s } else { 122. * s };
            let rule = rgb(0x244359);
            draw_line(
                r.x + 24. * s,
                y - gap * s * 0.48,
                r.right() - 24. * s,
                y - gap * s * 0.48,
                s * 1.7,
                rule,
            );
            let key = if tall { 22. } else { 26. };
            text(&self.art.display, left, vec2(kx, y), key * s, rgb(GOLD));
            let start = r.x + (if tall { 166. } else { 222. }) * s;
            let size = (if tall { 22. } else { 25. } as f32).min(
                (r.right() - start - 18. * s) / s * 24.
                    / dimensions(&self.art.body, right, 24.).width,
            ) * s;
            let width = dimensions(&self.art.body, right, size).width;
            text(
                &self.art.body,
                right,
                vec2(start + width * 0.5, y),
                size,
                color,
            );
        }
        self.button(
            centered(mid.x, r.bottom() - 72. * s, 296. * s, 76. * s),
            "GOT IT",
            Action::Back,
            Icon::Play,
            true,
        );
    }

    pub fn overlay(&mut self, r: &Run, p: &Profile, paused: bool, high: bool) {
        let v = self.view;
        let s = (v.safe_w() / 589.).min(v.safe_h() / 770.);
        let mid = vec2((v.right + v.left) * 0.5, (v.bottom + v.top) * 0.5);
        let title = if paused {
            "PAUSED"
        } else if r.phase == Phase::Finished {
            "RUN COMPLETE"
        } else {
            "WIPEOUT"
        };
        let panel_h = if paused { 610. } else { 670. };
        let box_rect = centered(mid.x, mid.y, 536. * s, panel_h * s);
        let point = |y| vec2(mid.x, box_rect.y + s * y);
        let button = |y, h| centered(mid.x, box_rect.y + s * y, 378. * s, h * s);
        draw_rectangle(0., 0., v.w, v.h, fade(rgb(INK), 0.43));
        draw_rectangle(
            box_rect.x,
            box_rect.y,
            box_rect.w,
            box_rect.h,
            fade(rgb(INK), 0.952),
        );
        draw_rectangle(box_rect.x, box_rect.y, box_rect.w, 7. * s, rgb(SCARLET));
        let color = rgb(PAPER);
        text(
            &self.art.body,
            r.course.name(),
            point(48.),
            26. * s,
            rgb(0xb4d6e2),
        );
        text(&self.art.display, title, point(117.), 72. * s, color);
        if paused {
            text(
                &self.art.body,
                &format!("{} M    /    {} M", r.s as i32, r.course.length() as i32),
                point(179.),
                28. * s,
                rgb(GOLD),
            );
            self.button(button(264., 85.), "RESUME", Action::Back, Icon::Play, true);
            self.button(
                button(361., 72.),
                "RESTART RUN",
                Action::Play,
                Icon::Arrow(1.),
                false,
            );
            self.button(
                button(451., 72.),
                "HOW TO PLAY",
                Action::Guide,
                Icon::Controller,
                false,
            );
            self.button(
                button(541., 72.),
                "MAIN MENU",
                Action::Home,
                Icon::Mountain,
                false,
            );
        } else {
            text(
                &self.art.display,
                &format!("{:06}", r.score),
                point(200.),
                75. * s,
                rgb(GOLD),
            );
            text(
                &self.art.body,
                if high { "NEW BEST SCORE" } else { "SCORE" },
                point(250.),
                22. * s,
                color,
            );
            let stats = [
                if r.phase == Phase::Finished {
                    ("BEST TIME", clock(p.record().millis))
                } else {
                    ("DISTANCE", format!("{} M", r.s as u32))
                },
                ("TIME", clock(r.millis())),
                ("BEARS", r.bears.to_string()),
                ("BEST SPIN", format!("{}°", r.best_spin)),
            ];
            for (i, (label, value)) in stats.into_iter().enumerate() {
                let dx = if i % 2 == 0 { -116. } else { 116. };
                let p = point(if i < 2 { 307. } else { 391. }) + Vec2::X * dx * s;
                text(&self.art.body, label, p, 22. * s, rgb(0xafcad7));
                text(
                    &self.art.display,
                    &value,
                    p + Vec2::Y * 32. * s,
                    36. * s,
                    color,
                );
            }
            self.button(
                button(510., 86.),
                "RUN AGAIN",
                Action::Play,
                Icon::Play,
                true,
            );
            self.button(
                button(607., 70.),
                "MAIN MENU",
                Action::Home,
                Icon::Mountain,
                false,
            );
        }
        self.settings(p, false);
    }
}
