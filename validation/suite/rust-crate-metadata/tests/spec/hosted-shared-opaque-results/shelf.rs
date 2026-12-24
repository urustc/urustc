//! A shelf whose functions with opaque results are not generic. This
//! library calls them itself, and its generic methods do in a client.

pub struct Shelf {
    pub places: [Option<u32>; 4],
}

impl Shelf {
    pub fn items(&self) -> impl Iterator<Item = u32> + '_ {
        self.places.iter().filter_map(|place| *place)
    }

    pub fn total(&self) -> u32 {
        self.items().sum::<u32>() + first(self).map_or(0, |(place, _)| place)
    }

    pub fn count(&self, mut keep: impl FnMut(&u32) -> bool) -> usize {
        self.items().filter(|item| keep(item)).count()
    }

    pub fn use_first<T>(&self, mut take: impl FnMut(u32, String) -> T) -> Option<T> {
        first(self).map(|(place, describe)| take(place, describe("item")))
    }
}

/// The first item's place, and what describes the item.
fn first(shelf: &Shelf) -> Option<(u32, impl Fn(&str) -> String)> {
    let place = shelf.places.iter().position(Option::is_some)?;
    let item = shelf.places[place]?;
    Some((place as u32, move |name: &str| format!("{name} {item}")))
}
