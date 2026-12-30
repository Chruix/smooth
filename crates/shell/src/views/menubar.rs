//! Top macOS-style Liquid Glass menu bar: brand/system menu, active app & quick utilities on the left,
//! compact live pill in the center (only when active), and status/tray/Control Center/Spotlight/clock on the right.
use super::bar::{battery_color, battery_glyph, degrees, doing, limit_rings, menubar_tray, music_color, net_glyph, on_bar, percent, sky_glyph, spaced, status, volume_glyph};
use crate::state::*;
use crate::ui::*;
use smooth_core::agents::Maker;
use smooth_core::color::Color;
use smooth_core::config::{DateShows, Island, Percentage, Status, Symbol};
use smooth_core::date::{minutes, Date};
use smooth_core::i18n::{comma, tr};
use smooth_core::{rect, Rect};

/// Height of the top menu bar in device-independent pixels.
pub const H: f32 = 30.0;

const ITEM_H: f32 = 24.0;
const ITEM_R: f32 = 6.0;
const PAD_X: f32 = 10.0;
const GAP: f32 = 4.0;

fn pill_y() -> f32 {
    (H - ITEM_H) / 2.0
}

fn control_center_icon(ui: &Ui, r: Rect) {
    let ink = if ui.c.dark { Color::WHITE.alpha(0.92) } else { ui.c.text };
    let dim = if ui.c.dark { Color::WHITE.alpha(0.32) } else { Color::BLACK.alpha(0.24) };
    let w = 15.0;
    let h = 6.5;
    let x = r.cx() - w / 2.0;
    let top = rect(x, r.cy() - h - 1.2, w, h);
    let bot = rect(x, r.cy() + 1.2, w, h);
    // Top switch: stroked pill track with right knob.
    ui.p.stroke(top, h / 2.0, 1.1, if ui.c.dark { Color::WHITE.alpha(0.42) } else { Color::BLACK.alpha(0.32) });
    ui.p.circle(top.right() - h / 2.0, top.cy(), h / 2.0 - 0.5, ink);
    // Bottom switch: filled solid track with left knob.
    ui.p.fill(bot, h / 2.0, dim);
    ui.p.circle(bot.x + h / 2.0, bot.cy(), h / 2.0 - 0.5, ink);
}

fn active_pill(ui: &Ui, r: Rect, on: bool) {
    if !on {
        return;
    }
    let c = ui.c;
    if c.edge.is_some() {
        ui.p.fill(r, ITEM_R, c.accent);
        return;
    }
    if c.dark {
        ui.p.fill_gradient(r, ITEM_R, &[(0.0, Color::WHITE.alpha(0.26)), (1.0, Color::WHITE.alpha(0.18))], false);
        ui.p.stroke_gradient(r.inset(0.4, 0.4), (ITEM_R - 0.4).max(0.0), 0.75, &[(0.0, Color::WHITE.alpha(0.38)), (1.0, Color::WHITE.alpha(0.12))], false);
    } else {
        ui.p.fill_gradient(r, ITEM_R, &[(0.0, Color::BLACK.alpha(0.13)), (1.0, Color::BLACK.alpha(0.09))], false);
        ui.p.stroke_gradient(r.inset(0.4, 0.4), (ITEM_R - 0.4).max(0.0), 0.75, &[(0.0, Color::WHITE.alpha(0.65)), (1.0, Color::WHITE.alpha(0.22))], false);
    }
}

