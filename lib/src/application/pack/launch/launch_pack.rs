use crate::application::pack::read::get_combined_canonical_addon_paths::GetAddonPaths;
use crate::application::pack::read::get_pack::GetPack;
use crate::application::repo::client::ClientRepoHandle;
use crate::domain::pack::pack_user_settings::IgnoredUserSettings;
use log::{debug, info};

/// What a launch left behind, for callers that want to tell the user about it.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct LaunchOutcome {
    /// The preset file the launch wrote, where the platform uses one.
    pub preset_path: Option<String>,
}

#[derive(Debug, Clone)]
pub enum LaunchMode {
    Steam,
    #[cfg(target_os = "windows")]
    Executable,
}
#[derive(Debug)]
pub struct LaunchParams {
    mode: LaunchMode,
    ignored_user_settings: IgnoredUserSettings,
}

impl LaunchParams {
    pub fn new(mode: LaunchMode, ignored_user_settings: IgnoredUserSettings) -> Self {
        Self {
            mode,
            ignored_user_settings,
        }
    }
}

impl ClientRepoHandle {
    pub async fn launch_pack(
        &self,
        pack_name: &str,
        params: &LaunchParams,
    ) -> anyhow::Result<LaunchOutcome> {
        info!("Launching pack with params: '{:#?}'", params);

        let cdlc = self.get_pack(pack_name).await?.enabled_cdlc;

        let addon_paths = self
            .get_all_canonical_addon_paths(pack_name, params.ignored_user_settings)
            .await?;

        debug!(
            "Resolved {} addon path(s) for pack '{}'",
            addon_paths.len(),
            pack_name
        );

        match params.mode {
            LaunchMode::Steam => {
                self.launch_via_steam(pack_name, addon_paths.into_iter(), cdlc)
                    .await
            }
            #[cfg(target_os = "windows")]
            LaunchMode::Executable => {
                self.launch_via_executable(pack_name, addon_paths.into_iter(), cdlc)
                    .await
            }
        }
    }
}
