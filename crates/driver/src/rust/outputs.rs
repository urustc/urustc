//! A unit's output files: rustc's names for them, and its dep-info in
//! Makefile form.

use std::path::{Path, PathBuf};

use super::options::{CrateType, Emit, Options};
use super::report;
use urc_frontend_rust::expand::reads::Reads;

/// The names of a unit's outputs.
pub struct Outputs<'o> {
    options: &'o Options,
    /// The crate's name with `-C extra-filename`.
    library: String,
    /// `-o`'s path, when it names the only output.
    single: Option<&'o Path>,
    folder: PathBuf,
    /// The stem of the outputs named after the unit.
    stem: String,
    types: &'o [CrateType],
}

impl<'o> Outputs<'o> {
    pub fn new(options: &'o Options, name: &str, types: &'o [CrateType]) -> Outputs<'o> {
        let extra = &options.codegen.extra_filename;
        let library = format!("{name}{extra}");
        let unnamed = options.emit.iter().filter(|(_, path)| path.is_none());
        let (single, folder, stem) = match &options.output {
            None => (None, options.out_dir.clone(), None),
            Some(output) => (
                (unnamed.count() <= 1 && types.len() <= 1).then_some(output.as_path()),
                output.parent().map(Path::to_owned),
                output.file_stem().map(|stem| stem.display().to_string()),
            ),
        };
        Outputs {
            options,
            stem: stem.unwrap_or_else(|| library.clone()),
            library,
            single,
            folder: folder.unwrap_or_default(),
            types,
        }
    }

    /// rustc's warnings about output options another one overrides.
    pub fn check(&self) {
        if self.options.output.is_none() {
            return;
        }
        if self.single.is_none() {
            report::warn(
                "due to multiple output types requested, the explicitly specified output file name will be adapted for each output type",
            );
        }
        if self.options.out_dir.is_some() {
            report::warn("ignoring --out-dir flag due to -o flag");
        }
        if !self.options.codegen.extra_filename.is_empty() {
            report::warn("ignoring -C extra-filename flag due to -o flag");
        }
    }

    /// The outputs asked for: by default, what the crate links to.
    pub fn emits(&self) -> &[(Emit, Option<PathBuf>)] {
        match self.options.emit.as_slice() {
            [] => &[(Emit::Link, None)],
            given => given,
        }
    }

    pub fn wants(&self, emit: Emit) -> bool {
        self.emits().iter().any(|(wanted, _)| *wanted == emit)
    }

    /// The path `--emit KIND=PATH` or `-o` gives `emit`.
    fn given(&self, emit: Emit) -> Option<PathBuf> {
        let explicit = (self.emits().iter()).find(|(wanted, _)| *wanted == emit);
        (explicit.and_then(|(_, path)| path.clone())).or_else(|| self.single.map(Path::to_owned))
    }

    /// Where the crate is linked as `kind`.
    pub fn linked(&self, kind: CrateType) -> PathBuf {
        self.given(Emit::Link)
            .unwrap_or_else(|| self.folder.join(self.link_name(kind)))
    }

    /// The file name rustc gives the crate linked as `kind`.
    fn link_name(&self, kind: CrateType) -> String {
        let library = &self.library;
        match kind {
            CrateType::Bin => self.stem.clone(),
            CrateType::Rlib => format!("lib{library}.rlib"),
            CrateType::Staticlib => format!("lib{library}.a"),
            CrateType::Dylib | CrateType::Cdylib | CrateType::ProcMacro => {
                format!("lib{library}.so")
            }
        }
    }

    /// `--print file-names`: the names of what the crate links to.
    pub fn file_names(&self) -> Vec<String> {
        let name = |&kind: &CrateType| match (kind, self.given(Emit::Link)) {
            (CrateType::Bin, Some(path)) => {
                let name = path.file_name().unwrap_or(path.as_os_str());
                name.display().to_string()
            }
            _ => self.link_name(kind),
        };
        self.types.iter().map(name).collect()
    }

    pub fn metadata(&self) -> PathBuf {
        self.given(Emit::Metadata)
            .unwrap_or_else(|| self.folder.join(format!("lib{}.rmeta", self.library)))
    }

    /// Where the text output `emit` goes, `extension` after the stem.
    pub fn text(&self, emit: Emit, extension: &str) -> PathBuf {
        self.given(emit)
            .unwrap_or_else(|| self.folder.join(format!("{}.{extension}", self.stem)))
    }

    pub fn dep_info(&self) -> PathBuf {
        self.text(Emit::DepInfo, "d")
    }

    /// Creates the output folder, as rustc does.
    pub fn prepare(&self) -> Result<(), String> {
        match &self.options.out_dir {
            Some(folder) if self.options.output.is_none() => std::fs::create_dir_all(folder)
                .map_err(|error| {
                    format!(
                        "failed to find or create the directory specified by `--out-dir`: {error}"
                    )
                }),
            _ => Ok(()),
        }
    }

    /// The unit's dep-info, with a rule for each output.
    pub fn dependencies(&self, reads: &Reads) -> String {
        let mut outputs = Vec::new();
        for (emit, _) in self.emits() {
            match emit {
                Emit::DepInfo => outputs.push(self.dep_info()),
                Emit::Link => outputs.extend(self.types.iter().map(|&kind| self.linked(kind))),
                Emit::Ir => outputs.push(self.text(Emit::Ir, "ll")),
                Emit::Metadata => outputs.push(self.metadata()),
            }
        }
        reads.rules(outputs)
    }
}

