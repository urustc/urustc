//! Templates of the bodies that calls were expanded in
//! ([`crate::metadata::inlining`]).

use super::{Encoder, Refused, Templates, Writer};
use crate::bodies::IMPORTED_FILE;
use crate::metadata::inlining::Body;
use crate::metadata::template::BodyView;
use crate::names::{FxMap, NONE, node_key};

impl Encoder<'_> {
    /// Writes `body` as the template of the function `written` is the body
    /// of.
    pub(super) fn expanded_template(
        &mut self,
        w: &mut Writer,
        t: &Templates<'_>,
        written: &BodyView<'_>,
        body: &Body,
    ) -> Result<(), Refused> {
        let typed = self.typed;
        let origin = |node: u32| match node {
            NONE => (written.file, NONE),
            node => body.origin(node),
        };
        let literal = |text: u32| body.texts[text as usize];
        let promoted = |node: u32| match origin(node) {
            (file, node) if file < IMPORTED_FILE => t.promoted.contains_key(&node_key(file, node)),
            (file, node) => {
                let template = &typed.imported_templates[(file - IMPORTED_FILE) as usize];
                template.promoted.contains(&node)
            }
        };
        let view = BodyView {
            origin: &origin,
            numbered: true,
            literal: &literal,
            locals: &body.locals,
            values: &body.values,
            stmts: &body.stmts,
            blocks: &body.blocks,
            projections: &body.projections,
            scalars: &body.scalars,
            args: &body.args,
            first_stmt: 0,
            promoted: &promoted,
            view_binds: &body.view_binds,
            ..*written
        };
        crate::metadata::template::write(w, &view, self)
    }

    /// The location of the site at `node` of imported template `template`.
    pub(super) fn imported_site(&mut self, template: u32, node: u32) -> Option<(u32, u32, u32)> {
        let template = &self.typed.imported_templates[template as usize];
        let at = template.sites.binary_search_by_key(&node, |site| site.node);
        let site = template.sites[at.ok()?];
        let provider = self.k.imported.artifact(template.origin.0);
        let path = provider.site_files().get(site.file as usize)?;
        let index = Self::site_file(&mut self.site_files, &mut self.site_file_index, path);
        Some((index, site.line, site.column))
    }

    /// The number of `path` among the published sites' files.
    pub(super) fn site_file(
        files: &mut Vec<String>,
        numbers: &mut FxMap<String, u32>,
        path: &str,
    ) -> u32 {
        if let Some(&number) = numbers.get(path) {
            return number;
        }
        let number = files.len() as u32;
        files.push(path.to_owned());
        numbers.insert(path.to_owned(), number);
        number
    }
}