pub fn draw(ui: &mut Ui) {
    let (st, c) = (ui.st, ui.c);
    let w = ui.ctx.w;
    let py = pill_y();
    let active_top = st.top_active.as_ref();

    // Subtle bottom glass hairline separating the menu bar from the desktop.
    let line_col = if c.edge.is_some() {
        c.text
    } else if c.dark {
        Color::WHITE.alpha(0.14)
    } else {
        Color::BLACK.alpha(0.10)
    };
    ui.p.fill(rect(0.0, H - 1.0, w, 1.0), 0.0, line_col);

    // ── Left section ──────────────────────────────────────────────────────────
    let mut lx = PAD_X;

    // 1. System / Brand menu button.
    let brand_r = rect(lx, py, 32.0, ITEM_H);
    active_pill(ui, brand_r, active_top == Some(&What::Menu(Menu::Apple)));
    draw_sprite(ui.p, &c, &Drawn::Mark, brand_r.center(14.0, 14.0));
    let s = ui.spot(brand_r, smooth_core::APP, ITEM_R, Act::Open(What::Menu(Menu::Apple)));
    s.alt = Act::Open(What::Menu(Menu::System));
    s.tip = Some(smooth_core::APP.into());
    lx += brand_r.w + GAP;

    // 2. Active application name (bold).
    let active = st.active_app();
    let app_label = active.as_ref().map_or_else(|| smooth_core::APP.to_string(), |(_, n)| n.clone());
    let app_w = (ui.p.measure(&app_label, 13.0, 600).ceil() + 18.0).min(240.0);
    let app_r = rect(lx, py, app_w, ITEM_H);
    active_pill(ui, app_r, matches!(active_top, Some(What::Menu(Menu::App(_) | Menu::Bar))));
    ui.text(&app_label, app_r.inset(9.0, 0.0), 13.0, 600, c.text);
    let app_act = active.as_ref().map_or(Act::Open(What::Menu(Menu::Bar)), |(id, _)| Act::Open(What::Menu(Menu::App(id.clone()))));
    ui.spot(app_r, &app_label, ITEM_R, app_act).alt = Act::Open(What::Menu(Menu::Bar));
    lx += app_r.w + GAP;

    // 3. Quick utility menu items.
    let util_col = if c.dark { Color::WHITE.alpha(0.88) } else { c.text.alpha(0.88) };
    let win_label = tr("Switch windows");
    let win_w = (ui.p.measure(win_label, 12.5, 400).ceil() + 16.0).min(180.0);
    let win_r = rect(lx, py, win_w, ITEM_H);
    active_pill(ui, win_r, active_top == Some(&What::Switcher));
    ui.center(win_label, win_r, 12.5, 400, util_col);
    ui.spot(win_r, win_label, ITEM_R, Act::Toggle(What::Switcher));
    lx += win_r.w + GAP;

    if st.desks.all.len() > 1 {
        let desk_label = tr("Desktop {}").replace("{}", &(st.desks.shown + 1).to_string());
        let desk_w = ui.p.measure(&desk_label, 12.5, 400).ceil() + 16.0;
        let desk_r = rect(lx, py, desk_w, ITEM_H);
        active_pill(ui, desk_r, active_top == Some(&What::Menu(Menu::Desktops)));
        ui.center(&desk_label, desk_r, 12.5, 400, util_col);
        ui.spot(desk_r, &desk_label, ITEM_R, Act::Open(What::Menu(Menu::Desktops)));
        lx += desk_r.w + GAP;
    }

    // ── Right section (laid out right-to-left) ────────────────────────────────
    // Far-right Show Desktop edge sliver (hover to peek desktop, click to toggle desktop).
    let desk_edge = rect(w - 10.0, 0.0, 10.0, H);
    let edge_col = if c.dark { Color::WHITE.alpha(0.22) } else { Color::BLACK.alpha(0.16) };
    ui.p.fill(rect(w - 9.0, 7.0, 1.0, 16.0), 0.5, edge_col);
    let ds = ui.spot(desk_edge, tr("Show desktop"), 4.0, Act::ShowDesktop);
    ds.tip = Some(tr("Show desktop").into());
    ds.glow = Some(4.0);

    let mut rx = w - 14.0;
    let icon_ink = if c.dark { Color::WHITE.alpha(0.92) } else { c.text };

    // 1. Date & Clock.
    let day = Date::of(st.now);
    let date = if st.cfg.status.date == DateShows::Off { String::new() } else { st.bar_date(st.cfg.status.date) };
    let time = st.bar_clock(st.now);
    let time_like = st.bar_clock(20 * 3600);
    let clock_show = st.cfg.status.shows(Symbol::Clock) || date.is_empty();
    let date_w = if date.is_empty() { 0.0 } else { ui.p.measure(&date, 13.0, 400).ceil() + 8.0 };
    let time_w = if clock_show { ui.p.measure(&time, 13.0, 600).max(ui.p.measure(&time_like, 13.0, 600)).ceil() + 1.0 } else { 0.0 };
    let clock_w = date_w + time_w + 16.0;
    rx -= clock_w;
    let clock_r = rect(rx, py, clock_w, ITEM_H);
    let (cname, copens) = if st.cfg.status.calendar { ("Calendar", What::Calendar) } else { ("Home", What::Home) };
    active_pill(ui, clock_r, active_top == Some(&copens));
    let mut cr = clock_r.inset(8.0, 0.0);
    if !date.is_empty() {
        ui.text(&date, cr.cut_left(date_w), 13.0, 400, c.text);
    }
    if clock_show {
        ui.right(&time, cr, 13.0, 600, c.text);
    }
    let long = st.long_date(day) + &st.second(day).map_or(String::new(), |d| format!(" · {}", d.full));
    let cs = ui.spot(clock_r, tr(cname), ITEM_R, Act::Toggle(copens));
    cs.alt = Act::Open(What::Menu(Menu::Bar));
    cs.detail = format!("{long}{}{}", comma(), st.clock(minutes(st.now)));
    cs.tip = Some(smooth_core::i18n::capital(&long));
    rx -= GAP;

    // 2. Control Center icon (two stacked pill toggles).
    rx -= 28.0;
    let cc_r = rect(rx, py, 28.0, ITEM_H);
    active_pill(ui, cc_r, active_top == Some(&What::Quick(Quick::Main)));
    control_center_icon(ui, cc_r);
    let cc_s = ui.spot(cc_r, tr("Quick settings"), ITEM_R, Act::Toggle(What::Quick(Quick::Main)));
    cc_s.alt = Act::Open(What::Settings(Page::Quick));
    cc_s.tip = Some(tr("Quick settings").into());
    rx -= GAP;

    // 3. Spotlight Search icon.
    rx -= 26.0;
    let sp_r = rect(rx, py, 26.0, ITEM_H);
    active_pill(ui, sp_r, active_top == Some(&What::Spotlight));
    ui.p.icon(g::SEARCH, sp_r, 13.5, icon_ink);
    let sp_s = ui.spot(sp_r, tr("Search"), ITEM_R, Act::Toggle(What::Spotlight));
    sp_s.tip = Some(tr("Search").into());
    rx -= GAP;

    // 4. Battery.
    if let Some(b) = st.battery.as_ref().filter(|_| st.cfg.status.shows(Symbol::Battery)) {
        let low = b.percent <= Status::LOW && !b.plugged;
        let show_pct = match st.cfg.status.battery_percent {
            Percentage::Always => true,
            Percentage::Low => low,
            Percentage::Never => false,
        };
        let pct = if show_pct { smooth_core::i18n::percent(b.percent) } else { String::new() };
        let pct_w = if show_pct { ui.p.measure(&pct, 12.0, 500).max(ui.p.measure("100%", 12.0, 500)).ceil() + 4.0 } else { 0.0 };
        let bw = 20.0 + pct_w + 10.0;
        rx -= bw;
        let br = rect(rx, py, bw, ITEM_H);
        active_pill(ui, br, active_top == Some(&What::Quick(Quick::Power)));
        let mut bi = br.inset(5.0, 0.0);
        if show_pct {
            ui.text(&pct, bi.cut_left(pct_w), 12.0, 500, c.dim);
        }
        ui.p.icon(battery_glyph(b), bi, 16.0, battery_color(b, &c, icon_ink));
        let bs = ui.spot(br, tr("Power"), ITEM_R, Act::Toggle(What::Quick(Quick::Power)));
        bs.tip = Some(format!("{}{}{}", smooth_core::i18n::percent(b.percent), comma(), super::quick::battery(b)));
        rx -= GAP;
    }

    // 5. Sound / Volume.
    if st.cfg.status.shows(Symbol::Sound) {
        rx -= 26.0;
        let sr = rect(rx, py, 26.0, ITEM_H);
        active_pill(ui, sr, active_top == Some(&What::Quick(Quick::Sound)));
        ui.p.icon(volume_glyph(st), sr, 14.0, if st.sound.muted { c.dim } else { icon_ink });
        let ss = ui.spot(sr, tr("Sound"), ITEM_R, Act::Toggle(What::Quick(Quick::Sound)));
        ss.tip = Some(if st.sound.muted { tr("Muted").into() } else { format!("{} {}", tr("Volume"), percent(st.sound.volume)) });
        rx -= GAP;
    }

    // 6. Wi-Fi / Network.
    if st.cfg.status.shows(Symbol::Network) {
        rx -= 26.0;
        let nr = rect(rx, py, 26.0, ITEM_H);
        active_pill(ui, nr, active_top == Some(&What::Quick(Quick::Wifi)));
        let gl = if st.net.flight { g::AIRPLANE } else { net_glyph(st) };
        ui.p.icon(gl, nr, 14.0, if st.net.online || st.net.flight { icon_ink } else { c.dim });
        let ns = ui.spot(nr, tr("Network"), ITEM_R, Act::Toggle(What::Quick(Quick::Wifi)));
        let words = status(st);
        if !words.is_empty() {
            ns.tip = Some(words.join(" · "));
        }
        rx -= GAP;
    }

    // 7. Microphone / Camera active privacy dots (macOS amber/green dots).
    let mic = !st.in_use.microphone.is_empty() && st.cfg.status.shows(Symbol::Microphone);
    let cam = !st.in_use.camera.is_empty() && st.cfg.status.shows(Symbol::Camera);
    if mic || cam {
        let dw = if mic && cam { 24.0 } else { 14.0 };
        rx -= dw;
        let dr = rect(rx, py, dw, ITEM_H);
        let mut x = dr.x + 5.0;
        if mic {
            ui.p.circle(x + 2.5, dr.cy(), 3.2, c.warn);
            x += 10.0;
        }
        if cam {
            ui.p.circle(x + 2.5, dr.cy(), 3.2, c.good);
        }
        ui.spot(dr, tr("Quick settings"), ITEM_R, Act::Toggle(What::Quick(Quick::Main))).tip = Some(status(st).join(" · "));
        rx -= GAP;
    }

    // 8. Keyboard layout.
    if let Some(l) = st.keyboard.layout() {
        let text = st.keyboard.sign.unwrap_or(&l.short);
        let widest = st.keyboard.layouts.iter().map(|k| k.short.as_str()).max_by(|a, b| ui.p.measure(a, 11.5, 600).total_cmp(&ui.p.measure(b, 11.5, 600))).unwrap_or(text);
        let kw = ui.p.measure(text, 11.5, 600).max(ui.p.measure(widest, 11.5, 600)).ceil() + 12.0;
        rx -= kw;
        let kr = rect(rx, py, kw, ITEM_H);
        active_pill(ui, kr, active_top == Some(&What::Menu(Menu::Keyboard)));
        ui.p.fill(kr.inset(1.0, 2.5), 4.5, if c.dark { Color::WHITE.alpha(0.10) } else { Color::BLACK.alpha(0.08) });
        ui.center(text, kr, 11.5, 600, c.text);
        let ks = ui.spot(kr, tr("Keyboard language"), ITEM_R, Act::Open(What::Menu(Menu::Keyboard)));
        ks.tip = Some(l.name.clone());
        rx -= GAP;
    }

    // 9. Weather (when enabled & loaded).
    if let Some(wt) = st.weather.as_ref().filter(|_| st.cfg.status.shows(Symbol::Weather)) {
        let temp = degrees(st, wt.temp);
        let gl = sky_glyph(wt.sky, wt.day);
        let gl_w = ui.p.measure(gl, 12.5, 400).ceil() + 3.0;
        let ww = gl_w + 3.0 + ui.p.measure(&temp, 12.5, 500).ceil() + 12.0;
        rx -= ww;
        let wr = rect(rx, py, ww, ITEM_H);
        active_pill(ui, wr, active_top == Some(&What::Weather));
        let mut wi = wr.inset(6.0, 0.0);
        ui.text(gl, wi.cut_left(gl_w), 12.5, 400, c.text);
        ui.right(&temp, wi, 12.5, 500, c.text);
        ui.spot(wr, tr("Weather"), ITEM_R, Act::Toggle(What::Weather)).tip = Some(format!("{} · {}", super::widgets::sky_name(wt.sky), temp));
        rx -= GAP;
    }

    // 10. System tray icons & overflow chevron.
    let (shown_tray, overflow_tray) = menubar_tray(st, ui.ctx);
    for &i in shown_tray.iter().rev() {
        rx -= 24.0;
        let qr = rect(rx, py, 24.0, ITEM_H);
        super::quick::tray_icon(ui, i, qr);
        rx -= 2.0;
    }
    if !overflow_tray.is_empty() {
        rx -= 22.0;
        let tr_r = rect(rx, py, 22.0, ITEM_H);
        active_pill(ui, tr_r, active_top == Some(&What::Widget(Island::Tray)));
        ui.p.icon(g::DOWN, tr_r, 10.5, c.dim);
        let ts = ui.spot(tr_r, tr("In the background"), ITEM_R, Act::Toggle(What::Widget(Island::Tray)));
        ts.alt = Act::Open(What::Quick(Quick::Tray));
        ts.tip = Some(tr("In the background").into());
        rx -= 2.0;
    }

    // 11. Compact AI limits ring.
    if st.cfg.bar.zone(Island::Ai).is_some() {
        let first: Vec<_> = on_bar(st).flat_map(|(_, ws)| ws).take(3).collect();
        if !first.is_empty() {
            rx -= 26.0;
            let ar = rect(rx, py, 26.0, ITEM_H);
            active_pill(ui, ar, active_top == Some(&What::Widget(Island::Ai)));
            limit_rings(ui, ar, &first, 7.5, 1.8, c.dim);
            let as_ = ui.spot(ar, tr("AI limits"), ITEM_R, Act::Toggle(What::Widget(Island::Ai)));
            as_.tip = Some(tr("AI limits").into());
            rx -= GAP;
        }
    }

    // ── Center live pill (only when active and room permits) ──────────────────
    let pill = st.pill(ui.ctx.monitor);
    if pill != Pill::Idle {
        let avail = rx - lx - 24.0;
        if avail >= 120.0 {
            draw_live_pill(ui, pill, lx + 12.0, rx - 12.0, avail.min(340.0));
        }
    }
}

