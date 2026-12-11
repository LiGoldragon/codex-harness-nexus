//! The Install a hook configuration asks for, and what it reaches: the
//! Codex homes it installs into or takes ours out of, each home's outcome
//! when the emission went unobserved, and what is installed after it.

use harness::FilePath;
use meta_signal_codex_harness_nexus::{
    Diagnostic, HomeInstallation, HookConfiguration, Installation, Installations,
};
use nexus::Unobserved;

use crate::generated::emission::Install_Data;
use crate::generated::memory::InstalledHooks;

/// A hook configuration's Install, once it names the hook client, the
/// homes, and the Codex whose app server records the trust; `installed` is
/// what the last whole merge left in place.
pub trait Installing {
    fn install(&self, installed: Option<InstalledHooks>) -> Option<Install_Data>;
}

impl Installing for HookConfiguration {
    fn install(&self, installed: Option<InstalledHooks>) -> Option<Install_Data> {
        Some(Install_Data {
            hook_client: self.hook_client_option.clone()?,
            hooks: self.hooks.clone(),
            codex_homes: self.codex_homes_option.clone()?,
            codex_executable: self.codex_executable_option.clone()?,
            installed_hooks_option: installed,
        })
    }
}

/// Where an Install reaches, and what it leaves installed.
pub trait Reaching {
    /// Every home the Install merges: the wanted homes, then each home last
    /// installed and no longer wanted, from which ours are taken out.
    fn homes(&self) -> Vec<FilePath>;
    /// Each home's outcome when the Install went unobserved: none merged.
    fn unmerged(&self, unobserved: &Unobserved) -> Installations;
    /// What is installed after `installations`: the wanted client in the
    /// wanted homes once every home merged, and otherwise what was installed
    /// before, so that the next Install still knows ours.
    fn after(&self, installations: &Installations) -> Option<InstalledHooks>;
}

impl Reaching for Install_Data {
    fn homes(&self) -> Vec<FilePath> {
        let mut homes = self.codex_homes.0.clone();
        for home in self
            .installed_hooks_option
            .iter()
            .flat_map(|installed| installed.codex_homes.0.iter())
        {
            if !homes.contains(home) {
                homes.push(home.clone());
            }
        }
        homes
    }

    fn unmerged(&self, unobserved: &Unobserved) -> Installations {
        Installations(
            self.homes()
                .into_iter()
                .map(|home| HomeInstallation {
                    file_path: home,
                    installation: Installation::Unmerged(Diagnostic(format!("{unobserved:?}"))),
                })
                .collect(),
        )
    }

    fn after(&self, installations: &Installations) -> Option<InstalledHooks> {
        let merged = installations
            .0
            .iter()
            .all(|home| !matches!(home.installation, Installation::Unmerged(_)));
        if merged {
            Some(InstalledHooks {
                hook_client: self.hook_client.clone(),
                codex_homes: self.codex_homes.clone(),
            })
        } else {
            self.installed_hooks_option.clone()
        }
    }
}
