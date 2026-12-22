#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod bench;
mod branches;
mod detail;
mod graph;
mod keyboard;
mod keymap;
mod motion;
mod operation;
mod repo_view;
mod settings;
mod shell;
mod sync;
mod tab_list;
mod tab_session;
mod tab_title;
mod theme;
mod window_size;
mod window_state;
mod working;
#[cfg(test)]
mod patch_parse_tests;

use gitcore::trace;
use gpui::{App, AppContext, Bounds, Pixels, WindowBounds, WindowOptions};
use gpui_component::Root;
use shell::Shell;

fn start_trace() {
    let Some(base) = std::env::var_os("LOCALAPPDATA") else {
        return;
    };
    let path = std::path::PathBuf::from(base)
        .join("git-win-wsl-gui")
        .join("app.log");
    if trace::init(&path).is_err() {
        return;
    }
    trace::record(|| format!("start version {}", env!("CARGO_PKG_VERSION")));
    let previous = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        trace::record(|| {
            format!("panic: {info} | {}", std::backtrace::Backtrace::force_capture())
        });
        previous(info);
    }));
}

fn main() {
    start_trace();
    let keymap = keymap::load();
    keymap::record(&keymap);
    let initial_path = std::env::args().nth(1);
    gpui_platform::application().run(move |cx: &mut App| {
        gpui_component::init(cx);
        keymap::record_library_clashes(&keymap, cx);
        cx.bind_keys(keymap::key_bindings(&keymap, cx));
        cx.set_global(keymap::Current(keymap));
        motion::follow_system(cx);
        theme::load_fonts(cx);
        theme::apply(cx);
        let displays = cx.displays();
        let screens: Vec<Bounds<Pixels>> =
            displays.iter().map(|display| display.visible_bounds()).collect();
        let (window_bounds, display_id) = match window_state::load()
            .and_then(|saved| window_state::usable(saved, &screens))
        {
            Some((window, index)) => (Some(window), Some(displays[index].id())),
            None => {
                let centered = cx.primary_display().map(|display| {
                    let visible = display.visible_bounds();
                    let fitted = window_size::default_size(visible.size);
                    WindowBounds::Windowed(Bounds::centered_at(visible.center(), fitted))
                });
                (centered, None)
            }
        };
        let options = WindowOptions { window_bounds, display_id, ..WindowOptions::default() };
        cx.open_window(options, |window, cx| {
            window.on_window_should_close(cx, |window, _cx| {
                window_state::save(&window.window_bounds());
                true
            });
            let shell = cx.new(|cx| Shell::new(window, cx));
            shell.update(cx, |shell, cx| shell.restore(window, cx));
            if let Some(path) = initial_path {
                shell.update(cx, |shell, cx| shell.open(path, window, cx));
            }
            cx.new(|cx| Root::new(shell, window, cx))
        })
        .expect("open window");
        cx.activate(true);
    });
}
