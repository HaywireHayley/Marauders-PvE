//! The minimal small map (levels-minimal/SPEC.md, section 3): the plan and what moves on it with nothing round it, the
//! distance, and the tasks under it as words.
use crate::game::{Game, Value};
use crate::maplook::{palette, Look};
use crate::mapui::{Maker, Part, Said, Words};

/// The window's side, and the scope's circle in it.
pub const SIDE: f32 = 240.0;
pub const CIRCLE: f32 = 118.0;
const OTHERS: usize = 3;

pub struct Mini {
    shade: Part,
    edge: Option<Part>,
    mark: Part,
    far: Words,
    title: Words,
    step: Words,
    others: Vec<Words>,
    lines: f32,
    /// Frames left in which to measure a step just said.
    measure: u8,
    /// Where the last word ends, in the map's own units.
    pub end: f32,
}

/// The other tasks' lines: what to do and how far along, at most three, the last saying how many are left out.
pub fn others(said: &Said) -> Vec<String> {
    let all: Vec<String> = said
        .jobs
        .iter()
        .filter(|j| !j.followed && j.near)
        .map(|j| if j.count.contains('/') { format!("{}  {}", j.summary, j.count) } else { j.summary.clone() })
        .collect();
    if all.len() <= OTHERS {
        return all;
    }
    let left = all.len() - (OTHERS - 1);
    all.into_iter().take(OTHERS - 1).chain([format!("and {left} more")]).collect()
}

/// How far down the list's last line ends: `top` under the distance, the step's lines and the others.
pub fn end(top: f32, followed: bool, lines: f32, others: usize) -> f32 {
    let step = top + if followed { 24.0 } else { 0.0 } + 20.0 * lines;
    step + if others > 0 { 4.0 + 22.0 * others as f32 } else { 0.0 }
}

impl Mini {
    /// The tint, which lies under the plan.
    pub(crate) fn under<'e>(make: &Maker<'_, 'e>, on: crate::game::Obj<'e>) -> Option<Part> {
        let shade = make.art(on, "mini_shade", (16.0, 34.0, SIDE, SIDE))?;
        shade.show(make.game, false);
        Some(shade)
    }

    /// The edge and the words, over the plan.
    pub(crate) fn build<'e>(make: &Maker<'_, 'e>, on: crate::game::Obj<'e>, shade: Part) -> Option<Mini> {
        let game = make.game;
        let c = palette(make.look);
        // the chart's ink is for paper, and there is none under these words
        let (ink, goal, rim) = match make.look {
            Look::Hull => (c.text, c.goal, 0x0f0b0a),
            Look::Chart => (0xefe6cb, 0xff6a50, 0x17110b),
            Look::Scope => (c.text, c.goal, 0x06100c),
        };
        let words = |size: i64, face: &str, rgb: u32, at: (f32, f32, f32, f32)| {
            let words = make.words(on, size, face, rgb, at)?;
            words.outline(game, rim);
            words.cut(game);
            Some(words)
        };
        let edge = make.art(on, "mini_edge", (16.0, 34.0, SIDE, SIDE));
        if let Some(edge) = &edge {
            edge.show(game, false);
        }
        let mark = make.art(on, "task_on", (18.0, 315.0, 14.0, 14.0))?;
        mark.show(game, false);
        let step = words(12, "Medium", ink, (36.0, 334.0, 300.0, 20.0))?;
        step.wrap(game);
        Some(Mini {
            shade,
            edge,
            mark,
            far: words(20, "Bold", goal, (18.0, 278.0, 300.0, 30.0))?,
            title: words(14, "Bold", ink, (36.0, 310.0, 300.0, 22.0))?,
            step,
            others: (0..OTHERS).map(|_| words(12, "Medium", ink, (36.0, 360.0, 420.0, 20.0))).collect::<Option<_>>()?,
            lines: 1.0,
            measure: 0,
            end: 282.0,
        })
    }

    pub fn window(&self, game: &Game, show: bool) {
        self.shade.show(game, show);
        if let Some(edge) = &self.edge {
            edge.show(game, show);
        }
        if !show {
            self.mark.show(game, false);
        }
    }

    pub fn say(&mut self, game: &Game, said: Option<&Said>) {
        let Some(said) = said else {
            for words in [&mut self.far, &mut self.title, &mut self.step].into_iter().chain(&mut self.others) {
                words.say(game, "");
            }
            self.mark.show(game, false);
            return;
        };
        self.far.say(game, &said.far);
        let top = if said.far.is_empty() { 282.0 } else { 310.0 };
        let followed = said.jobs.iter().find(|j| j.followed);
        self.mark.show(game, followed.is_some());
        self.mark.place(game, (18.0, top + 5.0, 14.0, 14.0));
        let title = followed.map_or(String::new(), |j| if j.count.contains('/') { format!("{}  {}", j.title, j.count) } else { j.title.clone() });
        self.title.say(game, &title);
        self.title.part.place(game, (36.0, top, 300.0, 22.0));
        let under = top + if followed.is_some() { 24.0 } else { 0.0 };
        // measured in the frames after it is said, when the game has laid it out
        if self.step.say(game, &said.now) {
            self.measure = 2;
        } else if self.measure > 0 {
            self.measure -= 1;
            if let Some(text) = game.resolve(self.step.part.widget) {
                if let Ok(Value::Vec2(_, tall)) = game.call(text, "GetDesiredSize", &[]) {
                    self.lines = if tall > 24.0 { 2.0 } else { 1.0 };
                }
            }
        }
        let lines = if said.now.is_empty() { 0.0 } else { self.lines };
        self.step.part.place(game, (36.0, under, 300.0, 20.0 * lines));
        let rest = others(said);
        let from = end(top, followed.is_some(), lines, 0) + 4.0;
        for (k, words) in self.others.iter_mut().enumerate() {
            words.say(game, rest.get(k).map_or("", String::as_str));
            words.part.place(game, (36.0, from + 22.0 * k as f32, 420.0, 20.0));
        }
        self.end = end(top, followed.is_some(), lines, rest.len());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mapui::Job;

    #[test]
    fn the_others_are_three_lines_at_most_and_the_end_follows_them() {
        let job = |summary: &str, near| Job { summary: summary.into(), count: "0/5".into(), near, ..Job::default() };
        let mut said = Said { jobs: (0..5).map(|i| job(&format!("Task {i}"), true)).chain([job("Far", false)]).collect(), ..Said::default() };
        assert_eq!(others(&said), ["Task 0  0/5", "Task 1  0/5", "and 3 more"]);
        said.jobs.truncate(1);
        said.jobs[0].followed = true;
        assert!(others(&said).is_empty());
        // the spec's fullest: two lines of step and three others
        assert_eq!(end(310.0, true, 2.0, 3), 444.0);
    }
}
