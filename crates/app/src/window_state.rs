use gitcore::trace;
use gpui::{Bounds, Pixels, WindowBounds, bounds, point, px, size};
use std::path::PathBuf;

const MIN_WIDTH: f32 = 400.0;
const MIN_HEIGHT: f32 = 300.0;
const GRAB_DEPTH: f32 = 10.0;

fn whole(pixels: Pixels) -> i32 {
    f32::from(pixels).round() as i32
}

fn file_path() -> Option<PathBuf> {
    let base = std::env::var_os("LOCALAPPDATA")?;
    Some(PathBuf::from(base).join("git-win-wsl-gui").join("window.txt"))
}

pub fn load() -> Option<WindowBounds> {
    let text = match std::fs::read_to_string(file_path()?) {
        Ok(text) => text,
        Err(error) => {
            if error.kind() != std::io::ErrorKind::NotFound {
                trace::record(|| format!("cannot read window: {error}"));
            }
            return None;
        }
    };
    let window = decode(&text);
    if window.is_none() && !text.trim().is_empty() {
        trace::record(|| "window.txt has no usable window".to_owned());
    }
    window
}

pub fn save(window: &WindowBounds) {
    let Some(path) = file_path() else {
        return;
    };
    let written = path
        .parent()
        .map_or(Ok(()), std::fs::create_dir_all)
        .and_then(|()| std::fs::write(&path, encode(window)));
    if let Err(error) = written {
        trace::record(|| format!("cannot save window: {error}"));
    }
}


pub fn encode(window: &WindowBounds) -> String {
    let word = match window {
        WindowBounds::Maximized(_) => "maximized",
        WindowBounds::Windowed(_) | WindowBounds::Fullscreen(_) => "windowed",
    };
    let area = window.get_bounds();
    format!(
        "{word} {} {} {} {}\n",
        whole(area.origin.x),
        whole(area.origin.y),
        whole(area.size.width),
        whole(area.size.height)
    )
}

pub fn decode(text: &str) -> Option<WindowBounds> {
    let mut words = text.split_whitespace();
    let state = words.next()?;
    let mut numbers = [0.0_f32; 4];
    for number in &mut numbers {
        *number = words.next()?.parse::<i32>().ok()? as f32;
    }
    let [x, y, width, height] = numbers;
    if words.next().is_some() {
        return None;
    }
    let area = bounds(point(px(x), px(y)), size(px(width), px(height)));
    match state {
        "windowed" => Some(WindowBounds::Windowed(area)),
        "maximized" => Some(WindowBounds::Maximized(area)),
        _ => None,
    }
}

