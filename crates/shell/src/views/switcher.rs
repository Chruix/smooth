//! Alt+Tab: macOS-style horizontal icon strip (`Strip`) or live window previews (`Grid`), numbered, filtered by typing.
use crate::state::*;
use crate::ui::*;
use smooth_core::color::Color;
use smooth_core::config::SwitcherStyle;
use smooth_core::i18n::tr;
use smooth_core::rect;

const PAD: f32 = 16.0;
const HEAD: f32 = 32.0;
const STRIP_PAD_X: f32 = 20.0;
const STRIP_PAD_Y: f32 = 16.0;
const STRIP_CELL_W: f32 = 94.0;
const STRIP_CELL_H: f32 = 98.0;
const STRIP_GAP_X: f32 = 6.0;
const STRIP_GAP_Y: f32 = 8.0;
const STRIP_CAPTION: f32 = 22.0;
const STRIP_BOX: f32 = 76.0;

/// Whether the switcher uses the macOS horizontal icon strip or the live window thumbnail grid.
pub fn is_strip(st: &State) -> bool {
    match st.cfg.switcher.style {
        SwitcherStyle::Auto => st.cfg.bar.is_mac(),
        SwitcherStyle::Strip => true,
        SwitcherStyle::Grid => false,
    }
}

/// Columns and rows for the horizontal icon strip.
fn strip_layout(n: usize, ctx: Ctx) -> (usize, usize) {
    let n = n.max(1);
    let room = (ctx.w * 0.86 - 2.0 * STRIP_PAD_X).max(STRIP_CELL_W);
    let max_cols = (((room + STRIP_GAP_X) / (STRIP_CELL_W + STRIP_GAP_X)).floor() as usize).clamp(1, 10);
    let cols = n.min(max_cols);
    (cols, n.div_ceil(cols))
}

/// Columns and tile size for `n` windows on this screen.
fn grid(n: usize, ctx: Ctx) -> (usize, f32, f32) {
    let n = n.max(1);
    let room = (ctx.w * 0.86 - 2.0 * PAD, ctx.h * 0.74 - 2.0 * PAD);
    let tile = |cols: usize| (room.0 / cols as f32).min(330.0).min((room.1 / n.div_ceil(cols) as f32 - HEAD) * 1.6);
    // Allow a small reduction in tile width to avoid an unnecessarily tall grid.
    // E.g. nine windows on a 1920x1080 screen fit 5+4 almost as large as 3+3+3.
    let most = (1..=n.min(9)).map(tile).fold(0.0, f32::max);
    let shape = |cols: usize| {
        let rows = n.div_ceil(cols);
        let w = tile(cols);
        let wide = cols as f32 * w / (rows as f32 * (w / 1.6 + HEAD));
        let empty = (cols * rows - n) as f32 / cols as f32;
        (wide / 2.6).ln().abs() + 0.75 * empty
    };
    let cols = (1..=n.min(9)).filter(|c| tile(*c) >= most * 0.95).min_by(|a, b| shape(*a).total_cmp(&shape(*b))).unwrap_or(1);
    let w = tile(cols);
    (cols, w, w / 1.6 + HEAD)
}

/// Column and row of the `i`th of `n` windows. A last row that is not full stands in the middle.
fn cell(i: usize, n: usize, cols: usize) -> (f32, f32) {
    let row = i / cols;
    let free = cols - (n - row * cols).min(cols);
    ((i % cols) as f32 + free as f32 / 2.0, row as f32)
}

pub fn size(st: &State, ctx: Ctx) -> (f32, f32) {
    let n = st.switch.len();
    let filter = if st.draft(Field::Filter).is_empty() { 0.0 } else { 40.0 };
    if is_strip(st) {
        if n == 0 {
            return (360.0, 124.0 + filter);
        }
        let (cols, rows) = strip_layout(n, ctx);
        let w = (cols as f32 * STRIP_CELL_W + (cols - 1) as f32 * STRIP_GAP_X + 2.0 * STRIP_PAD_X).max(240.0);
        let h = rows as f32 * STRIP_CELL_H + (rows - 1) as f32 * STRIP_GAP_Y + 2.0 * STRIP_PAD_Y + STRIP_CAPTION + filter;
        return (w, h);
    }
    if n == 0 {
        return (380.0, 130.0 + filter);
    }
    let (cols, w, h) = grid(n, ctx);
    ((cols as f32 * w + 2.0 * PAD).max(260.0), n.div_ceil(cols) as f32 * h + 2.0 * PAD + filter)
}

