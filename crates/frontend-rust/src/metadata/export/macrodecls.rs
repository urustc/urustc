//! The exported macros' section: their rules, the modules' bindings of
//! them and the declarations deprecated in effect.

use super::{Lowered, Published, Refused};
use crate::metadata::wire::Writer;
use crate::metadata::{ROOT, macros};
use crate::names::{Crate, FxMap, NONE};
use crate::syntax::{ItemKind, Kind, NodeId};

impl Published {
    /// Writes the exported macros, the modules' macro bindings and the
    /// declarations deprecated in effect (version 17).
    pub(super) fn macros(
        &self,
        k: &Crate,
        lowered: &Lowered<'_>,
        w: &mut Writer,
    ) -> Result<(), Refused> {
        let mut decls = self
            .macros
            .iter()
            .map(|&def| Ok((def, lowered.expansion.exported_macro(k, def)?)))
            .collect::<Result<Vec<_>, Refused>>()?;
        // A client's macro units follow this order, which is the
        // reference's (audit 183, `student.tests/pa31/audit183/decl`
        // `m10c*`, `/tmp/a183/ord2`): exported `macro_rules!` by name,
        // then `macro` items by their module's path and name; macros bound
        // to a builtin expansion, which the reference gives no unit, last.
        let module_path = |def: u32| {
            let mut path = Vec::new();
            let mut m = k.scopes[k.defs[def as usize].scope as usize].module;
            while m != 0 && m != NONE {
                path.push(k.name(k.modules[m as usize].name));
                m = k.modules[m as usize].parent;
            }
            path.reverse();
            path
        };
        let is_decl = |def: u32| {
            let d = &k.defs[def as usize];
            let ast = &k.files[d.file as usize].ast;
            matches!(ast.node(NodeId::from_index(d.node)).kind, Kind::Item(id) if matches!(ast.item(id).kind, ItemKind::MacroDef { .. }))
        };
        decls.sort_by_cached_key(|(def, m)| {
            let decl = is_decl(*def);
            (
                !m.builtin.is_empty(),
                decl,
                if decl { module_path(*def) } else { Vec::new() },
                m.name.clone(),
                *def,
            )
        });
        let index: FxMap<u32, u32> = decls
            .iter()
            .enumerate()
            .map(|(i, &(def, _))| (def, i as u32))
            .collect();
        let decls: Vec<_> = decls.into_iter().map(|(_, m)| m).collect();
        let module_ordinal = |m: u32| match m {
            0 => ROOT,
            m => self.ordinal[&k.modules[m as usize].def],
        };
        let mut bindings: Vec<macros::MacroBinding> = (self.macro_bindings.iter())
            .map(|&(module, name, def)| macros::MacroBinding {
                module: module_ordinal(module),
                name: k.name(name).to_owned(),
                krate: k.imported.macro_origin(def).map_or(0, |(c, _)| c + 1),
                index: (k.imported.macro_origin(def)).map_or_else(|| index[&def], |(_, i)| i),
            })
            .collect();
        bindings.sort_by(|a, b| {
            (a.module.wrapping_add(1), &a.name).cmp(&(b.module.wrapping_add(1), &b.name))
        });
        let deprecated: Vec<(u32, Option<String>)> = match lowered.deprecations {
            Some(deprecations) => (self.decls.iter().enumerate())
                .filter_map(|(o, &def)| {
                    deprecations
                        .in_effect(def)
                        .map(|note| (o as u32, note.map(str::to_owned)))
                })
                .collect(),
            None => Vec::new(),
        };
        macros::write(w, k.edition, &decls, &bindings, &deprecated);
        Ok(())
    }
}
