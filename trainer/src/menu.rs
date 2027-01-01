//! The menu as a thing of its own: its pages, where one is in them, and what a key asks. Nothing of Windows or of the
//! game here.

use crate::config::{Kept, SLOTS};
use crate::data;
use crate::game::{Cmd, Toggle, WEATHERS};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Key {
    Up,
    Down,
    Left,
    Right,
    Enter,
    Back,
}

enum Act {
    Open(usize),
    Do(Cmd),
    Switch(Toggle),
    /// One of several: left and right choose, Enter asks.
    Pick(Vec<(String, Cmd)>, usize),
    /// The line of numbers.
    Line,
    Save(usize),
    Recall(usize),
}

struct Item {
    label: String,
    act: Act,
}

struct Page {
    title: String,
    items: Vec<Item>,
}

pub struct Menu {
    pages: Vec<Page>,
    /// The pages open one on another, each with the item chosen.
    at: Vec<(usize, usize)>,
    pub kept: Kept,
    pub line: bool,
}

/// What a key asked beyond moving.
#[derive(Clone, Debug, PartialEq)]
pub enum Asked {
    Nothing,
    Close,
    Cmd(Cmd),
    Say(String),
}

#[derive(Clone, Debug, PartialEq, Default)]
pub struct Row {
    pub label: String,
    pub right: String,
    pub chosen: bool,
    /// What it switches is on.
    pub lit: bool,
}

#[derive(Clone, Debug, PartialEq, Default)]
pub struct View {
    pub title: String,
    pub count: String,
    pub rows: Vec<Row>,
}

/// How many items are seen at once, and how far left and right go in a page.
pub const ROWS: usize = 14;
const LEAP: usize = 10;

pub fn label(t: Toggle) -> &'static str {
    match t {
        Toggle::God => "Invincible",
        Toggle::NeverWanted => "Jamais recherché",
        Toggle::Ignored => "Ignoré de tous",
        Toggle::Invisible => "Invisible",
        Toggle::NoRagdoll => "Ne tombe jamais",
        Toggle::Stamina => "Endurance sans fin",
        Toggle::Ammo => "Chargeur sans fin",
        Toggle::Fly => "Vol libre (à travers les murs)",
        Toggle::VehicleGod => "Véhicule indestructible",
        Toggle::ClockStopped => "Heure arrêtée",
    }
}

fn item(label: impl Into<String>, act: Act) -> Item {
    Item { label: label.into(), act }
}