pub fn draw(ui: &mut Ui) {
    let (st, c) = (ui.st, ui.c);
    let strip = is_strip(st);
    let (pad_x, pad_y) = if strip { (STRIP_PAD_X, STRIP_PAD_Y) } else { (PAD, PAD) };
    let mut a = ui.p.area().inset(pad_x, pad_y);
    if !st.draft(Field::Filter).is_empty() {
        let mut f = a.cut_top(34.0);
        a.cut_top(6.0);
        ui.p.icon(g::SEARCH, f.cut_left(28.0), 14.0, c.dim);
        ui.edit(f, Field::Filter, "", 14.0);
    }
    if st.switch.is_empty() {
        return ui.empty(a, g::WINDOW, tr("No windows"), if st.draft(Field::Filter).is_empty() { "" } else { tr("Nothing matches") });
    }
    if strip {
        return draw_strip(ui, a);
    }
    let (cols, w, h) = grid(st.switch.len(), ui.ctx);
    let left = a.cx() - cols as f32 * w / 2.0;
    let mut close = None;
    for (i, hwnd) in st.switch.iter().enumerate() {
        let Some(win) = st.wins.iter().find(|x| x.hwnd == *hwnd) else { continue };
        let id = st.owner.get(hwnd).cloned().unwrap_or_default();
        let (x, y) = cell(i, st.switch.len(), cols);
        let r = rect(left + x * w, a.y + y * h, w, h).inset(4.0, 4.0);
        let on = i == st.selected;
        if on {
            ui.out.ring = Some((r, 16.0));
        }
        let s = ui.spot(r, &win.title, 16.0, Act::Window(*hwnd));
        s.role = Role::Radio(on);
        // Where pointing does not choose, it still has to show what a click would hit.
        s.glow = st.cfg.switcher.by_click.then_some(16.0);
        let mut t = rect(r.x + 10.0, r.y + 5.0, r.w - 14.0, 22.0);
        ui.picture(&IconRef::App(id.clone()), t.cut_left(18.0).center(17.0, 17.0));
        t.cut_left(7.0);
        if st.pointed == Some(*hwnd) {
            close = Some((t.cut_right(24.0).center(24.0, 24.0), format!("{} {}", tr("Close"), win.title), *hwnd));
        } else if i < 9 {
            ui.center(&(i + 1).to_string(), t.cut_right(18.0), 11.0, 600, c.faint);
        }
        ui.text(&win.title, t, 12.0, if on { 600 } else { 400 }, if on { c.text } else { c.dim });
        let shot = rect(r.x + 7.0, r.y + 30.0, r.w - 14.0, r.h - 37.0);
        ui.plate(shot, 11.0, c.card);
        if win.minimized {
            // The window manager keeps the last picture of it, which covers this. One that was never open has none.
            ui.picture(&IconRef::App(id), shot.center(48.0, 48.0));
        }
        ui.out.thumbs.push((*hwnd, shot));
    }
    // Behind all the others, which keep their numbers while the pointer goes from one to the next.
    if let Some((r, label, hwnd)) = close {
        ui.icon_button(r, g::CLOSE, &label, Act::CloseWindow(hwnd));
    }
}

