//! The journey as a timeline: what has played, what plays, what comes next
//! — the axis the listening screen shows, one row per track (0033, slice
//! 1). Rows are numbered along the axis: the past first, then the current
//! track if there is one, then the queue.
//!
//! The rules that used to be computed by hand in the terminal live here:
//! where a gesture lands ([0020](../../docs/decisions/0020-the-target-of-a-gesture.md)),
//! what may be moved or removed, what jumping to a row does.
//!
//! Its fields are public while the slices of 0033 move; they close once
//! every caller goes through the frontier.
use crate::engine::Stop;
use std::collections::VecDeque;

#[derive(Default, Clone)]
pub struct Timeline {
    pub past: Vec<Stop>,
    pub current: Option<Stop>,
    pub queue: VecDeque<Stop>,
}

/// Why a row could not be moved or removed.
#[derive(Debug, PartialEq)]
pub enum Refused {
    /// The past is a story, the current track is nailed: only what is up
    /// next can be moved or removed.
    NotQueued,
    /// Moving past either end of the queue.
    AtEnd,
}

impl Timeline {
    pub fn from_parts(past: Vec<Stop>, current: Option<Stop>, queue: impl IntoIterator<Item = Stop>) -> Timeline {
        Timeline { past, current, queue: queue.into_iter().collect() }
    }

    /// Every row, in order.
    pub fn axis(&self) -> impl Iterator<Item = &Stop> {
        self.past.iter().chain(self.current.iter()).chain(self.queue.iter())
    }

