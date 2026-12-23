//! The exact text view of the name records.

use std::fmt::Write as _;
use std::io::{self, Write};

use super::intern::{Interner, NameId};
use super::{Binding, Crate, NONE, PUBLIC, Target};
use crate::expand::order::{self, Order};

struct Access(u32);

impl std::fmt::Display for Access {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if self.0 == PUBLIC {
            f.write_str("public")
        } else {
            write!(f, "module:{}", self.0)
        }
    }
}

struct Parent(u32);

impl std::fmt::Display for Parent {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if self.0 == NONE {
            f.write_str("root")
        } else {
            write!(f, "{}", self.0)
        }
    }
}

/// Writes every record; the text is built in large chunks.
pub fn write_records(k: &Crate, out: &mut impl Write) -> io::Result<()> {
    let names = View {
        names: &k.names,
        ids: None,
        order: None,
    };
    write_records_filtered(k, out, |_| true, &names)
}

/// The numbers a view gives what the crate numbers.
pub struct View<'a> {
    /// The names to list.
    pub names: &'a Interner,
    /// The number among them of each of the crate's names, if they differ.
    pub ids: Option<&'a [u32]>,
    /// The numbers of the definitions, scopes and imports, if they differ
    /// from the crate's.
    pub order: Option<&'a Order>,
}

impl View<'_> {
    pub fn name(&self, name: NameId) -> u32 {
        self.ids.map_or(name.0, |ids| ids[name.0 as usize])
    }

    fn view(&self, kind: usize, id: u32) -> u32 {
        self.order.map_or(id, |order| order.view(kind, id))
    }

    /// Each of `items` in the view's order.
    fn list<'t, T>(&self, kind: usize, items: &'t [T]) -> impl Iterator<Item = &'t T> {
        (0..items.len()).map(move |at| {
            let own = self.order.map_or(at, |order| order.own(kind, at));
            &items[own]
        })
    }

    fn def(&self, id: u32) -> u32 {
        self.view(order::DEFS, id)
    }

    fn import(&self, id: u32) -> u32 {
        self.view(order::IMPORTS, id)
    }

    fn scope(&self, id: u32) -> u32 {
        self.view(order::SCOPES, id)
    }
}

/// Writes every record with the numbers of `view`, listing only the
/// bindings whose definitions `keep` accepts.
pub fn write_records_filtered(
    k: &Crate,
    out: &mut impl Write,
    keep: impl Fn(&super::Def) -> bool,
    view: &View<'_>,
) -> io::Result<()> {
    let mut buf = String::with_capacity(1 << 16);
    let flush = |buf: &mut String, out: &mut dyn Write| -> io::Result<()> {
        if buf.len() >= 1 << 16 {
            out.write_all(buf.as_bytes())?;
            buf.clear();
        }
        Ok(())
    };
    for id in 0..view.names.count() {
        let _ = writeln!(buf, "name {id} {:?}", view.names.get(NameId(id as u32)));
        flush(&mut buf, out)?;
    }
    for (id, m) in k.modules.iter().enumerate() {
        let _ = writeln!(
            buf,
            "module {id} name={} file={} scope={} parent={}",
            view.name(m.name),
            m.file,
            view.scope(m.scope),
            Parent(m.parent)
        );
        flush(&mut buf, out)?;
    }
    for (id, s) in view.list(order::SCOPES, &k.scopes).enumerate() {
        let _ = writeln!(
            buf,
            "scope {id} module={} barrier={} parent={}",
            s.module,
            s.barrier,
            Parent(view.scope(s.parent))
        );
        flush(&mut buf, out)?;
    }
    let shown = (k.library.hidden as usize).min(k.defs.len());
    for (id, d) in view.list(order::DEFS, &k.defs[..shown]).enumerate() {
        let _ = write!(
            buf,
            "def {id} {} {} name={} scope={} access={}",
            d.ns.name(),
            d.kind.name(),
            view.name(d.name),
            view.scope(d.scope),
            Access(d.access)
        );
        if d.file != NONE {
            let _ = write!(buf, " source={}:{}", d.file, d.node);
        }
        if d.members != NONE {
            let _ = write!(buf, " members={}", view.scope(d.members));
        }
        buf.push('\n');
        flush(&mut buf, out)?;
    }
    let mut scopes: Vec<(u32, u32)> = (k.scope_bindings.iter().enumerate())
        .filter(|(_, bindings)| bindings.0 != NONE)
        .map(|(scope, &(first, _))| (view.scope(scope as u32), first))
        .collect();
    scopes.sort_unstable();
    let mut bindings: Vec<&Binding> = Vec::new();
    for (_, first) in scopes {
        bindings.clear();
        let mut at = first;
        while at != NONE {
            let b = &k.bindings[at as usize];
            if keep(&k.defs[b.def as usize]) {
                bindings.push(b);
            }
            at = k.binding_next[at as usize];
        }
        if view.order.is_some() {
            // Items bind as they are defined, then imports as resolution
            // took them.
            bindings.sort_by_key(|b| match b.origin {
                super::Origin::Direct => (0, view.def(b.def)),
                _ => (1, 0),
            });
        }
        for b in &bindings {
            let _ = write!(
                buf,
                "binding scope={} {} name={} def={} ",
                view.scope(b.scope),
                b.ns.name(),
                view.name(b.name),
                view.def(b.def)
            );
            match b.origin {
                super::Origin::Direct => buf.push_str("Direct"),
                super::Origin::Import => {
                    let _ = write!(buf, "Import({})", view.import(b.import));
                }
                super::Origin::Glob => {
                    let _ = write!(buf, "Glob({})", view.import(b.import));
                }
            }
            let _ = writeln!(
                buf,
                " ambiguous={} access={}",
                b.ambiguous,
                Access(b.access)
            );
            flush(&mut buf, out)?;
        }
    }
    for r in &k.refs {
        let _ = write!(
            buf,
            "ref {}:{} scope={} {} ",
            r.file,
            r.node,
            view.scope(r.scope),
            r.ns.name()
        );
        let _ = match r.target {
            Target::Def(def) => writeln!(buf, "def={}", view.def(def)),
            Target::Associated(def) => writeln!(buf, "associated={}", view.def(def)),
            Target::SelfCtor(def) => writeln!(buf, "self-constructor={}", view.def(def)),
            Target::Pending(scope) => writeln!(buf, "pending-expansion={}", view.scope(scope)),
        };
        flush(&mut buf, out)?;
    }
    for e in &k.expansions {
        let scope = view.scope(e.scope);
        let _ = writeln!(buf, "expansion {}:{} scope={scope}", e.file, e.node);
        flush(&mut buf, out)?;
    }
    let _ = writeln!(
        buf,
        "eof files={} modules={} definitions={} references={}",
        k.files.len(),
        k.modules.len(),
        shown,
        k.refs.len()
    );
    out.write_all(buf.as_bytes())
}
