use pamm_lib::application::pack::launch::launch_pack::{LaunchMode, LaunchParams};
use pamm_lib::application::repo::client::ClientRepoHandle;
use pamm_lib::domain::pack::pack_user_settings::IgnoredUserSettings;
use std::path::Path;

#[err_wrap]
pub async fn launch(
    repo_dir: String,
    pack_name: String,
    launch_type: LaunchType,
    ignored_user_settings: IgnoredSettings,
) -> anyhow::Result<()> {
    let repo_dir = Path::new(&repo_dir);

    let handle = ClientRepoHandle::open(repo_dir).await?;

    let launch_params = LaunchParams::new(launch_type.into(), ignored_user_settings.into());

    handle.launch_pack(&pack_name, &launch_params).await?;

    Ok(())
}

/// The user settings to leave out of a launch.
pub struct IgnoredSettings {
    pub optionals: bool,
    pub externals: bool,
    pub disabled_addons: bool,
}

impl From<IgnoredSettings> for IgnoredUserSettings {
    fn from(value: IgnoredSettings) -> Self {
        Self {
            optionals: value.optionals,
            externals: value.externals,
            disabled_addons: value.disabled_addons,
        }
    }
}

pub enum LaunchType {
    Steam,
    File,
}

impl From<LaunchType> for LaunchMode {
    fn from(value: LaunchType) -> Self {
        match value {
            #[cfg(target_os = "windows")]
            LaunchType::File => LaunchMode::Executable,
            _ => LaunchMode::Steam,
        }
    }
}
