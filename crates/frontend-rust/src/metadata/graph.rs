//! The crate graph a client is compiled against.

use std::path::{Path, PathBuf};

use super::wire::Malformed;
use super::{Artifact, Identity};
use crate::configuration::Platform;

/// A client's admitted crate graph: every artifact its externs and
/// dependency metadata name, each dependency before its dependents.
#[derive(Default)]
pub struct Graph {
    pub crates: Vec<Artifact>,
    /// Each `--extern` alias, its crate and whether it enters the extern
    /// prelude.
    pub externs: Vec<(String, u32, Entry)>,
    /// The aliases that name no crate, and what a use of one reports: two
    /// crates were given for it, or none was found.
    pub unusable: Vec<(String, String)>,
}

/// Whether an alias enters the extern prelude.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Entry {
    Always,
    /// Unless the root declines the library: `core` in a `no_core` crate,
    /// `std` in that and in a `no_std` one.
    Unless,
    /// A `noprelude:` alias only names its crate in `extern crate`.
    Never,
}

/// A `--extern [noprelude:]ALIAS=FILE` argument.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Extern {
    pub alias: String,
    pub path: PathBuf,
    pub prelude: Entry,
}

/// The refusal of a crate that is not the one its dependent was compiled
/// against.
pub(super) fn newer(name: &str, dependent: &str, path: &Path) -> String {
    let path = path.display();
    format!("found possibly newer version of crate `{name}` which `{dependent}` depends on: {path}")
}

impl Graph {
    /// Reads, admits and links the artifacts of `externs` and `deps`,
    /// which name the whole graph of a crate for `platform`.
    pub fn load(platform: Platform, externs: &[Extern], deps: &[PathBuf]) -> Result<Graph, String> {
        let named = |at: usize| externs[..at].iter().any(|e| e.alias == externs[at].alias);
        if (0..externs.len()).any(named) {
            return Err("duplicate external crate identity or alias".into());
        }
        Graph::resolve(platform, externs, deps, &mut |_, _| {
            Err("missing crate dependency metadata".into())
        })
    }

    /// Reads, admits and links the artifacts of `externs` and `deps` and
    /// those they depend on, where `locate` finds a dependency no
    /// argument names, given its dependent's name. An alias given twice
    /// for one crate is one; one given for two crates names neither
    /// ([`Graph::unusable`]).
    pub fn resolve(
        platform: Platform,
        externs: &[Extern],
        deps: &[PathBuf],
        locate: &mut dyn FnMut(&Identity, &str) -> Result<PathBuf, String>,
    ) -> Result<Graph, String> {
        let mut graph = Graph::default();
        for e in externs {
            let at = graph.admit(&e.path, platform)?;
            match graph.externs.iter().find(|known| known.0 == e.alias) {
                None => graph.externs.push((e.alias.clone(), at, e.prelude)),
                Some(&(_, same, _)) if same == at => {}
                Some(_) => {
                    let alias = &e.alias;
                    let message =
                        format!("multiple candidates for `rlib` dependency `{alias}` found");
                    graph.unusable.push((alias.clone(), message));
                }
            }
        }
        for path in deps {
            graph.admit(path, platform)?;
        }
        let unusable = &graph.unusable;
        (graph.externs).retain(|e| unusable.iter().all(|(alias, _)| *alias != e.0));
        let mut at = 0;
        while let Some(dependent) = graph.crates.get(at) {
            let (name, ids) = (dependent.name.clone(), dependent.dep_ids.clone());
            for id in &ids {
                let known = match graph.crates.iter().position(|c| c.is(id)) {
                    Some(known) => known,
                    None => graph.admit(&locate(id, &name)?, platform)? as usize,
                };
                let found = &graph.crates[known];
                if !found.is(id) || found.interface != id.interface {
                    return Err(newer(&id.name, &name, &found.path));
                }
            }
            at += 1;
        }
        graph.link()?;
        Ok(graph)
    }

    /// The graph of `crates`, each metadata named by its alias, dependencies
    /// first.
    #[cfg(test)]
    pub fn of(crates: &[(&str, &[u8])]) -> Graph {
        let mut graph = Graph::default();
        for (at, &(alias, metadata)) in (0..).zip(crates) {
            let admitted = Artifact::admit_from(metadata.to_vec(), None, metadata.len() as u64);
            let artifact = admitted.unwrap_or_else(|Malformed(message)| panic!("{message}"));
            graph.crates.push(artifact);
            graph.externs.push((alias.to_owned(), at, Entry::Always));
        }
        graph.link().expect("each crate after its dependencies");
        graph
    }

    /// Settles the library aliases a root may decline by what it says.
    pub fn decline(&mut self, no_std: bool, no_core: bool) {
        for (alias, _, entry) in &mut self.externs {
            if *entry == Entry::Unless && (no_core || no_std && alias == "std") {
                *entry = Entry::Never;
            }
        }
    }

