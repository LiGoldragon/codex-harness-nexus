//! The Install a hook configuration asks for, and what it reaches: the
//! Codex homes it installs into or takes ours out of, each home's outcome
//! when the emission went unobserved, the public Installations the outcomes
//! tell, and the homes recorded after them.

use harness::FilePath;
use meta_signal_codex_harness_nexus::{
    Diagnostic, HomeInstallation, HookConfiguration, Installation, Installations,
};
use nexus::Unobserved;

use crate::generated::emission::{HomeInstall, HomeInstalls, Install_Data};
use crate::generated::memory::{InstalledHome, InstalledHomes};

/// A hook configuration's Install, once it names the hook client, the
/// homes, and the Codex whose app server records the trust; `installed` is
/// the homes recorded as that may hold ours.
pub trait Installing {
    fn install(&self, installed: InstalledHomes) -> Option<Install_Data>;
}

impl Installing for HookConfiguration {
    fn install(&self, installed: InstalledHomes) -> Option<Install_Data> {
        Some(Install_Data {
            hook_client: self.hook_client_option.clone()?,
            hooks: self.hooks.clone(),
            codex_homes: self.codex_homes_option.clone()?,
            codex_executable: self.codex_executable_option.clone()?,
            installed_homes: installed,
        })
    }
}

/// Where an Install reaches, and what it leaves recorded.
pub trait Reaching {
    /// Every home the Install reaches: the wanted homes, then each recorded
    /// home not among them, from which ours are taken out.
    fn homes(&self) -> Vec<FilePath>;
    /// The home's record as it stands, if one is kept.
    fn recorded(&self, home: &FilePath) -> Option<&InstalledHome>;
    /// Each home's outcome when the Install went unobserved: unmerged, and
    /// its record unchanged.
    fn unmerged(&self, unobserved: &Unobserved) -> HomeInstalls;
}

impl Reaching for Install_Data {
    fn homes(&self) -> Vec<FilePath> {
        let mut homes = self.codex_homes.0.clone();
        for installed in &self.installed_homes.0 {
            if !homes.contains(&installed.file_path) {
                homes.push(installed.file_path.clone());
            }
        }
        homes
    }

    fn recorded(&self, home: &FilePath) -> Option<&InstalledHome> {
        self.installed_homes
            .0
            .iter()
            .find(|installed| &installed.file_path == home)
    }

    fn unmerged(&self, unobserved: &Unobserved) -> HomeInstalls {
        HomeInstalls(
            self.homes()
                .into_iter()
                .map(|home| HomeInstall {
                    installed_home_option: self.recorded(&home).cloned(),
                    home_installation: HomeInstallation {
                        file_path: home,
                        installation: Installation::Unmerged(Diagnostic(format!("{unobserved:?}"))),
                    },
                })
                .collect(),
        )
    }
}

/// What the home outcomes of an Install tell: the public Installations, and
/// the homes recorded after them.
pub trait Outcomes {
    fn installations(&self) -> Installations;
    fn installed_homes(&self) -> InstalledHomes;
}

impl Outcomes for HomeInstalls {
    fn installations(&self) -> Installations {
        Installations(
            self.0
                .iter()
                .map(|install| install.home_installation.clone())
                .collect(),
        )
    }

    fn installed_homes(&self) -> InstalledHomes {
        InstalledHomes(
            self.0
                .iter()
                .filter_map(|install| install.installed_home_option.clone())
                .collect(),
        )
    }
}