fn draw_strip(ui: &mut Ui, a: smooth_core::Rect) {
    let (st, c) = (ui.st, ui.c);
    let n = st.switch.len();
    let (cols, _rows) = strip_layout(n, ui.ctx);
    let total_w = cols as f32 * STRIP_CELL_W + (cols - 1) as f32 * STRIP_GAP_X;
    let left = a.cx() - total_w / 2.0;
    let step_x = STRIP_CELL_W + STRIP_GAP_X;
    let step_y = STRIP_CELL_H + STRIP_GAP_Y;
    let mut close = None;
    for (i, hwnd) in st.switch.iter().enumerate() {
        let Some(win) = st.wins.iter().find(|x| x.hwnd == *hwnd) else { continue };
        let id = st.owner.get(hwnd).cloned().unwrap_or_default();
        let name = if id.is_empty() { win.title.clone() } else { st.app_name(&id) };
        let (x, y) = cell(i, n, cols);
        let r = rect(left + x * step_x, a.y + y * step_y, STRIP_CELL_W, STRIP_CELL_H);
        let on = i == st.selected;
        // Register window spot first so keyboard row navigation (`go_switcher`) maps 1:1 with `st.switch`.
        let s = ui.spot(r, &win.title, 18.0, Act::Window(*hwnd));
        s.role = Role::Radio(on);
        s.glow = st.cfg.switcher.by_click.then_some(18.0);
        let box_r = rect(r.cx() - STRIP_BOX / 2.0, r.y + 2.0, STRIP_BOX, STRIP_BOX);
        if on {
            let well = if c.dark { Color::WHITE.alpha(0.16) } else { Color::BLACK.alpha(0.09) };
            let rim = Color::WHITE.alpha(if c.dark { 0.35 } else { 0.65 });
            ui.p.fill(box_r, 18.0, well);
            ui.p.stroke(box_r.inset(0.5, 0.5), 17.5, 1.0, rim);
            ui.out.ring = Some((box_r, 18.0));
        }
        ui.picture(&IconRef::App(id), box_r.center(54.0, 54.0));
        if st.pointed == Some(*hwnd) {
            close = Some((rect(box_r.right() - 20.0, box_r.y - 2.0, 22.0, 22.0), format!("{} {}", tr("Close"), win.title), *hwnd));
        } else if i < 9 {
            ui.center(&(i + 1).to_string(), rect(box_r.x + 4.0, box_r.y + 3.0, 16.0, 14.0), 10.5, 600, c.faint);
        }
        if win.minimized {
            ui.p.circle(box_r.right() - 9.0, box_r.bottom() - 9.0, 3.0, c.dim);
        }
        ui.center(&name, rect(r.x + 2.0, box_r.bottom() + 4.0, r.w - 4.0, 16.0), 11.5, if on { 600 } else { 400 }, if on { c.text } else { c.dim });
    }
    if let Some(hwnd) = st.switch.get(st.selected) {
        if let Some(win) = st.wins.iter().find(|x| x.hwnd == *hwnd) {
            let caption = if win.minimized { format!("{} · {}", win.title, tr("Minimized")) } else { win.title.clone() };
            ui.center(&caption, rect(a.x + 8.0, a.bottom() - 18.0, a.w - 16.0, 18.0), 12.0, 400, c.dim);
        }
    }
    if let Some((r, label, hwnd)) = close {
        ui.icon_button(r, g::CLOSE, &label, Act::CloseWindow(hwnd));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    /// Draw the windows given as (window, app, minimized), and say which have a live picture.
    fn drawn(st: &mut State, windows: &[(isize, &str, bool)]) -> Vec<isize> {
        out(st, windows).thumbs.iter().map(|t| t.0).collect()
    }
    fn out(st: &mut State, windows: &[(isize, &str, bool)]) -> Out {
        use windows::Win32::System::WinRT::*;
        // The compositor wants one on its thread.
        let queue = DispatcherQueueOptions { dwSize: size_of::<DispatcherQueueOptions>() as u32, threadType: DQTYPE_THREAD_CURRENT, apartmentType: DQTAT_COM_STA };
        let _queue = unsafe { CreateDispatcherQueueController(queue) }.unwrap();
        for &(hwnd, id, minimized) in windows {
            st.wins.push(smooth_platform::wins::Win { hwnd, title: "Files".into(), aumid: id.into(), exe: String::new(), pid: 1, minimized, monitor: 0 });
            st.owner.insert(hwnd, id.into());
            st.switch.push(hwnd);
        }
        let st = &*st;
        let ctx = Ctx { apps: 0, monitor: 0, w: 1920.0, h: 1080.0 };
        let (w, h) = size(st, ctx);
        let mut out = Out::default();
        let gfx = smooth_compose::Gfx::new().unwrap();
        gfx.offscreen(w.ceil() as u32, h.ceil() as u32, 1.0, |p| {
            p.inner(rect(0.0, 0.0, w, h), |p| {
                let mut ui = Ui::new(p, st, ctx);
                draw(&mut ui);
                out = ui.done();
            })
        })
        .unwrap();
        out
    }
    fn state() -> State {
        let look = smooth_platform::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, language: "en", accent: None };
        let mut st = State::new(Default::default(), look);
        st.cfg.switcher.style = SwitcherStyle::Grid;
        st
    }
    #[test]
    fn strip_mode_lays_out_horizontal_icons_and_allows_closing() {
        let mut st = state();
        st.cfg.switcher.style = SwitcherStyle::Strip;
        st.pointed = Some(2);
        let o = out(&mut st, &[(1, "a", false), (2, "b", true), (3, "c", false)]);
        assert!(o.thumbs.is_empty());
        assert!(matches!(o.spots[0].act, Act::Window(1)));
        assert!(matches!(o.spots[1].act, Act::Window(2)));
        assert!(matches!(o.spots[2].act, Act::Window(3)));
        assert!(matches!(o.spots[3].act, Act::CloseWindow(2)));
        assert!(o.ring.is_some());
    }
    #[test]
    fn minimized_windows_have_a_picture_too() {
        assert_eq!(drawn(&mut state(), &[(1, "", false), (2, "", true)]), [1, 2]);
    }
    #[test]
    fn the_window_under_the_pointer_can_be_closed() {
        let mut st = state();
        st.pointed = Some(1);
        let is = out(&mut st, &[(1, "", false), (2, "", false)]).spots.into_iter().map(|s| s.act).collect::<Vec<_>>();
        assert!(matches!(is[..], [Act::Window(1), Act::Window(2), Act::CloseWindow(1)]), "the windows keep their places");
    }
    #[test]
    fn a_chosen_icon_is_shown_here_too() {
        let mut st = state();
        st.cfg.bar.icons.insert("a".into(), r"C:\a.png".into());
        drawn(&mut st, &[(1, "a", false), (2, "b", false)]);
        let mut asked: Vec<String> = st.wanted.borrow_mut().drain().collect();
        asked.sort();
        assert_eq!(asked, [r"C:\a.png", "a", "b"], "its own one as well, until the chosen one is there");
    }

    #[test]
    fn any_number_of_windows_fits_the_screen() {
        for (w, h) in [(1920.0, 1080.0), (1366.0, 768.0), (1080.0, 1920.0), (2560.0, 1440.0)] {
            let ctx = Ctx { apps: 0, monitor: 0, w, h };
            for n in 1..60 {
                let (cols, tw, th) = grid(n, ctx);
                assert!(cols as f32 * tw + 2.0 * PAD <= w && n.div_ceil(cols) as f32 * th + 2.0 * PAD <= h * 0.8, "{n} on {w}x{h}");
                assert!(tw > 40.0, "{n} on {w}x{h}: {tw}");
            }
        }
    }

    #[test]
    fn a_short_last_row_stands_in_the_middle() {
        let cells = |n, cols| (0..n).map(|i| cell(i, n, cols)).collect::<Vec<_>>();
        assert_eq!(cells(5, 3), [(0.0, 0.0), (1.0, 0.0), (2.0, 0.0), (0.5, 1.0), (1.5, 1.0)]);
        assert_eq!(cells(4, 2), [(0.0, 0.0), (1.0, 0.0), (0.0, 1.0), (1.0, 1.0)]);
        assert_eq!(cells(1, 1), [(0.0, 0.0)]);
    }

    #[test]
    fn nine_windows_use_two_centered_rows_on_landscape_screens() {
        for (w, h) in [(1920.0, 1080.0), (1366.0, 768.0), (2560.0, 1440.0), (3840.0, 2160.0)] {
            let ctx = Ctx { apps: 0, monitor: 0, w, h };
            assert_eq!(grid(8, ctx).0, 4);
            let (cols, tw, th) = grid(9, ctx);
            assert_eq!(cols, 5);
            assert_eq!(cell(5, 9, cols), (0.5, 1.0));
            assert_eq!(cell(8, 9, cols), (3.5, 1.0));
            assert!(cols as f32 * tw + 2.0 * PAD <= w * 0.86 + 0.01);
            assert!(2.0 * th + 2.0 * PAD <= h * 0.74 + 0.01);
            assert_eq!(grid(10, ctx).0, 5);
        }
    }

    #[test]
    fn wide_rather_than_tall() {
        let ctx = Ctx { apps: 10, monitor: 1, w: 1920.0, h: 1080.0 };
        let cols = |n| grid(n, ctx).0;
        assert_eq!((cols(1), cols(2), cols(3), cols(4)), (1, 2, 3, 2));
        assert_eq!((cols(5), cols(6), cols(7), cols(8), cols(9)), (3, 3, 4, 4, 5));
    }
}
