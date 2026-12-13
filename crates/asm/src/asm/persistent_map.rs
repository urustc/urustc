//! Translation of dev/src/asm/persistent_map.h.
use crate::compat::{
    byte_string::{ByteString, StringError},
    shared::InplaceShared,
};
use std::cmp::Ordering;

type Link<Value> = Option<InplaceShared<Node<Value>>>;
type Key = InplaceShared<ByteString>;

struct Node<Value> {
    // Fields drop in reverse declaration order in C++; place owning fields in
    // that same destruction order here.
    right: Link<Value>,
    left: Link<Value>,
    value: Value,
    key: Key,
    height: u32,
}

impl<Value> Node<Value> {
    fn new(key: Key, value: Value, left: Link<Value>, right: Link<Value>) -> Self {
        let height = 1 + left
            .as_ref()
            .map_or(0, |node| node.height)
            .max(right.as_ref().map_or(0, |node| node.height));
        Self {
            key,
            value,
            left,
            right,
            height,
        }
    }
}

pub(super) struct PersistentMap<Value> {
    root_: Link<Value>,
}

impl<Value: Clone> Clone for PersistentMap<Value> {
    fn clone(&self) -> Self {
        Self {
            root_: self.root_.clone(),
        }
    }
}

impl<Value> Default for PersistentMap<Value> {
    fn default() -> Self {
        Self { root_: None }
    }
}

impl<Value: Clone + Default> PersistentMap<Value> {
    fn node(
        key: Key,
        value: Value,
        left: Link<Value>,
        right: Link<Value>,
    ) -> Result<Link<Value>, StringError> {
        Ok(Some(InplaceShared::try_new_with(|| {
            Ok::<_, StringError>(Node::new(key, value, left, right))
        })?))
    }

    fn height(value: &Link<Value>) -> i32 {
        value.as_ref().map_or(0, |node| node.height as i32)
    }

    fn balance(value: &Node<Value>) -> i32 {
        Self::height(&value.left) - Self::height(&value.right)
    }

    fn left(value: &Node<Value>) -> Result<Link<Value>, StringError> {
        let root = value.right.as_ref().unwrap();
        Self::node(
            root.key.clone(),
            root.value.clone(),
            Self::node(
                value.key.clone(),
                value.value.clone(),
                value.left.clone(),
                root.left.clone(),
            )?,
            root.right.clone(),
        )
    }

    fn right(value: &Node<Value>) -> Result<Link<Value>, StringError> {
        let root = value.left.as_ref().unwrap();
        Self::node(
            root.key.clone(),
            root.value.clone(),
            root.left.clone(),
            Self::node(
                value.key.clone(),
                value.value.clone(),
                root.right.clone(),
                value.right.clone(),
            )?,
        )
    }

    fn balanced(mut value: Link<Value>) -> Result<Link<Value>, StringError> {
        let current = value.as_ref().unwrap();
        if Self::balance(current) > 1 {
            if Self::balance(current.left.as_ref().unwrap()) < 0 {
                value = Self::node(
                    current.key.clone(),
                    current.value.clone(),
                    Self::left(current.left.as_ref().unwrap())?,
                    current.right.clone(),
                )?;
            }
            return Self::right(value.as_ref().unwrap());
        }
        if Self::balance(current) < -1 {
            if Self::balance(current.right.as_ref().unwrap()) > 0 {
                value = Self::node(
                    current.key.clone(),
                    current.value.clone(),
                    current.left.clone(),
                    Self::right(current.right.as_ref().unwrap())?,
                )?;
            }
            return Self::left(value.as_ref().unwrap());
        }
        Ok(value)
    }

    fn insert(root: &Link<Value>, key: &Key, value: &Value) -> Result<Link<Value>, StringError> {
        let Some(root) = root else {
            return Self::node(key.clone(), value.clone(), None, None);
        };
        let order = key.as_bytes().cmp(root.key.as_bytes());
        if order == Ordering::Equal {
            return Self::node(
                root.key.clone(),
                value.clone(),
                root.left.clone(),
                root.right.clone(),
            );
        }
        Self::balanced(Self::node(
            root.key.clone(),
            root.value.clone(),
            if order == Ordering::Less {
                Self::insert(&root.left, key, value)?
            } else {
                root.left.clone()
            },
            if order == Ordering::Greater {
                Self::insert(&root.right, key, value)?
            } else {
                root.right.clone()
            },
        )?)
    }

    fn remove(root: &Link<Value>, key: &[u8]) -> Result<Link<Value>, StringError> {
        let Some(root) = root else {
            return Ok(None);
        };
        let order = key.cmp(root.key.as_bytes());
        if order != Ordering::Equal {
            return Self::balanced(Self::node(
                root.key.clone(),
                root.value.clone(),
                if order == Ordering::Less {
                    Self::remove(&root.left, key)?
                } else {
                    root.left.clone()
                },
                if order == Ordering::Greater {
                    Self::remove(&root.right, key)?
                } else {
                    root.right.clone()
                },
            )?);
        }
        if root.left.is_none() {
            return Ok(root.right.clone());
        }
        if root.right.is_none() {
            return Ok(root.left.clone());
        }
        let mut successor = root.right.clone().unwrap();
        while let Some(left) = &successor.left {
            successor = left.clone();
        }
        Self::balanced(Self::node(
            successor.key.clone(),
            successor.value.clone(),
            root.left.clone(),
            Self::remove(&root.right, successor.key.as_bytes())?,
        )?)
    }

    pub(super) fn lookup(&self, key: &[u8]) -> Option<&Value> {
        let mut current = self.root_.as_deref();
        while let Some(node) = current {
            let order = key.cmp(node.key.as_bytes());
            if order == Ordering::Equal {
                return Some(&node.value);
            }
            current = if order == Ordering::Less {
                node.left.as_deref()
            } else {
                node.right.as_deref()
            };
        }
        None
    }

    pub(super) fn find(&self, key: &[u8]) -> Value {
        self.lookup(key).cloned().unwrap_or_default()
    }

    pub(super) fn set(&mut self, key: &[u8], value: &Value) -> Result<(), StringError> {
        let key = InplaceShared::try_new_with(|| ByteString::from_bytes(key))?;
        self.root_ = Self::insert(&self.root_, &key, value)?;
        Ok(())
    }
    pub(super) fn erase(&mut self, key: &[u8]) -> Result<bool, StringError> {
        if self.lookup(key).is_none() {
            return Ok(false);
        }
        self.root_ = Self::remove(&self.root_, key)?;
        Ok(true)
    }
}
