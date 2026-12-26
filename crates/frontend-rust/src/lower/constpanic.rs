//! What the panic of a constant's evaluation says, for its fault: the
//! message is in the argument of the function that starts the panic
//! ([`crate::metadata::import`]'s `starts_panic`), a text behind one or
//! more references or the `fmt::Arguments` that `core` made of a text
//! alone. (Another message is formatted, which no constant may do.)

use super::Lower;
use super::consteval::{Eval, Stop, Value};
use super::data::{Target, Write};
use crate::types::discr::panicked;
use crate::types::ty::{self, TyId, TyKind};

impl Lower<'_> {
    /// The fault of a call that starts a panic with argument list `args`
    /// in evaluation `e`.
    #[cold]
    #[inline(never)]
    pub(super) fn panic_fault(&self, e: &Eval, args: u32) -> Stop {
        let message = self.arg_list(args).first().and_then(|&arg| {
            let ty = self.b.values[e.frame.values + arg as usize].ty;
            self.panic_text(ty, e.vals.get(arg)?)
        });
        Stop::Fault(panicked(message.as_deref()))
    }

    /// The text of `value`, of type `t`.
    fn panic_text(&self, t: TyId, value: &Value) -> Option<String> {
        let types = &self.typed.types;
        match types.kind(t) {
            TyKind::Reference { referent, .. } if referent == ty::STR => {
                let text = value.iter().find(|w| w.offset == 0)?;
                let word = self.word_size();
                let len = value.iter().find(|w| w.offset == word)?;
                self.text_at(text, len.bits as u64)
            }
            TyKind::Reference { referent, .. } => {
                let (target, addend) = value.iter().find(|w| w.offset == 0)?.target()?;
                let Target::Object(whole, _) = &self.data.targets[target as usize] else {
                    return None;
                };
                let size = self.typed.layouts.get(referent).size;
                let inner = whole.part(addend, size)?;
                self.panic_text(referent, &inner)
            }
            // The text's address, and twice its length and one more in
            // place of the address of arguments (`Arguments::from_str`).
            TyKind::Adt { def, .. }
                if self.k.imported.role_of(crate::metadata::LANG_ROLE, def)
                    == Some("format_arguments") =>
            {
                let field = |at| {
                    let offset = self.typed.layouts.offset(t, at);
                    value.iter().find(|w| w.offset == offset)
                };
                let tagged = field(1).filter(|w| w.bytes != 0 && w.bits & 1 == 1)?;
                self.text_at(field(0)?, tagged.bits as u64 >> 1)
            }
            _ => None,
        }
    }

    /// The `len` bytes that `pointer` addresses.
    fn text_at(&self, pointer: &Write, len: u64) -> Option<String> {
        if len == 0 {
            return Some(String::new());
        }
        let (target, addend) = pointer.target()?;
        let Target::Text(bytes) = &self.data.targets[target as usize] else {
            return None;
        };
        let at = |offset: u64| usize::try_from(offset).ok();
        let bytes = bytes.get(at(addend)?..at(addend.checked_add(len)?)?)?;
        Some(String::from_utf8_lossy(bytes).into_owned())
    }
}