impl Menu {
    pub fn new(kept: Kept, line: bool) -> Menu {
        let mut pages = vec![Page { title: "Menu de test".into(), items: vec![] }];
        let mut add = |title: &str, items: Vec<Item>| {
            pages.push(Page { title: title.into(), items });
            pages.len() - 1
        };
        let switch = |t: Toggle| item(label(t), Act::Switch(t));
        let pick = |name: &str, of: Vec<(String, Cmd)>| item(name, Act::Pick(of, 0));

        let player = add("Joueur", vec![
            switch(Toggle::God),
            item("Soigner et protéger", Act::Do(Cmd::Cheat(2))),
            switch(Toggle::NeverWanted),
            pick("Étoiles", (0..=5).map(|n| (n.to_string(), Cmd::Wanted(n))).collect()),
            switch(Toggle::Ignored),
            switch(Toggle::Fly),
            switch(Toggle::Stamina),
            switch(Toggle::Ammo),
            switch(Toggle::NoRagdoll),
            switch(Toggle::Invisible),
        ]);
        let vehicle = add("Véhicule", vec![
            switch(Toggle::VehicleGod),
            item("Réparer", Act::Do(Cmd::Repair)),
            item("Remettre droit", Act::Do(Cmd::Upright)),
            item("Laver", Act::Do(Cmd::Wash)),
            pick("Lancer à", [100, 200, 300].iter().map(|k| (format!("{k} km/h"), Cmd::Push(*k as f32 / 3.6))).collect()),
            item("Arrêter net", Act::Do(Cmd::Push(0.0))),
        ]);
        let groups: Vec<Item> = data::VEHICLES
            .iter()
            .map(|(title, list)| {
                let of = list.iter().map(|(_, name, key)| item(*name, Act::Do(Cmd::Spawn(*key)))).collect();
                item(*title, Act::Open(add(title, of)))
            })
            .collect();
        let spawn = add("Faire apparaître", groups);
        let places = add("Départs de missions", data::PLACES.iter().map(|(name, at)| item(*name, Act::Do(Cmd::GoTo(*at)))).collect());
        let mine = (0..SLOTS)
            .flat_map(|i| [item(format!("Aller à la position {}", i + 1), Act::Recall(i)), item(format!("Garder ici en position {}", i + 1), Act::Save(i))])
            .collect();
        let mine = add("Mes positions", mine);
        let go = add("Téléportation", vec![
            item("Au repère de la carte", Act::Do(Cmd::ToWaypoint)),
            item("Départs de missions", Act::Open(places)),
            item("Mes positions", Act::Open(mine)),
            pick("Avancer de", [5, 10, 25, 50, 100].iter().map(|m| (format!("{m} m"), Cmd::Forward(*m as f32))).collect()),
        ]);
        let hours = [(6, 0, "aube"), (9, 0, "matin"), (12, 0, "midi"), (16, 0, "après-midi"), (19, 30, "coucher"), (23, 30, "nuit"), (3, 0, "nuit")];
        let sky = add("Heure et météo", vec![
            pick("Heure", hours.iter().map(|(h, m, name)| (format!("{h:02}:{m:02} {name}"), Cmd::Time(*h, *m))).collect()),
            pick("Décaler de", [1, 6, -1].iter().map(|h| (format!("{h:+} h"), Cmd::Hours(*h))).collect()),
            switch(Toggle::ClockStopped),
            pick("Météo", WEATHERS.iter().map(|(name, fr)| ((*fr).to_string(), Cmd::Weather(name))).collect()),
            item("Figer la météo actuelle", Act::Do(Cmd::WeatherFreeze)),
            item("Laisser la météo changer", Act::Do(Cmd::WeatherFree)),
        ]);
        let tests = add("Tests", vec![
            item("Ligne de chiffres", Act::Line),
            item("Noter un repère dans le journal", Act::Do(Cmd::Mark)),
            pick("Vitesse du jeu", [100, 75, 50, 25].iter().map(|p| (format!("{p} %"), Cmd::Speed(*p as f32 / 100.0))).collect()),
        ]);
        pages[0].items = vec![
            item("Joueur", Act::Open(player)),
            item("Véhicule", Act::Open(vehicle)),
            item("Faire apparaître un véhicule", Act::Open(spawn)),
            item("Téléportation", Act::Open(go)),
            item("Heure et météo", Act::Open(sky)),
            item("Tests", Act::Open(tests)),
            item("Tout remettre à zéro", Act::Do(Cmd::AllOff)),
        ];
        Menu { pages, at: vec![(0, 0)], kept, line }
    }

    pub fn press(&mut self, key: Key, on: impl Fn(Toggle) -> bool) -> Asked {
        let (page, chosen) = *self.at.last().expect("the first page stays");
        let count = self.pages[page].items.len();
        let act = &mut self.pages[page].items[chosen].act;
        let mut to = |n: usize| self.at.last_mut().expect("as above").1 = n;
        match key {
            Key::Up => to((chosen + count - 1) % count),
            Key::Down => to((chosen + 1) % count),
            Key::Left | Key::Right => match act {
                Act::Pick(of, at) => *at = (*at + if key == Key::Left { of.len() - 1 } else { 1 }) % of.len(),
                _ if key == Key::Left => to(chosen.saturating_sub(LEAP)),
                _ => to((chosen + LEAP).min(count - 1)),
            },
            Key::Back => {
                if self.at.len() == 1 {
                    return Asked::Close;
                }
                self.at.pop();
            }
            Key::Enter => match act {
                Act::Open(next) => {
                    let next = *next;
                    self.at.push((next, 0));
                }
                Act::Do(cmd) => return Asked::Cmd(*cmd),
                Act::Switch(t) => return Asked::Cmd(Cmd::Switch(*t, !on(*t))),
                Act::Pick(of, at) => return Asked::Cmd(of[*at].1),
                Act::Line => self.line = !self.line,
                Act::Save(i) => return Asked::Cmd(Cmd::Save(*i)),
                Act::Recall(i) => {
                    return match self.kept[*i] {
                        Some(at) => Asked::Cmd(Cmd::GoTo(at)),
                        None => Asked::Say(format!("rien n'est gardé en position {}", *i + 1)),
                    }
                }
            },
        }
        Asked::Nothing
    }