    pub fn len(&self) -> usize {
        self.past.len() + usize::from(self.current.is_some()) + self.queue.len()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// The row of the current track — where the past ends, whether or not
    /// something plays.
    pub fn now(&self) -> usize {
        self.past.len()
    }

    /// The row of the first queued track.
    pub fn first_queued(&self) -> usize {
        self.past.len() + usize::from(self.current.is_some())
    }

    /// The queue's position of a row, when the row is queued.
    pub fn queued(&self, row: usize) -> Option<usize> {
        let first = self.first_queued();
        (row >= first && row - first < self.queue.len()).then(|| row - first)
    }

    pub fn at(&self, row: usize) -> Option<&Stop> {
        self.axis().nth(row)
    }

    /// What a gesture acts on (0020): the highlighted row if there is one,
    /// otherwise what is playing.
    pub fn target(&self, highlighted: Option<usize>) -> Option<&Stop> {
        highlighted.and_then(|row| self.at(row)).or(self.current.as_ref())
    }

    /// Does a gesture aimed at `highlighted` land on what is playing?
    pub fn aims_at_playing(&self, highlighted: Option<usize>) -> bool {
        self.current.is_some() && highlighted.map_or(true, |row| row == self.now())
    }

    /// Swap a queued row with its neighbour, `step` rows away. Returns the
    /// row it moved to.
    pub fn move_queued(&mut self, row: usize, step: isize) -> Result<usize, Refused> {
        let from = self.queued(row).ok_or(Refused::NotQueued)?;
        let to = from as isize + step;
        if to < 0 || to as usize >= self.queue.len() {
            return Err(Refused::AtEnd);
        }
        self.queue.swap(from, to as usize);
        Ok(self.first_queued() + to as usize)
    }

    /// Take a queued row out. When it opened a branch, the next row takes
    /// the branch's name, so the playlist still says where it starts.
    pub fn remove_queued(&mut self, row: usize) -> Result<Stop, Refused> {
        let at = self.queued(row).ok_or(Refused::NotQueued)?;
        let stop = self.queue.remove(at).ok_or(Refused::NotQueued)?;
        if let Some(head) = &stop.head {
            if let Some(next) = self.queue.get_mut(at) {
                if next.head.is_none() {
                    next.head = Some(head.clone());
                }
            }
        }
        Ok(stop)
    }

    /// Jump to a row. Ahead, what preceded it in the queue goes to the past
    /// — we jump *to* a track, we do not pull it out of order — after the
    /// current track. Back in the past, it is going back in time, as
    /// "previous" pressed again and again: the row plays in its place, and
    /// what came after it, the current track included, returns to the head
    /// of the queue (Joel, 2026-11-29 — the row used to be taken out of
    /// the past and replayed after the current track). Returns the track
    /// to play; `None` on the current row or past the end, and nothing
    /// moves.
    pub fn jump_to(&mut self, row: usize) -> Option<Stop> {
        if row == self.now() && self.current.is_some() {
            return None;
        }
        if row < self.past.len() {
            let mut later: Vec<Stop> = self.past.drain(row + 1..).collect();
            let stop = self.past.pop()?;
            later.extend(self.current.take());
            for stop in later.into_iter().rev() {
                self.queue.push_front(stop);
            }
            return Some(stop);
        }
        let ahead = self.queued(row)?;
        // what played goes first, then what is skipped: the past stays in
        // the order things went by (the terminal used to put the current
        // track after the skipped ones)
        if let Some(current) = self.current.take() {
            self.past.push(current);
        }
        for _ in 0..ahead {
            if let Some(skipped) = self.queue.pop_front() {
                self.past.push(skipped);
            }
        }
        self.queue.pop_front()
    }

    /// Clamp a highlighted row to the axis once it shrank.
    pub fn clamp(&self, highlighted: Option<usize>) -> Option<usize> {
        let len = self.len();
        highlighted.and_then(|row| (len > 0).then(|| row.min(len - 1)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::{Head, Source};

    fn stop(title: &str) -> Stop {
        Stop {
            slug: "a".into(),
            artist: "A".into(),
            title: title.into(),
            source: Source::Top,
            head: None,
            encore: false,
            uri: None,
        }
    }

    fn titles(timeline: &Timeline) -> Vec<&str> {
        timeline.axis().map(|s| s.title.as_str()).collect()
    }

    /// past p1 p2 · now n · queue q1 q2 q3 — rows 0..=5, `n` at row 2.
    fn journey() -> Timeline {
        Timeline::from_parts(vec![stop("p1"), stop("p2")], Some(stop("n")), vec![stop("q1"), stop("q2"), stop("q3")])
    }

    #[test]
    fn rows_run_past_now_queue() {
        let t = journey();
        assert_eq!(t.len(), 6);
        assert_eq!(t.now(), 2);
        assert_eq!(t.first_queued(), 3);
        assert_eq!(t.queued(3), Some(0));
        assert_eq!(t.queued(2), None);
        assert_eq!(t.queued(6), None);
        assert_eq!(t.at(4).unwrap().title, "q2");
    }

    /// 0020: the highlighted row, otherwise what plays.
    #[test]
    fn the_target_is_the_highlight_else_what_plays() {
        let t = journey();
        assert_eq!(t.target(Some(0)).unwrap().title, "p1");
        assert_eq!(t.target(None).unwrap().title, "n");
        assert_eq!(t.target(Some(99)).unwrap().title, "n", "a stale highlight falls back on what plays");
        assert!(t.aims_at_playing(None));
        assert!(t.aims_at_playing(Some(2)));
        assert!(!t.aims_at_playing(Some(3)));
    }

    #[test]
    fn only_the_queue_moves() {
        let mut t = journey();
        assert_eq!(t.move_queued(3, 1), Ok(4));
        assert_eq!(titles(&t), ["p1", "p2", "n", "q2", "q1", "q3"]);
        assert_eq!(t.move_queued(1, 1), Err(Refused::NotQueued));
        assert_eq!(t.move_queued(2, 1), Err(Refused::NotQueued));
        assert_eq!(t.move_queued(5, 1), Err(Refused::AtEnd));
        assert_eq!(t.move_queued(3, -1), Err(Refused::AtEnd));
    }

    /// Removing the head of a branch hands its name to the next row.
    #[test]
    fn a_removed_head_passes_its_name_on() {
        let mut t = journey();
        t.queue[0].head = Some(Head { label: "branch".into(), reason: crate::reason::Reason::Universe });
        assert_eq!(t.remove_queued(3).unwrap().title, "q1");
        assert_eq!(t.queue[0].title, "q2");
        assert_eq!(t.queue[0].head.as_ref().unwrap().label, "branch");
        assert!(matches!(t.remove_queued(0), Err(Refused::NotQueued)));
    }

    #[test]
    fn jumping_ahead_moves_what_is_skipped_to_the_past() {
        let mut t = journey();
        assert_eq!(t.jump_to(5).unwrap().title, "q3");
        assert_eq!(titles(&t), ["p1", "p2", "n", "q1", "q2"]);
        assert!(t.current.is_none() && t.queue.is_empty());
    }

    /// Back in the past is back in time: what came after the row, the
    /// current track included, returns to the head of the queue.
    #[test]
    fn jumping_back_goes_back_in_time() {
        let mut t = journey();
        assert_eq!(t.jump_to(0).unwrap().title, "p1");
        assert!(t.past.is_empty() && t.current.is_none());
        assert_eq!(titles(&t), ["p2", "n", "q1", "q2", "q3"]);
        assert_eq!(t.queue[0].title, "p2", "p2 comes back first, then what was playing");
        assert_eq!(t.queue[1].title, "n");
        let mut t = journey();
        assert_eq!(t.jump_to(1).unwrap().title, "p2");
        assert_eq!(t.past.len(), 1);
        assert_eq!(t.queue[0].title, "n");
    }

    #[test]
    fn jumping_to_what_plays_does_nothing() {
        let mut t = journey();
        assert!(t.jump_to(2).is_none());
        assert!(t.jump_to(6).is_none());
        assert_eq!(t.len(), 6);
    }

    #[test]
    fn a_highlight_is_clamped_to_the_axis() {
        let t = journey();
        assert_eq!(t.clamp(Some(9)), Some(5));
        assert_eq!(t.clamp(None), None);
        assert_eq!(Timeline::default().clamp(Some(0)), None);
    }
}
