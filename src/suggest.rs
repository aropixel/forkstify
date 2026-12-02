//! `:suggest` — the screen where the listener decides what the agent
//! proposed (`Propositions.dc.html`). The prompt, the call and the list
//! live in the core (`forkstify_core::suggest`), shared with the app.

pub use forkstify_core::suggest::*;
use forkstify_core::catalog::AUDIENCE;

/// Where the screen stands in deciding the highlighted proposal
/// (`Propositions.dc.html`, 2a–2c).
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Step {
    List,
    /// How close — the `ac` question, starting at the agent's closeness.
    Closeness(u8),
    /// Where: a card link (`true`) or a connection.
    Destination { proximity: u8, card: bool },
    /// For a card link: its type, one of `KINDS`, and the diff shown.
    Kind { proximity: u8, kind: usize },
}

/// The screen: the proposals, the cursor, the step.
pub struct Screen {
    pub rows: Vec<Proposal>,
    pub cursor: usize,
    pub step: Step,
    /// The last thing said on the screen — what was written, declined.
    pub notice: String,
}

impl Screen {
    pub fn new(rows: Vec<Proposal>) -> Screen {
        Screen { rows, cursor: 0, step: Step::List, notice: String::new() }
    }

    pub fn current(&self) -> Option<&Proposal> {
        self.rows.get(self.cursor)
    }

    /// A proposal settled: out of the rows, the cursor stays in range.
    pub fn drop_current(&mut self) {
        if self.cursor < self.rows.len() {
            self.rows.remove(self.cursor);
        }
        self.cursor = self.cursor.min(self.rows.len().saturating_sub(1));
        self.step = Step::List;
    }

    /// The block's title and lines. `name` gives an artist's name from its
    /// slug, `grid` the catalog's closeness by kind, `today` the date.
    /// `audience(artist, anchor)` says whether the artist's card already
    /// links there as `audience`: accepting as a card link then promotes
    /// that line, and the screen says so before it is written.
    pub fn view(
        &self,
        name: &dyn Fn(&str) -> String,
        audience: &dyn Fn(&str, &str) -> bool,
        grid: &std::collections::HashMap<String, u8>,
        today: &str,
    ) -> (String, Vec<String>) {
        let mut lines = Vec::new();
        let Some(p) = self.current() else {
            return ("suggest".to_string(), vec!["(nothing waiting)".to_string(), String::new(), "esc close".to_string()]);
        };
        let pair = format!("{} → {}", name(&p.artist), name(&p.anchor));
        match self.step {
            Step::List => {
                let mut last = "";
                for (i, row) in self.rows.iter().enumerate() {
                    if row.artist != last {
                        if !last.is_empty() {
                            lines.push(String::new());
                        }
                        lines.push(name(&row.artist));
                        last = &row.artist;
                    }
                    let here = if i == self.cursor { "▸" } else { " " };
                    let today = if audience(&row.artist, &row.anchor) { " · audience today" } else { "" };
                    lines.push(format!("{here} → {}  {}  {}{today} — {}", name(&row.anchor), row.proximity, row.kind, row.reason));
                }
                lines.push(String::new());
                if !self.notice.is_empty() {
                    lines.push(self.notice.clone());
                }
                lines.push("j k move · ⏎ accept · x decline · r ask again · esc close".to_string());
                (format!("suggest — {} waiting", self.rows.len()), lines)
            }
            Step::Closeness(proximity) => {
                lines.push(format!("{pair} — how close?"));
                lines.push(format!("agent: {}", p.reason));
                lines.push(String::new());
                for level in (1..=5u8).rev() {
                    let meaning = crate::listen::closeness_meaning(level);
                    let mut kinds: Vec<&str> = grid.iter().filter(|(_, at)| **at == level).map(|(k, _)| k.as_str()).collect();
                    kinds.sort_unstable();
                    let kinds = if kinds.is_empty() { String::new() } else { format!("  ({})", kinds.join(", ")) };
                    let here = if level == proximity { "▸" } else { " " };
                    lines.push(format!("{here} {level}  {meaning}{kinds}"));
                }
                lines.push(String::new());
                lines.push("h l one step · 1–5 jump · ⏎ next: where · esc back to the list".to_string());
                ("suggest — how close".to_string(), lines)
            }
            Step::Destination { proximity, card } => {
                lines.push(format!("{pair} {proximity} — where?"));
                lines.push(String::new());
                let mark = |on: bool| if on { "▸" } else { " " };
                lines.push(format!(
                    "{} c  card link    in {}'s card · committed · can go out with Cp · moves the vector",
                    mark(card),
                    name(&p.artist)
                ));
                lines.push(format!("{} a  connection   in learned/ · private · never sent, never in the vectors", mark(!card)));
                lines.push(String::new());
                lines.push(format!("(agent leans: {})", if p.lean == "card" { "card link" } else { "connection" }));
                lines.push("c card link · a connection · j k ⏎ the same, by moving · esc back to how close".to_string());
                ("suggest — where".to_string(), lines)
            }
            Step::Kind { proximity, kind } => {
                let shown: Vec<String> = KINDS
                    .iter()
                    .enumerate()
                    .map(|(i, k)| if i == kind { format!("▸{k}") } else { format!(" {k}") })
                    .collect();
                lines.push(format!("{pair} {proximity} — type?  {}", shown.join("  ")));
                lines.push(String::new());
                lines.push(format!("cards/{}.toml", p.artist));
                if audience(&p.artist, &p.anchor) {
                    lines.push(format!("- {}", crate::edit::link_line(&p.anchor, AUDIENCE, None, "")));
                }
                lines.push(format!("+ {}", crate::edit::link_line(&p.anchor, KINDS[kind], written_proximity(grid, KINDS[kind], proximity), &p.reason)));
                lines.push(String::new());
                lines.push(link_summary(&name(&p.artist), &name(&p.anchor), KINDS[kind], proximity));
                lines.push(format!("suggested by the agent, {today}"));
                lines.push(String::new());
                lines.push("h l type · y write and commit · esc back to where".to_string());
                ("suggest — the card link".to_string(), lines)
            }
        }
    }
}
