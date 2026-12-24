//! Records that several threads read while each adds its own.

use crate::compat::nullable_owned::NullableOwned;
use crate::compat::owned::Owned;
use crate::compat::{BadAlloc, vector};
use std::iter::Chain;
use std::ops::{Index, IndexMut, Range};
use std::slice::Iter;
use std::sync::Arc;

/// A program's records of one kind: a vector, except while several threads
/// work on the program. Then the records there were lie in one vector that
/// all their copies of the program read, and each copy holds what was added
/// since.
///
/// A place of the vector costs what it costs in a `Vec`: only one that is
/// not there leads to the shared records.
pub struct Table<T> {
    own: Vec<T>,
    shared: Option<Box<Layers<T>>>,
}

/// All records of a table in their order.
pub type Records<'a, T> = Chain<Iter<'a, T>, Iter<'a, T>>;

struct Layers<T> {
    below: Arc<Vec<T>>,
    added: Vec<T>,
    /// Records that stand for shared ones here. Only the table that shared
    /// them may have some.
    replaced: Vec<(usize, T)>,
    owner: bool,
}

impl<T: Copy> Default for Table<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T> From<Vec<T>> for Table<T> {
    fn from(own: Vec<T>) -> Self {
        Self { own, shared: None }
    }
}

impl<T: Copy> Table<T> {
    pub const fn new() -> Self {
        Self {
            own: Vec::new(),
            shared: None,
        }
    }

    #[inline]
    pub fn len(&self) -> usize {
        match &self.shared {
            None => self.own.len(),
            Some(layers) => layers.below.len() + layers.added.len(),
        }
    }

    #[inline]
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    #[inline]
    pub fn get(&self, at: usize) -> Option<&T> {
        match self.own.get(at) {
            None if self.shared.is_some() => self.layer(at),
            found => found,
        }
    }

    #[inline]
    pub fn iter(&self) -> Records<'_, T> {
        match &self.shared {
            None => self.own.iter().chain([].iter()),
            Some(layers) => {
                assert!(layers.replaced.is_empty());
                layers.below.iter().chain(layers.added.iter())
            }
        }
    }

    /// The index of a record this table gave out.
    #[inline]
    pub fn place_of(&self, record: &T) -> usize {
        let place = match &self.shared {
            None => self.own.element_offset(record),
            Some(layers) => (layers.below.element_offset(record)).or_else(|| {
                let place = layers.added.element_offset(record);
                let replaced =
                    |(at, other): &(usize, T)| std::ptr::eq(other, record).then_some(*at);
                (place.map(|place| layers.below.len() + place))
                    .or_else(|| layers.replaced.iter().find_map(replaced))
            }),
        };
        place.expect("a record of the table")
    }

    /// Whether there is room for a record, if only for later ones.
    pub fn has_storage(&self) -> bool {
        self.own.capacity() != 0
            || (self.shared.as_ref())
                .is_some_and(|layers| layers.below.capacity() != 0 || layers.added.capacity() != 0)
    }

    /// The records' vector, which there is while no thread shares them.
    #[inline]
    pub fn as_vec(&self) -> &Vec<T> {
        assert!(self.shared.is_none(), "the vector of a shared table");
        &self.own
    }

    #[inline]
    pub fn as_mut_vec(&mut self) -> &mut Vec<T> {
        assert!(self.shared.is_none(), "the vector of a shared table");
        &mut self.own
    }

    /// Adds a record at the end.
    #[inline]
    pub fn add(&mut self, record: T) -> Result<(), BadAlloc> {
        let end = match &mut self.shared {
            None => &mut self.own,
            Some(layers) => &mut layers.added,
        };
        vector::push(end, record)
    }

    pub fn push(&mut self, record: T) {
        self.add(record).expect("memory for a record");
    }

    #[cold]
    #[inline(never)]
    fn layer(&self, at: usize) -> Option<&T> {
        let layers = self.shared.as_ref()?;
        if let Some((_, record)) = layers.replaced.iter().find(|&&(place, _)| place == at) {
            return Some(record);
        }
        match layers.below.get(at) {
            None => layers.added.get(at - layers.below.len()),
            found => found,
        }
    }

    #[cold]
    #[inline(never)]
    fn layer_mut(&mut self, at: usize) -> &mut T {
        let layers = self.shared.as_mut().expect("a record of the table");
        let Some(&record) = layers.below.get(at) else {
            return &mut layers.added[at - layers.below.len()];
        };
        assert!(layers.owner, "a change of a record that threads share");
        let known = layers.replaced.iter().position(|&(place, _)| place == at);
        let known = known.unwrap_or_else(|| {
            layers.replaced.push((at, record));
            layers.replaced.len() - 1
        });
        &mut layers.replaced[known].1
    }

    #[cold]
    #[inline(never)]
    fn layer_range(&self, range: Range<usize>) -> &[T] {
        let layers = self.shared.as_ref().expect("records of the table");
        assert!(layers.replaced.is_empty());
        let below = layers.below.len();
        // Records that belong together were added together.
        if range.end <= below {
            &layers.below[range]
        } else {
            &layers.added[range.start - below..range.end - below]
        }
    }

    /// Lets other tables read the records there are from now on.
    pub(super) fn share(&mut self) {
        assert!(self.shared.is_none());
        self.shared = Some(Box::new(Layers {
            below: Arc::new(std::mem::take(&mut self.own)),
            added: Vec::new(),
            replaced: Vec::new(),
            owner: true,
        }));
    }

    /// Another table over the shared records, without added ones.
    pub(super) fn over(&self) -> Self {
        let layers = self.shared.as_ref().expect("a shared table");
        Self {
            own: Vec::new(),
            shared: Some(Box::new(Layers {
                below: Arc::clone(&layers.below),
                added: Vec::new(),
                replaced: Vec::new(),
                owner: false,
            })),
        }
    }

    /// One vector again, once no other table reads the shared records.
    pub(super) fn settle(&mut self) {
        let Some(layers) = self.shared.take() else {
            return;
        };
        let below = Arc::try_unwrap(layers.below);
        self.own = below.unwrap_or_else(|_| panic!("a copy of the program is left"));
        for (at, record) in layers.replaced {
            self.own[at] = record;
        }
        self.own.extend(layers.added);
    }

    /// What was added since the records were shared.
    pub(super) fn added(&self) -> &[T] {
        self.shared.as_ref().map_or(&[], |layers| &layers.added)
    }

    /// Forgets all but the first `count` added records.
    pub(super) fn keep_added(&mut self, count: usize) {
        if let Some(layers) = &mut self.shared {
            layers.added.truncate(count);
        }
    }

    /// Whether shared records have others in their place here.
    pub(super) fn replaces(&self) -> bool {
        (self.shared.as_ref()).is_some_and(|layers| !layers.replaced.is_empty())
    }
}

