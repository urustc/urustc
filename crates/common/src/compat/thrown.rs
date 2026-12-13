//! Out-of-band transport of translated C++ exception objects.
//!
//! A C++ exception object leaves its throw site outside the normal return
//! path, so a fallible C++ function still returns its value in registers. The
//! error type carried by a translated Result is therefore a zero-sized marker,
//! and the thrown object (the family's kind enum) rests in a per-thread slot
//! from the throw to its catch (`into_kind`) or to the marker's destruction.
//! A slot is reached only by throw, catch, Drop and Debug, never on success.
//! At most one exception of a type is in flight on a thread. A handler that
//! can raise a second one while it still holds the first takes the first kind
//! out of the slot before that call and throws it again afterwards.

use std::cell::Cell;
use std::fmt;

pub type Slot<K> = Cell<Option<K>>;

/// Selects the slot in which a thrown `K` rests. A plain family implements it
/// on its own marker. A family generic in a stream error `E` implements it on
/// every concrete `E` in use, because a thread-local cannot be generic.
pub trait Parks<K>: Sized {
    fn slot<R>(visit: impl FnOnce(&Slot<K>) -> R) -> R;
}

/// The throw: the object comes to rest in the empty slot of its type.
#[cold]
#[inline(never)]
pub fn park<P: Parks<K>, K>(kind: K) {
    let previous = P::slot(|slot| slot.replace(Some(kind)));
    assert!(
        previous.is_none(),
        "one {} is in flight",
        std::any::type_name::<K>()
    );
}

/// The catch: the handler receives the thrown object and the slot is empty.
#[cold]
#[inline(never)]
pub fn take<P: Parks<K>, K>() -> K {
    match P::slot(Cell::take) {
        Some(kind) => kind,
        None => panic!("no {} is in flight", std::any::type_name::<K>()),
    }
}

/// An uncaught marker ends here; the object is destroyed outside the slot
/// access because its own members may be markers of other families.
#[cold]
#[inline(never)]
pub fn release<P: Parks<K>, K>() {
    drop(P::slot(Cell::take));
}

/// Formats the resting object exactly as the kind formats itself.
pub fn debug<P: Parks<K>, K: fmt::Debug>(formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
    let kind = P::slot(Cell::take);
    let result = match &kind {
        Some(kind) => kind.fmt(formatter),
        None => formatter.write_str("<caught>"),
    };
    P::slot(|slot| slot.set(kind));
    result
}

/// Implements `Parks<$kind>` for `$owner` with a const-initialized slot.
#[doc(hidden)]
#[macro_export]
macro_rules! thrown_slot {
    ($owner:ty => $kind:ty) => {
        impl $crate::compat::thrown::Parks<$kind> for $owner {
            #[cold]
            fn slot<R>(visit: impl FnOnce(&$crate::compat::thrown::Slot<$kind>) -> R) -> R {
                ::std::thread_local! {
                    static SLOT: $crate::compat::thrown::Slot<$kind> =
                        const { ::std::cell::Cell::new(None) };
                }
                SLOT.with(visit)
            }
        }
    };
}