pub fn usable(saved: WindowBounds, screens: &[Bounds<Pixels>]) -> Option<(WindowBounds, usize)> {
    let area = saved.get_bounds();
    let grab = point(area.origin.x + area.size.width / 2.0, area.origin.y + px(GRAB_DEPTH));
    let big_enough = area.size.width >= px(MIN_WIDTH) && area.size.height >= px(MIN_HEIGHT);
    if !big_enough {
        return None;
    }
    let index = screens.iter().position(|screen| screen.contains(&grab))?;
    screens[index].contains(&area.center()).then_some((saved, index))
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{bounds, point, px, size};

    fn area(x: f32, y: f32, width: f32, height: f32) -> Bounds<Pixels> {
        bounds(point(px(x), px(y)), size(px(width), px(height)))
    }

    #[test]
    fn a_windowed_window_round_trips() {
        let window = WindowBounds::Windowed(area(120.0, 80.0, 1280.0, 800.0));
        assert_eq!(encode(&window), "windowed 120 80 1280 800\n");
        assert_eq!(decode(&encode(&window)), Some(window));
    }

    #[test]
    fn a_maximized_window_keeps_its_restore_bounds() {
        let window = WindowBounds::Maximized(area(-8.0, 40.0, 900.0, 600.0));
        assert_eq!(encode(&window), "maximized -8 40 900 600\n");
        assert_eq!(decode(&encode(&window)), Some(window));
    }

    #[test]
    fn a_full_screen_window_is_saved_as_windowed_with_its_restore_bounds() {
        let window = WindowBounds::Fullscreen(area(10.0, 20.0, 1000.0, 700.0));
        assert_eq!(
            decode(&encode(&window)),
            Some(WindowBounds::Windowed(area(10.0, 20.0, 1000.0, 700.0)))
        );
    }

    #[test]
    fn fractions_are_rounded_to_whole_pixels() {
        let window = WindowBounds::Windowed(area(10.4, 20.6, 1000.5, 700.2));
        assert_eq!(encode(&window), "windowed 10 21 1001 700\n");
    }

    #[test]
    fn windows_line_endings_and_no_final_newline_work() {
        let window = WindowBounds::Windowed(area(1.0, 2.0, 500.0, 400.0));
        assert_eq!(decode("windowed 1 2 500 400\r\n"), Some(window));
        assert_eq!(decode("windowed 1 2 500 400"), Some(window));
    }

    #[test]
    fn text_that_is_not_a_saved_window_gives_none() {
        for text in [
            "",
            "\n",
            "docked 1 2 500 400\n",
            "windowed 1 2 500\n",
            "windowed 1 2 500 x\n",
            "windowed 1 2 500 400 9\n",
            "windowed 1.5 2 500 400\n",
            "1 2 500 400\n",
        ] {
            assert_eq!(decode(text), None, "{text:?}");
        }
    }

    fn screens() -> Vec<Bounds<Pixels>> {
        vec![area(0.0, 0.0, 1920.0, 1040.0), area(1920.0, 0.0, 1280.0, 1000.0)]
    }

    #[test]
    fn a_window_inside_one_screen_is_usable() {
        let window = WindowBounds::Windowed(area(100.0, 100.0, 1280.0, 800.0));
        assert_eq!(usable(window, &screens()), Some((window, 0)));
    }

    #[test]
    fn a_window_on_the_second_screen_is_usable() {
        let window = WindowBounds::Windowed(area(2000.0, 50.0, 1000.0, 700.0));
        assert_eq!(usable(window, &screens()), Some((window, 1)));
    }

    #[test]
    fn a_window_with_its_top_middle_outside_every_screen_is_not_usable() {
        let right_of_all = WindowBounds::Windowed(area(9000.0, 100.0, 1000.0, 700.0));
        let above_all = WindowBounds::Windowed(area(100.0, -2000.0, 1000.0, 700.0));
        let below_all = WindowBounds::Windowed(area(100.0, 1100.0, 1000.0, 700.0));
        assert_eq!(usable(right_of_all, &screens()), None);
        assert_eq!(usable(above_all, &screens()), None);
        assert_eq!(usable(below_all, &screens()), None);
    }

    #[test]
    fn a_window_that_sticks_out_but_keeps_its_top_middle_on_a_screen_is_usable() {
        let window = WindowBounds::Windowed(area(-400.0, 100.0, 1000.0, 700.0));
        assert_eq!(usable(window, &screens()), Some((window, 0)));
    }

    #[test]
    fn the_top_middle_is_checked_ten_pixels_below_the_top_edge() {
        let just_inside = WindowBounds::Windowed(area(100.0, -10.0, 1000.0, 700.0));
        let just_outside = WindowBounds::Windowed(area(100.0, -11.0, 1000.0, 700.0));
        assert_eq!(usable(just_inside, &screens()), Some((just_inside, 0)));
        assert_eq!(usable(just_outside, &screens()), None);
    }

    #[test]
    fn a_tall_window_whose_center_is_below_the_screen_is_not_usable() {
        let window = WindowBounds::Windowed(area(100.0, 900.0, 1000.0, 800.0));
        assert_eq!(usable(window, &screens()), None);
    }

    #[test]
    fn a_window_whose_top_middle_and_center_are_on_different_screens_is_not_usable() {
        let stacked = [area(0.0, 0.0, 1920.0, 1000.0), area(0.0, 1000.0, 1920.0, 1000.0)];
        let across = WindowBounds::Windowed(area(100.0, 900.0, 1000.0, 600.0));
        let inside = WindowBounds::Windowed(area(100.0, 1100.0, 1000.0, 600.0));
        assert_eq!(usable(across, &stacked), None);
        assert_eq!(usable(inside, &stacked), Some((inside, 1)));
    }

    #[test]
    fn a_window_is_tiny_below_400_by_300() {
        let ok = WindowBounds::Windowed(area(100.0, 100.0, 400.0, 300.0));
        let narrow = WindowBounds::Windowed(area(100.0, 100.0, 399.0, 300.0));
        let short = WindowBounds::Windowed(area(100.0, 100.0, 400.0, 299.0));
        assert_eq!(usable(ok, &screens()), Some((ok, 0)));
        assert_eq!(usable(narrow, &screens()), None);
        assert_eq!(usable(short, &screens()), None);
    }

    #[test]
    fn with_no_screens_nothing_is_usable() {
        let window = WindowBounds::Windowed(area(100.0, 100.0, 1280.0, 800.0));
        assert_eq!(usable(window, &[]), None);
    }

    #[test]
    fn a_maximized_window_is_checked_by_its_restore_bounds() {
        let good = WindowBounds::Maximized(area(100.0, 100.0, 1280.0, 800.0));
        let gone = WindowBounds::Maximized(area(9000.0, 100.0, 1280.0, 800.0));
        assert_eq!(usable(good, &screens()), Some((good, 0)));
        assert_eq!(usable(gone, &screens()), None);
    }
}
