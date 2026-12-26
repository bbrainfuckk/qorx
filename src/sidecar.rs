//! A sidecar is one file you can take to another computer. It holds the notes you saved in Qorx
//! and a few facts about the indexed project. A capsule made there can answer from those notes,
//! and each answer shows the sidecar as its source.

use std::{
    env, fs,
    path::{Path, PathBuf},
};

use anyhow::{bail, ensure, Error, Result};
use chrono::Utc;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::{
    config::AppPaths,
    index::{load_index, RepoIndex},
    memory::{self, MemoryItem},
    proto_store,
};

const SCHEMA: &str = "qorx.sidecar.v1";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SidecarReport {
    pub found: bool,
    pub path: Option<String>,
    pub bytes: u64,
    pub fingerprint: Option<String>,
    /// Why a file that is there can't be used.
    pub problem: Option<String>,
    pub metadata: Option<SidecarFacts>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SidecarFacts {
    pub created_at: String,
    /// Only the folder's name, so the file doesn't show where the project sits on your computer.
    pub project: Option<String>,
    pub quarks: usize,
    pub indexed_tokens: u64,
    pub notes: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Sidecar {
    schema: String,
    facts: SidecarFacts,
    notes: Vec<MemoryItem>,
}

/// The file `QORX_SIDECAR_PATH` names, or the one in Qorx's own data folder.
pub fn path_in_use(paths: &AppPaths) -> PathBuf {
    env::var_os("QORX_SIDECAR_PATH")
        .map(PathBuf::from)
        .unwrap_or_else(|| paths.data_dir.join("qorx-sidecar.pb"))
}

pub fn inspect(paths: &AppPaths) -> SidecarReport {
    open(&path_in_use(paths)).0
}

/// Writes the saved notes and the project facts to `out`. Any other kind of file is left alone.
pub fn save(paths: &AppPaths, out: &Path) -> Result<SidecarReport> {
    if out.exists() && read(out).is_err() {
        bail!(
            "{} is there already and isn't a sidecar this Qorx can read, so it was left alone. Pick another name.",
            out.display()
        );
    }
    let notes = memory::read_all(paths)?;
    ensure!(
        !notes.is_empty(),
        "There are no notes to save yet. Add one with `qorx memory create note \"...\"`."
    );
    let index = load_index(&paths.index_file).ok();
    let facts = SidecarFacts {
        created_at: Utc::now().to_rfc3339(),
        project: index
            .as_ref()
            .and_then(|index| Path::new(&index.root).file_name())
            .map(|name| name.to_string_lossy().into_owned()),
        quarks: index.as_ref().map_or(0, |index| index.atoms.len()),
        indexed_tokens: index.as_ref().map_or(0, RepoIndex::total_tokens),
        notes: notes.len(),
    };
    let schema = SCHEMA.to_string();
    proto_store::save(
        out,
        &Sidecar {
            schema,
            facts,
            notes,
        },
    )?;
    Ok(open(out).0)
}

/// A file that is missing or damaged never stops Qorx: the report says what is wrong with it.
pub fn open(path: &Path) -> (SidecarReport, Vec<MemoryItem>) {
    let mut report = SidecarReport {
        found: path.exists(),
        path: Some(path.display().to_string()),
        bytes: 0,
        fingerprint: None,
        problem: None,
        metadata: None,
    };
    if !report.found {
        return (report, Vec::new());
    }
    let sidecar = fs::read(path).map_err(Error::from).and_then(|bytes| {
        report.bytes = bytes.len() as u64;
        report.fingerprint = Some(format!("{:x}", Sha256::digest(&bytes)));
        read(path)
    });
    match sidecar {
        Ok(sidecar) => {
            report.metadata = Some(sidecar.facts);
            (report, sidecar.notes)
        }
        Err(error) => {
            report.problem = Some(format!("{error:#}"));
            (report, Vec::new())
        }
    }
}

fn read(path: &Path) -> Result<Sidecar> {
    let sidecar: Sidecar = proto_store::load_required(path, &[])?;
    ensure!(
        sidecar.schema == SCHEMA,
        "this Qorx can't read a sidecar of version {}",
        sidecar.schema
    );
    Ok(sidecar)
}