/// Writes one output and its artifact message.
pub fn write(path: &Path, bytes: &[u8], emit: Emit) -> Result<(), String> {
    std::fs::write(path, bytes)
        .map_err(|error| format!("error writing {}: {error}", path.display()))?;
    report::artifact(path, emit.name());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::Outputs;
    use crate::rust::options::{CrateType, Options, parse};
    use urc_frontend_rust::expand::reads::Reads;

    fn options(args: &[&str]) -> Options {
        let args: Vec<_> = args.iter().map(std::ffi::OsString::from).collect();
        parse(&args).expect("a valid command line")
    }

    #[test]
    fn outputs_are_named_as_rustc_names_them() {
        let given = options(&[
            "--emit=dep-info,metadata,link",
            "-Cextra-filename=-1",
            "--out-dir=o",
        ]);
        let out = Outputs::new(&given, "l", &[CrateType::Rlib]);
        assert_eq!(out.linked(CrateType::Rlib).to_str(), Some("o/libl-1.rlib"));
        assert_eq!(out.metadata().to_str(), Some("o/libl-1.rmeta"));
        assert_eq!(out.dep_info().to_str(), Some("o/l-1.d"));
        let given = options(&["-o", "d/q.x"]);
        let out = Outputs::new(&given, "p", &[CrateType::Bin]);
        assert_eq!(out.linked(CrateType::Bin).to_str(), Some("d/q.x"));
        let given = options(&["-o", "d/q", "--emit=link,dep-info"]);
        let out = Outputs::new(&given, "p", &[CrateType::Bin]);
        assert_eq!(out.linked(CrateType::Bin).to_str(), Some("d/q"));
        assert_eq!(out.dep_info().to_str(), Some("d/q.d"));
    }

    #[test]
    fn dep_info_is_a_makefile() {
        let given = options(&["--emit=dep-info,link"]);
        let out = Outputs::new(&given, "l", &[CrateType::Rlib]);
        let mut reads = Reads::default();
        reads.file("l.rs".as_ref());
        reads.file("in c.txt".as_ref());
        reads.variable("B", None);
        reads.variable("A", Some("x\ny".into()));
        assert_eq!(
            out.dependencies(&reads),
            "l.d: l.rs in\\ c.txt\n\nlibl.rlib: l.rs in\\ c.txt\n\nl.rs:\nin\\ c.txt:\n\n# env-dep:A=x\\ny\n# env-dep:B\n"
        );
    }
}