/// Declares one exception family: the kind enum that is the thrown object, and
/// the zero-sized marker that Result carries. The marker has one constructor
/// per variant, named as the variant, so a throw site reads as it would for a
/// plain enum; `into_kind` is the catch and `throw` raises a caught kind again.
/// The raw-pointer PhantomData keeps a marker on the thread that owns its slot.
///
/// `enum Marker<E: Slots> as Kind` declares a family generic in a stream error.
/// `Slots` becomes a trait satisfied by every `E` that parks `Kind<E>`; each
/// concrete `E` supplies its slot with `thrown_slot!(E => Kind<E>)`. A trailing
/// `+ Inner` bound is required of `E` by the kind's own members.
#[doc(hidden)]
#[macro_export]
macro_rules! thrown_exception {
    (
        #[derive(Debug)]
        $visibility:vis enum $marker:ident as $kind:ident {
            $($variant:ident($payload:ty)),+ $(,)?
        }
    ) => {
        $crate::thrown_exception! {
            @kind [#[derive(Debug)]]
            $visibility enum $marker as $kind { $($variant($payload)),+ }
        }
        impl ::std::fmt::Debug for $marker {
            fn fmt(&self, formatter: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
                $crate::compat::thrown::debug::<Self, $kind>(formatter)
            }
        }
    };
    (
        $visibility:vis enum $marker:ident as $kind:ident {
            $($variant:ident($payload:ty)),+ $(,)?
        }
    ) => {
        $crate::thrown_exception! {
            @kind []
            $visibility enum $marker as $kind { $($variant($payload)),+ }
        }
    };
    (
        @kind [$(#[$attribute:meta])*]
        $visibility:vis enum $marker:ident as $kind:ident {
            $($variant:ident($payload:ty)),+
        }
    ) => {
        $(#[$attribute])*
        $visibility enum $kind {
            $($variant($payload)),+
        }
        $visibility struct $marker(::std::marker::PhantomData<*const ()>);
        $crate::thrown_slot!($marker => $kind);
        #[allow(non_snake_case)]
        impl $marker {
            $(
                #[cold]
                pub fn $variant(error: $payload) -> Self {
                    Self::throw($kind::$variant(error))
                }
            )+
            #[cold]
            pub fn throw(kind: $kind) -> Self {
                $crate::compat::thrown::park::<Self, $kind>(kind);
                Self(::std::marker::PhantomData)
            }
            #[cold]
            pub fn into_kind(self) -> $kind {
                ::std::mem::forget(self);
                $crate::compat::thrown::take::<Self, $kind>()
            }
        }
        impl Drop for $marker {
            #[cold]
            fn drop(&mut self) {
                $crate::compat::thrown::release::<Self, $kind>();
            }
        }
    };
    (
        #[derive(Debug)]
        $visibility:vis enum $marker:ident<$parameter:ident: $slots:ident $(+ $inner:path)?>
            as $kind:ident {
            $($variant:ident($payload:ty)),+ $(,)?
        }
    ) => {
        #[derive(Debug)]
        $visibility enum $kind<$parameter $(: $inner)?> {
            $($variant($payload)),+
        }
        $visibility trait $slots:
            $($inner +)? $crate::compat::thrown::Parks<$kind<Self>> {}
        impl<$parameter> $slots for $parameter
        where
            $parameter: $($inner +)? $crate::compat::thrown::Parks<$kind<$parameter>>,
        {
        }
        $visibility struct $marker<$parameter: $slots>(::std::marker::PhantomData<*const $parameter>);
        #[allow(non_snake_case)]
        impl<$parameter: $slots> $marker<$parameter> {
            $(
                #[cold]
                pub fn $variant(error: $payload) -> Self {
                    Self::throw($kind::$variant(error))
                }
            )+
            #[cold]
            pub fn throw(kind: $kind<$parameter>) -> Self {
                $crate::compat::thrown::park::<$parameter, $kind<$parameter>>(kind);
                Self(::std::marker::PhantomData)
            }
            #[cold]
            pub fn into_kind(self) -> $kind<$parameter> {
                ::std::mem::forget(self);
                $crate::compat::thrown::take::<$parameter, $kind<$parameter>>()
            }
        }
        impl<$parameter: $slots> Drop for $marker<$parameter> {
            #[cold]
            fn drop(&mut self) {
                $crate::compat::thrown::release::<$parameter, $kind<$parameter>>();
            }
        }
        impl<$parameter: $slots + ::std::fmt::Debug> ::std::fmt::Debug for $marker<$parameter> {
            fn fmt(&self, formatter: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
                $crate::compat::thrown::debug::<$parameter, $kind<$parameter>>(formatter)
            }
        }
    };
}
