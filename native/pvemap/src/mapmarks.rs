//! What the map marks besides the floor: where your crew stands, where your kills fell and where you dropped
//! something.

use std::time::{Duration, Instant};

use crate::game::{Game, Handle, Obj, Value};
use crate::widgets;

pub type Spot = (f32, f32, f32);

/// Your crew are the bots on your own team (crew.lua puts them there).
const BOT: &str = "/Script/RaidGame.RaidBot";
/// The crew is looked for this often; where each stands is read every frame.
const LOOK: Duration = Duration::from_secs(2);
/// Your kill list is read this often.
const STATS: Duration = Duration::from_millis(500);
/// A death counts as yours if your kill list grew within this long of it.
const KILL_WINDOW: Duration = Duration::from_secs(3);
const DEATHS: usize = 16;
const KILLS: usize = 40;
const DROPS: usize = 20;

#[derive(Default)]
pub struct Marks {
    crew: Vec<Handle>,
    looked: Option<Instant>,
    deaths: Vec<(Spot, Instant)>,
    pub kills: Vec<Spot>,
    pub drops: Vec<Spot>,
    /// How many kills your list held.
    killed: Option<i64>,
    counted: Option<Instant>,
}

fn keep<T>(list: &mut Vec<T>, cap: usize, new: T) {
    list.push(new);
    if list.len() > cap {
        list.remove(0);
    }
}

pub fn location(game: &Game, of: Obj<'_>) -> Option<Spot> {
    match game.call(of, "K2_GetActorLocation", &[]) {
        Ok(Value::Vec3(x, y, z)) => Some((x, y, z)),
        _ => None,
    }
}

impl Marks {
    /// Someone died; if it was by your hand, your kill list will say so.
    pub fn death(&mut self, at: Spot, now: Instant) {
        keep(&mut self.deaths, DEATHS, (at, now));
    }

    pub fn dropped(&mut self, at: Spot) {
        keep(&mut self.drops, DROPS, at);
    }

    /// Your kill list holds `killed` now: the newest recent deaths are yours.
    fn counted(&mut self, killed: i64, now: Instant) {
        let mut grew = killed - self.killed.replace(killed).unwrap_or(killed);
        while grew > 0 {
            let Some((at, died)) = self.deaths.pop() else { break };
            if now.saturating_duration_since(died) <= KILL_WINDOW {
                keep(&mut self.kills, KILLS, at);
                grew -= 1;
            }
        }
    }

    pub fn tick(&mut self, game: &Game, mine: Obj<'_>, crew: bool, now: Instant) {
        if !crew {
            self.crew.clear();
            self.looked = None;
        } else if !self.looked.is_some_and(|at| now < at + LOOK) {
            self.looked = Some(now);
            self.crew = mates(game, mine);
        }
        if !self.counted.is_some_and(|at| now < at + STATS) {
            self.counted = Some(now);
            if let Some(killed) = kills(game, mine) {
                self.counted(killed, now);
            }
        }
    }

    /// Where your living crew stands.
    pub fn crew(&self, game: &Game) -> Vec<Spot> {
        let alive = |b: &Obj<'_>| !matches!(game.get(*b, "Health"), Ok(Value::Float(h)) if h <= 0.0);
        self.crew.iter().filter_map(|h| game.resolve(*h)).filter(alive).filter_map(|b| location(game, b)).collect()
    }
}

fn mates(game: &Game, mine: Obj<'_>) -> Vec<Handle> {
    let team = |of: Obj<'_>, path: &str| match game.get(of, path) {
        Ok(Value::Int(team)) => Some(team),
        _ => None,
    };
    let Some(yours) = widgets::object(game, mine, "PlayerState").and_then(|s| team(s, "TeamNumber")) else { return Vec::new() };
    let (Some(statics), Some(class)) = (game.find("/Script/Engine.Default__GameplayStatics"), game.find(BOT)) else { return Vec::new() };
    // the engine's own list of the bots, far shorter a walk than every object
    let args = [Value::Obj(mine), Value::Obj(class)];
    let rows = game.list(statics, "GetAllActorsOfClass", &args, &[""]).unwrap_or_default();
    let bots = rows.into_iter().flatten().filter_map(|path| game.find(&path));
    bots.filter(|b| team(*b, "Controller.TeamNumber") == Some(yours)).filter_map(|b| game.keep(b)).collect()
}

/// The kills in your end-of-raid list.
fn kills(game: &Game, mine: Obj<'_>) -> Option<i64> {
    let state = widgets::object(game, mine, "PlayerState")?;
    let rows = game.list(state, "InMatchStats", &[], &["StatName", "StatAmmount"]).ok()?;
    let amount = |row: &Vec<String>| match row.as_slice() {
        [name, amount] if name.starts_with("K_") => amount.parse::<i64>().ok(),
        _ => None,
    };
    Some(rows.iter().filter_map(amount).sum())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_death_is_your_kill_only_if_your_list_grows_soon_after() {
        let start = Instant::now();
        let mut marks = Marks::default();
        marks.counted(4, start);
        marks.death((1.0, 0.0, 0.0), start);
        marks.death((2.0, 0.0, 0.0), start + Duration::from_secs(1));
        marks.counted(5, start + Duration::from_secs(2));
        assert_eq!(marks.kills, [(2.0, 0.0, 0.0)]);
        marks.counted(6, start + Duration::from_secs(9));
        assert_eq!(marks.kills, [(2.0, 0.0, 0.0)], "too long ago");
    }
}