impl<T: Copy> Index<usize> for Table<T> {
    type Output = T;

    #[inline]
    fn index(&self, at: usize) -> &T {
        match self.own.get(at) {
            Some(record) => record,
            None => self.layer(at).expect("a record of the table"),
        }
    }
}

impl<T: Copy> IndexMut<usize> for Table<T> {
    #[inline]
    fn index_mut(&mut self, at: usize) -> &mut T {
        // The place is looked up twice only where the first look fails.
        if at < self.own.len() {
            &mut self.own[at]
        } else {
            self.layer_mut(at)
        }
    }
}

impl<T: Copy> Index<Range<usize>> for Table<T> {
    type Output = [T];

    #[inline]
    fn index(&self, range: Range<usize>) -> &[T] {
        if self.shared.is_none() {
            &self.own[range]
        } else {
            self.layer_range(range)
        }
    }
}

impl<'a, T: Copy> IntoIterator for &'a Table<T> {
    type Item = &'a T;
    type IntoIter = Records<'a, T>;

    #[inline]
    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

/// An optional part of a program, which all its copies read while several
/// threads work on the program. Nothing changes it then.
pub struct Part<T> {
    own: NullableOwned<T>,
    shared: Option<Arc<NullableOwned<T>>>,
}

impl<T> Default for Part<T> {
    fn default() -> Self {
        Self {
            own: NullableOwned::default(),
            shared: None,
        }
    }
}

impl<T> Part<T> {
    #[inline]
    pub fn get(&self) -> Option<&T> {
        match &self.shared {
            None => self.own.get(),
            Some(shared) => shared.get(),
        }
    }

    #[inline]
    pub fn is_null(&self) -> bool {
        self.get().is_none()
    }

    #[inline]
    pub fn get_mut(&mut self) -> Option<&mut T> {
        assert!(self.shared.is_none(), "a change of a shared part");
        self.own.get_mut()
    }

    pub fn reset(&mut self, part: Option<Owned<T>>) {
        assert!(self.shared.is_none(), "a change of a shared part");
        self.own.reset(part);
    }

    pub(super) fn share(&mut self) {
        if !self.own.is_null() {
            self.shared = Some(Arc::new(std::mem::take(&mut self.own)));
        }
    }

    pub(super) fn over(&self) -> Self {
        Self {
            own: NullableOwned::default(),
            shared: self.shared.clone(),
        }
    }

    pub(super) fn settle(&mut self) {
        if let Some(shared) = self.shared.take() {
            let own = Arc::try_unwrap(shared);
            self.own = own.unwrap_or_else(|_| panic!("a copy of the program is left"));
        }
    }
}
