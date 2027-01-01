//! The mouse on the full view of the map: a cursor while it is open, and the map carried by a held button. The
//! camera holds still meanwhile, and walking goes on. The map lies under the game's own widgets, so that menus cover
//! it, and the game's HUD has a border over the whole screen that would take every click: it lets them through while
//! the map has the mouse. (Without that no button of the map ever pressed, and no drag began.)

use crate::game::{Game, Handle, Obj, Value};
use crate::mapui::Ui;
use crate::widgets;

const LIBRARY: &str = "/Script/UMG.Default__WidgetBlueprintLibrary";

#[derive(Default)]
pub struct Mouse {
    /// Whose mouse the map has taken.
    taken: Option<Handle>,
    /// Where it was, while the button was held.
    held: Option<(f32, f32)>,
    /// The HUD's borders made to let clicks through.
    freed: Vec<Handle>,
}

/// The HUD's border over the screen is stepped out of the pointer's way.
fn free(game: &Game) -> Vec<Handle> {
    let borders = game.all_of("HUD_Main_Widget_C").into_iter().filter_map(|hud| match game.get(hud, "Border_PlayerHud") {
        Ok(Value::Obj(border)) => Some(border),
        _ => None,
    });
    let in_the_way = borders.filter(|b| game.call(*b, "GetVisibility", &[]) == Ok(Value::Int(widgets::VISIBLE)));
    in_the_way
        .filter_map(|border| {
            widgets::visibility(game, border, widgets::SELF_HIT_TEST_INVISIBLE);
            game.keep(border)
        })
        .collect()
}

impl Mouse {
    /// Takes the mouse for the map, unless a menu of the game's already has it.
    pub fn take(&mut self, game: &Game, mine: Obj<'_>, ui: &Ui) {
        if self.taken.is_some() || game.get(mine, "bShowMouseCursor") == Ok(Value::Bool(true)) {
            return;
        }
        let Some(catcher) = ui.catcher.and_then(|c| game.resolve(c)) else { return };
        widgets::visibility(game, catcher, widgets::VISIBLE);
        self.freed = free(game);
        let _ = game.set(mine, "bShowMouseCursor", Value::Bool(true));
        let _ = game.call(mine, "SetIgnoreLookInput", &[Value::Bool(true)]);
        if let Some(library) = game.find(LIBRARY) {
            // not locked to the window, and the cursor stays while the button is down
            let args = [Value::Obj(mine), Value::Obj(catcher), Value::Int(0), Value::Bool(false)];
            if let Err(e) = game.call(library, "SetInputMode_GameAndUIEx", &args) {
                game.log(&format!("pve-map: the mouse's input mode: {e:?}"));
            }
        }
        self.taken = game.keep(mine);
    }

    /// Gives it back, if the map has it.
    pub fn give_back(&mut self, game: &Game, ui: Option<&Ui>) {
        let Some(taken) = self.taken.take() else { return };
        self.held = None;
        for border in self.freed.drain(..).filter_map(|b| game.resolve(b)) {
            widgets::visibility(game, border, widgets::VISIBLE);
        }
        if let Some(catcher) = ui.and_then(|u| u.catcher).and_then(|c| game.resolve(c)) {
            widgets::visibility(game, catcher, widgets::COLLAPSED);
        }
        let Some(mine) = game.resolve(taken) else { return };
        let _ = game.set(mine, "bShowMouseCursor", Value::Bool(false));
        let _ = game.call(mine, "SetIgnoreLookInput", &[Value::Bool(false)]);
        if let Some(library) = game.find(LIBRARY) {
            let _ = game.call(library, "SetInputMode_GameOnly", &[Value::Obj(mine)]);
        }
    }

    /// Where the pointer is on the screen, in the map's units, and whether the button is down; nothing while the
    /// mouse is not the map's.
    pub fn poll(&mut self, game: &Game, ui: &Ui) -> (Option<(f32, f32)>, bool) {
        let Some(mine) = self.taken.and_then(|t| game.resolve(t)) else { return (None, false) };
        let down = ui.catcher.and_then(|c| game.resolve(c)).is_some_and(|c| game.call(c, "IsPressed", &[]) == Ok(Value::Bool(true)));
        let at = game.find("/Script/UMG.Default__WidgetLayoutLibrary").and_then(|layout| {
            match game.call(layout, "GetMousePositionOnViewport", &[Value::Obj(mine)]) {
                Ok(Value::Vec2(x, y)) => Some((x, y)),
                _ => None,
            }
        });
        (at, down)
    }

    /// How far the held button was dragged since the last frame; `held` where it is while it drags.
    pub fn drag(&mut self, held: Option<(f32, f32)>) -> (f32, f32) {
        let by = match (self.held, held) {
            (Some(was), Some(is)) => (is.0 - was.0, is.1 - was.1),
            _ => (0.0, 0.0),
        };
        self.held = held;
        by
    }
}
