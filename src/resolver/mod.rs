pub mod lockfile;
pub mod source;

use crate::manifest::Manifest;
use crate::registry::LocalPathProvider;
use anyhow::{bail, Context, Result};
use semver::{Version, VersionReq};
use serde::{Deserialize, Serialize};
use std::collections::{HashSet, VecDeque};
use std::fmt;
use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct PackageId {
    pub group: String,
    pub name: String,
}

impl PackageId {
    pub fn parse(s: &str) -> Result<Self> {
        let (group, name) = s
            .split_once(':')
            .ok_or_else(|| anyhow::anyhow!("Invalid package id '{}': expected 'Group:Name'", s))?;
        if group.is_empty() || name.is_empty() {
            bail!("Group and Name cannot be empty in '{}'", s);
        }
        Ok(Self {
            group: group.to_string(),
            name: name.to_string(),
        })
    }

    pub fn to_key(&self) -> String {
        format!("{}:{}", self.group, self.name)
    }

    pub fn to_dir_name(&self) -> String {
        format!("{}_{}", self.group, self.name)
    }
}

impl fmt::Display for PackageId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}:{}", self.group, self.name)
    }
}

struct DependencyRequest {
    id: PackageId,
    version_req: Option<VersionReq>,
    local_path: Option<PathBuf>,
    required_by: String,
}

pub struct Resolver {
    project_dir: PathBuf,
}

impl Resolver {
    pub fn new(project_dir: PathBuf) -> Self {
        Self { project_dir }
    }

    pub fn resolve(&self, manifest: &Manifest) -> Result<lockfile::Lockfile> {
        let mut lockfile = lockfile::Lockfile::new();
        let mut visited: HashSet<String> = HashSet::new();
        let mut queue: VecDeque<DependencyRequest> = VecDeque::new();

        self.enqueue_deps(manifest, &mut queue)?;

        while let Some(req) = queue.pop_front() {
            let key = req.id.to_key();

            if visited.contains(&key) {
                // Check version compatibility with already-resolved entry
                if let Some(existing) = lockfile.packages.get(&key) {
                    if let Some(ref version_req) = req.version_req {
                        let existing_ver = Version::parse(&existing.version)
                            .with_context(|| format!("Bad version in lockfile for {}", key))?;
                        if !version_req.matches(&existing_ver) {
                            bail!(
                                "Version conflict for {}: {} requires {} but {} is already resolved",
                                key,
                                req.required_by,
                                version_req,
                                existing.version
                            );
                        }
                    }
                }
                continue;
            }
            visited.insert(key.clone());

            let (dep_manifest, version, dep_source) = self.fetch_dependency(&req)?;

            // Verify version constraint
            if let Some(ref version_req) = req.version_req {
                if !version_req.matches(&version) {
                    bail!(
                        "{} requires {} {} but found {}",
                        req.required_by,
                        key,
                        version_req,
                        version
                    );
                }
            }

            let dep_keys: Vec<String> = dep_manifest.dependencies.keys().cloned().collect();

            lockfile.packages.insert(
                key,
                lockfile::LockEntry {
                    version: version.to_string(),
                    source: dep_source,
                    checksum: None,
                    dependencies: dep_keys,
                },
            );

            // Enqueue transitive dependencies
            self.enqueue_deps(&dep_manifest, &mut queue)?;
        }

        Ok(lockfile)
    }

    fn enqueue_deps(
        &self,
        manifest: &Manifest,
        queue: &mut VecDeque<DependencyRequest>,
    ) -> Result<()> {
        let requester = format!("{}:{}", manifest.group, manifest.name);

        for (key, version_str) in &manifest.dependencies {
            let id = PackageId::parse(key)?;
            let version_req = if version_str == "*" {
                None
            } else {
                Some(
                    VersionReq::parse(version_str)
                        .with_context(|| format!("Bad version constraint '{}' for {}", version_str, key))?,
                )
            };

            // Check if overridden by a local dependency path
            let local_path = manifest.local_dependencies.get(key).map(PathBuf::from);

            queue.push_back(DependencyRequest {
                id,
                version_req,
                local_path,
                required_by: requester.clone(),
            });
        }

        // Also enqueue local-only deps not already in Dependencies
        for (key, path_str) in &manifest.local_dependencies {
            if manifest.dependencies.contains_key(key) {
                continue;
            }
            let id = PackageId::parse(key)?;
            queue.push_back(DependencyRequest {
                id,
                version_req: None,
                local_path: Some(PathBuf::from(path_str)),
                required_by: requester.clone(),
            });
        }

        Ok(())
    }

    fn fetch_dependency(
        &self,
        req: &DependencyRequest,
    ) -> Result<(Manifest, Version, source::DependencySource)> {
        if let Some(ref local_path) = req.local_path {
            let resolved = if local_path.is_relative() {
                self.project_dir.join(local_path)
            } else {
                local_path.clone()
            };
            let resolved = resolved.canonicalize().with_context(|| {
                format!(
                    "Local dependency path '{}' does not exist",
                    resolved.display()
                )
            })?;

            let (manifest, version) = LocalPathProvider::load_from_path(&resolved)?;
            let source = source::DependencySource::Path { path: resolved };
            Ok((manifest, version, source))
        } else {
            bail!(
                "Cannot resolve {}: registry is not yet available. \
                 Use LocalDependencies to specify a local path.",
                req.id
            );
        }
    }
}
