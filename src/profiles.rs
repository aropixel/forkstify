//! Who is listening (0034): the choice of a profile at launch when there
//! are several, and again on `:profile`. The terminal's screen; the
//! profiles themselves are the core's (`forkstify_core::profile`).
use crate::keys::{self, Cmd};
use crate::tui::{SetupRow, SetupView, Tui};
use forkstify_core::profile;
use tokio::sync::mpsc::UnboundedReceiver;

/// The profile picked, or `None` to quit. The one active — the last used
/// at launch — is highlighted.
pub fn choose(rx: &mut UnboundedReceiver<Cmd>, tui: &mut Tui) -> Option<String> {
    let names = profile::list();
    if names.is_empty() {
        return Some(profile::active());
    }
    let mut cursor = names.iter().position(|n| *n == profile::active()).unwrap_or(0);
    keys::set_setup(true);
    let picked = loop {
        let mut rows = vec![SetupRow::Title("who is listening?".into()), SetupRow::Blank];
        for (i, name) in names.iter().enumerate() {
            rows.push(SetupRow::Choice { n: i + 1, label: name.clone(), note: String::new(), selected: i == cursor });
        }
        rows.push(SetupRow::Blank);
        rows.push(SetupRow::Dim("a new one: :profile new <name> once in, or forkstify --profile <name>".into()));
        let _ = tui.draw_setup(&SetupView {
            step: "profiles".into(),
            gauge: (0, 0),
            status: Vec::new(),
            rows: &rows,
            prompt: format!("[1-{} or ↑↓ then ⏎ · q]", names.len()),
            toast: None,
        });
        match rx.blocking_recv().unwrap_or(Cmd::Quit) {
            Cmd::Digit(n) if (1..=names.len()).contains(&n) => break Some(names[n - 1].clone()),
            Cmd::Up => cursor = cursor.saturating_sub(1),
            Cmd::Down => cursor = (cursor + 1).min(names.len() - 1),
            Cmd::Auto => break Some(names[cursor].clone()),
            Cmd::Quit | Cmd::Escape => break None,
            _ => {}
        }
    };
    keys::set_setup(false);
    picked
}