fn draw_live_pill(ui: &mut Ui, pill: Pill, min_x: f32, max_x: f32, max_w: f32) {
    let (st, c) = (ui.st, ui.c);
    let bg = if c.dark { Color::WHITE.alpha(0.11) } else { Color::BLACK.alpha(0.08) };
    let rim = if c.dark { Color::WHITE.alpha(0.22) } else { Color::WHITE.alpha(0.65) };
    let place = |w: f32| {
        let w = w.min(max_w);
        let ideal = (ui.ctx.w - w) / 2.0;
        let x = ideal.clamp(min_x, (max_x - w).max(min_x));
        rect(x.round(), pill_y(), w, ITEM_H)
    };
    let shell = |ui: &Ui, r: Rect| {
        ui.p.fill(r, ITEM_H / 2.0, bg);
        ui.p.stroke(r.inset(0.4, 0.4), ITEM_H / 2.0 - 0.4, 0.75, rim);
    };

    match pill {
        Pill::Idle => {}
        Pill::Media => {
            let Some(t) = &st.track else { return };
            let tw = ui.p.measure(&t.title, 12.0, 600).ceil();
            let r = place((8.0 + 18.0 + 7.0 + tw + 10.0 + 20.0 + 8.0).clamp(130.0, max_w));
            shell(ui, r);
            let mut a = r.inset(6.0, 0.0);
            let art = a.cut_left(18.0).center(18.0, 18.0);
            match &st.cover {
                Some(k) => ui.p.image(&k.1, art, 4.5, 1.0),
                None => ui.picture(&IconRef::App(t.app.clone()), art),
            }
            a.cut_left(6.0);
            let wave_r = a.cut_right(20.0).center(18.0, 13.0);
            ui.out.wave = Some((wave_r, music_color(st)));
            a.cut_right(5.0);
            ui.text(&t.title, a, 12.0, 600, c.text);
            ui.spot(r, &format!("{} – {}", t.title, t.artist), ITEM_H / 2.0, Act::Toggle(if st.cfg.pill.player { What::Player } else { What::Home }));
        }
        Pill::Timer => {
            let Some(t) = &st.timer else { return };
            let (time, full) = t.shown();
            let w = 24.0 + ui.p.measure(&time, 12.5, 600).ceil() + 20.0;
            let r = place(w.clamp(92.0, max_w));
            shell(ui, r);
            let mut a = r.inset(8.0, 0.0);
            let ring = a.cut_left(16.0);
            ui.p.ring(ring.cx(), ring.cy(), 6.5, 2.0, full, c.accent, c.track);
            a.cut_left(6.0);
            ui.text(&time, a, 12.5, 600, c.text);
            ui.spot(r, tr("Timer"), ITEM_H / 2.0, Act::Toggle(What::Home));
        }
        Pill::Volume | Pill::Light => {
            let (gl, v) =
                if pill == Pill::Light { (g::SUN, st.light.map_or(0.0, |l| l.0)) } else { (volume_glyph(st), st.louder.as_ref().map_or(if st.sound.muted { 0.0 } else { st.sound.volume }, |l| l.1)) };
            let r = place(156.0);
            shell(ui, r);
            let mut a = r.inset(10.0, 0.0);
            ui.p.icon(gl, a.cut_left(14.0), 12.5, c.text);
            a.cut_left(7.0);
            let pct = percent(v);
            let pw = ui.p.measure("100%", 11.5, 600).ceil() + 2.0;
            ui.right(&pct, a.cut_right(pw), 11.5, 600, c.text);
            a.cut_right(7.0);
            let track = rect(a.x, a.cy() - 2.5, a.w, 5.0);
            ui.p.fill(track, 2.5, c.track);
            ui.p.fill(rect(track.x, track.y, (track.w * v.clamp(0.0, 1.0)).max(if v > 0.0 { 5.0 } else { 0.0 }), track.h), 2.5, c.accent);
        }
        Pill::Code => {
            let Some(k) = &st.code else { return };
            let digits = spaced(&k.digits);
            let r = place((ui.p.shared().typed(&digits, 12.5, 600, false).ceil() + 56.0).clamp(110.0, max_w));
            shell(ui, r);
            let mut a = r.inset(10.0, 0.0);
            ui.p.icon(g::KEY, a.cut_left(14.0), 12.0, c.dim);
            a.cut_left(6.0);
            ui.p.icon(if k.copied { g::CHECK } else { g::COPY }, a.cut_right(14.0), 12.0, if k.copied { c.good } else { c.dim });
            a.cut_right(5.0);
            ui.center(&digits, a, 12.5, 600, c.text);
            ui.spot(r, tr("Copy"), ITEM_H / 2.0, Act::CopyCode);
        }
        Pill::Agents => {
            let list = st.busy_agents();
            let Some(a0) = list.first() else { return };
            let label = if list.len() == 1 { a0.title.clone() } else { format!("{} · {}", list.len(), doing(a0.phase)) };
            let r = place((ui.p.measure(&label, 12.0, 600).ceil() + 44.0).clamp(120.0, max_w));
            shell(ui, r);
            let mut a = r.inset(8.0, 0.0);
            let ir = a.cut_left(16.0);
            match st.app_by(a0.by) {
                Some(app) => ui.picture(&IconRef::App(app.id.clone()), ir.center(15.0, 15.0)),
                None if a0.by != Maker::T3 => super::marks::draw(ui.p, a0.by.name(), ir.center(14.0, 14.0), c.text),
                None => ui.p.icon(g::CODE, ir, 12.0, c.dim),
            }
            a.cut_left(6.0);
            ui.text(&label, a, 12.0, 600, if a0.phase.waits() { c.warn } else { c.text });
            ui.spot(r, &label, ITEM_H / 2.0, Act::Agent(a0.id.clone()));
        }
        Pill::Toast => {
            let Some(t) = &st.toast else { return };
            let title = if t.note.title.is_empty() { &t.note.app } else { &t.note.title };
            let r = place((ui.p.measure(title, 12.0, 600).ceil() + 44.0).clamp(120.0, max_w));
            shell(ui, r);
            let mut a = r.inset(8.0, 0.0);
            super::note::face(ui, t, a.cut_left(16.0).center(16.0, 16.0));
            a.cut_left(6.0);
            let (label, act) = super::note::whole(t);
            ui.text(title, a, 12.0, 600, c.text);
            ui.spot(r, &label, ITEM_H / 2.0, act);
        }
        Pill::Shot => {
            let r = place(140.0);
            shell(ui, r);
            let mut a = r.inset(10.0, 0.0);
            ui.p.icon(g::CAMERA, a.cut_left(16.0), 12.5, c.accent);
            a.cut_left(5.0);
            ui.text(tr("Screenshot"), a, 12.0, 600, c.text);
            ui.spot(r, tr("Screenshot"), ITEM_H / 2.0, Act::Open(What::Shot));
        }
        Pill::Hint => {
            let Some(h) = &st.hint else { return };
            let text = format!("{} {}", h.what, h.how).trim().to_string();
            let r = place((ui.p.measure(&text, 12.0, 600).ceil() + 42.0).clamp(100.0, max_w));
            shell(ui, r);
            let mut a = r.inset(10.0, 0.0);
            ui.p.icon(h.glyph, a.cut_left(14.0), 12.0, c.dim);
            a.cut_left(6.0);
            ui.text(&text, a, 12.0, 600, c.text);
        }
        Pill::Keyboard => {
            let Some(l) = st.keyboard.layout() else { return };
            let r = place((ui.p.measure(&l.name, 12.0, 600).ceil() + 42.0).clamp(90.0, max_w));
            shell(ui, r);
            let mut a = r.inset(10.0, 0.0);
            ui.p.icon(g::KEYBOARD, a.cut_left(14.0), 12.0, c.dim);
            a.cut_left(6.0);
            ui.text(&l.name, a, 12.0, 600, c.text);
        }
        Pill::Next(start, title) => {
            let min = (start - st.now + 59) / 60;
            let when = if min > 0 { format!("{min}m") } else { tr("now").to_string() };
            let text = format!("{title} · {when}");
            let r = place((ui.p.measure(&text, 12.0, 600).ceil() + 42.0).clamp(120.0, max_w));
            shell(ui, r);
            let mut a = r.inset(10.0, 0.0);
            ui.p.icon(g::CALENDAR, a.cut_left(14.0), 12.0, c.accent);
            a.cut_left(6.0);
            ui.text(&text, a, 12.0, 600, c.text);
            ui.spot(r, &title, ITEM_H / 2.0, Act::Toggle(What::Home));
        }
    }
}