    /// Crate `c`'s place among the crates by name and disambiguator, the
    /// number diagnostics give it.
    pub fn place(&self, c: u32) -> usize {
        let own = &self.crates[c as usize];
        let own = (&own.name, &own.disambiguator);
        (self.crates.iter())
            .filter(|a| (&a.name, &a.disambiguator) < own)
            .count()
    }

    /// Checks that a source client's provider `name@disambiguator` is a
    /// source core of the graph.
    pub fn source_provider(&self, name: &str, disambiguator: &str) -> Result<(), &'static str> {
        let provider = self
            .crates
            .iter()
            .find(|c| c.name == name && c.disambiguator == disambiguator);
        match provider.map(|c| c.source.as_deref()) {
            None => Err("source client provider metadata is missing"),
            Some(None) => {
                Err("source client requires a complete supported source provider payload")
            }
            Some(Some(profile))
                if !crate::metadata::profiles::SOURCE_PROFILES.contains(&profile) =>
            {
                Err("source client provider profile is unsupported")
            }
            Some(Some(_)) => Ok(()),
        }
    }

    /// Admits the artifact at `path`, or finds the identical one admitted
    /// already; returns its crate.
    fn admit(&mut self, path: &Path, platform: Platform) -> Result<u32, String> {
        let artifact = Artifact::open(path)?;
        let own = (
            &*artifact.name,
            artifact.platform,
            artifact.source.as_deref(),
        );
        super::usable(own, platform)?;
        let same = self
            .crates
            .iter()
            .position(|c| c.name == artifact.name && c.disambiguator == artifact.disambiguator);
        match same {
            Some(at) if self.crates[at].build == artifact.build => Ok(at as u32),
            Some(_) => Err("conflicting metadata for one crate identity".into()),
            None => {
                self.crates.push(artifact);
                Ok(self.crates.len() as u32 - 1)
            }
        }
    }

    /// Resolves every dependency identity and orders the crates so each
    /// follows its dependencies; checks cross-crate references.
    fn link(&mut self) -> Result<(), String> {
        let n = self.crates.len();
        for c in 0..n {
            let mut deps = Vec::with_capacity(self.crates[c].dep_ids.len());
            for id in &self.crates[c].dep_ids {
                let at = self.crates.iter().position(|d| d.is(id));
                deps.push(at.ok_or("missing crate dependency metadata")? as u32);
            }
            self.crates[c].deps = deps;
        }
        // Dependencies first, in admission order otherwise.
        let mut order = Vec::with_capacity(n);
        let mut state = vec![0u8; n];
        for root in 0..n {
            self.visit(root, &mut state, &mut order)?;
        }
        let mut new_index = vec![0u32; n];
        for (at, &old) in order.iter().enumerate() {
            new_index[old] = at as u32;
        }
        let mut slots: Vec<Option<Artifact>> = std::mem::take(&mut self.crates)
            .into_iter()
            .map(Some)
            .collect();
        for &old in &order {
            let mut artifact = slots[old].take().expect("each crate once");
            for dep in &mut artifact.deps {
                *dep = new_index[*dep as usize];
            }
            self.crates.push(artifact);
        }
        for entry in &mut self.externs {
            entry.1 = new_index[entry.1 as usize];
        }
        Ok(())
    }

    /// Checks every payload record and cross-crate reference of the graph.
    /// Admission always checks the header, the version and target, the
    /// dependency identities, each section's framing and the role
    /// bindings; a provider proved the records it wrote, so a client
    /// decodes one when it names its declaration and stops at a malformed
    /// one then ([`super::refuse`]).
    pub fn verify(&self) -> Result<(), String> {
        let checked = self.crates.iter().try_for_each(|artifact| {
            artifact.verify()?;
            self.check_references(artifact)
        });
        checked.map_err(|Malformed(message)| message.to_owned())
    }

    fn visit(&self, c: usize, state: &mut [u8], order: &mut Vec<usize>) -> Result<(), String> {
        match state[c] {
            2 => return Ok(()),
            1 => return Err("cyclic crate dependency metadata".into()),
            _ => {}
        }
        state[c] = 1;
        for &dep in &self.crates[c].deps {
            self.visit(dep as usize, state, order)?;
        }
        state[c] = 2;
        order.push(c);
        Ok(())
    }

    /// The artifact crate `krate` of `c` names (0 is `c` itself).
    pub(super) fn target<'g>(&'g self, c: &'g Artifact, krate: u32) -> &'g Artifact {
        match krate {
            0 => c,
            k => &self.crates[c.deps[k as usize - 1] as usize],
        }
    }
}
