use super::relay;
use crate::menu::{Item, Order};
use ksni::blocking::{Handle, TrayMethods};
use ksni::menu::{CheckmarkItem, MenuItem, StandardItem, Submenu};
use std::sync::mpsc::Sender;

const ROWS_KEPT_READY: usize = 20;

pub struct Critter {
    items: Vec<Item>,
    keeps_length: bool,
    icon: ksni::Icon,
    orders: Sender<Order>,
}

pub struct Tray {
    handle: Option<Handle<Critter>>,
    orders: Sender<Order>,
}

impl Tray {
    pub fn new(orders: Sender<Order>) -> Tray {
        Tray { handle: None, orders }
    }

    pub fn update(&mut self, items: Vec<Item>, pixels: Vec<u32>, side: usize) {
        let icon = ksni::Icon {
            width: side as i32,
            height: side as i32,
            data: pixels
                .iter()
                .flat_map(|p| {
                    let [r, g, b, a] = p.to_le_bytes();
                    [a, r, g, b]
                })
                .collect(),
        };
        if let Some(h) = &self.handle {
            h.update(|t| {
                t.items = items;
                t.icon = icon;
            });
            return;
        }
        let critter =
            Critter { items, keeps_length: relay::desktop("GNOME"), icon, orders: self.orders.clone() };
        match critter.assume_sni_available(true).spawn() {
            Ok(h) => self.handle = Some(h),
            Err(e) => eprintln!("pitterpat: no tray here ({e}), use the pitterpat command instead"),
        }
    }
}

impl ksni::Tray for Critter {
    const MENU_ON_ACTIVATE: bool = true;

    fn id(&self) -> String {
        "pitterpat".into()
    }

    fn title(&self) -> String {
        "Pitterpat".into()
    }

    fn icon_pixmap(&self) -> Vec<ksni::Icon> {
        vec![self.icon.clone()]
    }

    fn menu(&self) -> Vec<MenuItem<Self>> {
        render(&self.items, self.keeps_length)
    }
}

fn render(items: &[Item], keeps_length: bool) -> Vec<MenuItem<Critter>> {
    let mut rows: Vec<_> = items.iter().map(|item| row(item, keeps_length, true)).collect();
    if let Some(last) = items.last()
        && keeps_length
        && length_depends_on_the_animal(items)
    {
        rows.extend((rows.len()..ROWS_KEPT_READY).map(|_| row(last, keeps_length, false)));
    }
    rows
}

fn length_depends_on_the_animal(items: &[Item]) -> bool {
    match items {
        [Item::Act(_, Order::Perform(_)), ..] => true,
        [Item::Pick(_, _, Order::Wear(a)), Item::Pick(_, _, Order::Wear(b)), ..] => a.coat != b.coat,
        _ => false,
    }
}

fn row(item: &Item, keeps_length: bool, visible: bool) -> MenuItem<Critter> {
    match item {
        Item::Line => MenuItem::Separator,
        Item::Group(label, items) => Submenu {
            label: label.clone(),
            submenu: render(items, keeps_length),
            visible,
            ..Default::default()
        }
        .into(),
        Item::Pick(label, checked, order) | Item::Tick(label, checked, order) => {
            let order = *order;
            CheckmarkItem {
                label: label.clone(),
                checked: *checked,
                visible,
                activate: Box::new(move |t: &mut Critter, _| {
                    let _ = t.orders.send(order);
                }),
                ..Default::default()
            }
            .into()
        }
        Item::Act(label, order) => {
            let order = *order;
            StandardItem {
                label: label.clone(),
                visible,
                activate: Box::new(move |t: &mut Critter, _| {
                    let _ = t.orders.send(order);
                }),
                ..Default::default()
            }
            .into()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::menu::build;
    use crate::news::Update;
    use crate::settings::Settings;
    use pitterpat_core::animals::Species;
    use pitterpat_core::look::Look;

    fn menu_for(species: Species) -> Vec<Item> {
        let look = Look { species, ..Look::default() };
        build(&Settings { look, ..Settings::default() }, Update::None)
    }

    fn lengths(rows: &[MenuItem<Critter>], only_visible: bool) -> Vec<usize> {
        let shown = |row: &&MenuItem<Critter>| match row {
            MenuItem::Standard(i) => i.visible,
            MenuItem::Checkmark(i) => i.visible,
            _ => true,
        };
        let mut all = vec![rows.iter().filter(|r| !only_visible || shown(r)).count()];
        for row in rows {
            if let MenuItem::Submenu(group) = row {
                all.extend(lengths(&group.submenu, only_visible));
            }
        }
        all
    }

    #[test]
    fn another_animal_never_changes_the_length_of_a_menu_that_stays_open() {
        let first = lengths(&render(&menu_for(Species::ALL[0]), true), false);
        for species in Species::ALL {
            assert_eq!(lengths(&render(&menu_for(species), true), false), first, "{}", species.id());
        }
    }

    #[test]
    fn rows_kept_ready_are_hidden() {
        for species in Species::ALL {
            let menu = menu_for(species);
            assert_eq!(lengths(&render(&menu, true), true), lengths(&render(&menu, false), false));
        }
    }
}