    pub fn view(&self, on: impl Fn(Toggle) -> bool) -> View {
        let (page, chosen) = *self.at.last().expect("the first page stays");
        let Page { title, items } = &self.pages[page];
        let from = chosen.saturating_sub(ROWS / 2).min(items.len().saturating_sub(ROWS));
        let switched = |lit: bool| (if lit { "OUI" } else { "NON" }.to_string(), lit);
        let rows = items.iter().enumerate().skip(from).take(ROWS).map(|(i, item)| {
            let (right, lit) = match &item.act {
                Act::Open(_) => (">".into(), false),
                Act::Do(_) | Act::Save(_) => (String::new(), false),
                Act::Switch(t) => switched(on(*t)),
                Act::Line => switched(self.line),
                Act::Pick(of, at) => (format!("< {} >", of[*at].0), false),
                Act::Recall(i) => (self.kept[*i].map_or("vide".into(), |p| format!("{:.0}, {:.0}", p[0], p[1])), false),
            };
            Row { label: item.label.clone(), right, chosen: i == chosen, lit }
        });
        View { title: title.clone(), count: format!("{}/{}", chosen + 1, items.len()), rows: rows.collect() }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Key::*;

    fn none(_: Toggle) -> bool {
        false
    }

    fn menu() -> Menu {
        Menu::new(Kept::default(), false)
    }

    #[test]
    fn every_page_is_reached_and_none_is_empty() {
        let m = menu();
        let mut reached = vec![false; m.pages.len()];
        reached[0] = true;
        for p in &m.pages {
            assert!(!p.items.is_empty(), "{}", p.title);
            for i in &p.items {
                match &i.act {
                    Act::Open(n) => assert!(!std::mem::replace(&mut reached[*n], true), "{} twice", i.label),
                    Act::Pick(of, _) => assert!(of.len() > 1),
                    _ => {}
                }
            }
        }
        assert!(reached.iter().all(|r| *r));
        // Every switch there is has its item.
        for t in crate::game::TOGGLES {
            let n = m.pages.iter().flat_map(|p| &p.items).filter(|i| matches!(i.act, Act::Switch(s) if s == t)).count();
            assert_eq!(n, 1, "{t:?}");
        }
    }

    #[test]
    fn keys_move_choose_and_leave() {
        let mut m = menu();
        assert_eq!(m.press(Up, none), Asked::Nothing);
        assert_eq!(m.press(Enter, none), Asked::Cmd(Cmd::AllOff));
        m.press(Down, none);
        m.press(Enter, none);
        assert_eq!(m.view(none).title, "Joueur");
        assert_eq!(m.press(Enter, none), Asked::Cmd(Cmd::Switch(Toggle::God, true)));
        assert_eq!(m.press(Enter, |_| true), Asked::Cmd(Cmd::Switch(Toggle::God, false)));
        assert!(m.view(|t| t == Toggle::God).rows[0].lit);
        for _ in 0..3 {
            m.press(Down, none);
        }
        assert_eq!(m.view(none).rows[3].right, "< 0 >");
        m.press(Left, none);
        assert_eq!(m.press(Enter, none), Asked::Cmd(Cmd::Wanted(5)));
        assert_eq!(m.press(Back, none), Asked::Nothing);
        assert_eq!(m.view(none).title, "Menu de test");
        assert_eq!(m.press(Back, none), Asked::Close);
    }

    #[test]
    fn a_long_page_is_seen_a_part_at_a_time_with_the_chosen_in_it() {
        let mut m = menu();
        let places = m.pages.iter().position(|p| p.title == "Départs de missions").unwrap();
        m.at.push((places, 0));
        let count = data::PLACES.len();
        for i in 0..count {
            let v = m.view(none);
            assert_eq!((v.rows.len(), v.count.as_str()), (ROWS, format!("{}/{count}", i + 1).as_str()));
            assert_eq!(v.rows.iter().filter(|r| r.chosen).map(|r| r.label.as_str()).collect::<Vec<_>>(), [data::PLACES[i].0]);
            m.press(Down, none);
        }
        assert_eq!(m.view(none).count, format!("1/{count}"));
        m.press(Right, none);
        assert_eq!(m.view(none).count, format!("11/{count}"));
        m.press(Left, none);
        m.press(Left, none);
        assert_eq!(m.view(none).count, format!("1/{count}"));
    }

    #[test]
    fn a_place_not_kept_is_said_and_one_kept_is_gone_to() {
        let mut m = menu();
        let mine = m.pages.iter().position(|p| p.title == "Mes positions").unwrap();
        m.at.push((mine, 0));
        assert!(matches!(m.press(Enter, none), Asked::Say(_)));
        m.kept[0] = Some([1.0, 2.0, 3.0]);
        assert_eq!(m.press(Enter, none), Asked::Cmd(Cmd::GoTo([1.0, 2.0, 3.0])));
        m.press(Down, none);
        assert_eq!(m.press(Enter, none), Asked::Cmd(Cmd::Save(0)));
    }
}
