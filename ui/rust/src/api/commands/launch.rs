use pamm_lib::application::pack::launch::launch_pack::{LaunchMode, LaunchParams};
use pamm_lib::application::repo::client::ClientRepoHandle;
use std::path::Path;

#[err_wrap]
pub async fn launch(
    repo_dir: String,
    pack_name: String,
    launch_type: LaunchType,
    honor_user_settings: bool,
) -> anyhow::Result<()> {
    let repo_dir = Path::new(&repo_dir);

    let handle = ClientRepoHandle::open(repo_dir).await?;

    let launch_params = LaunchParams::new(launch_type.into(), honor_user_settings);

    handle.launch_pack(&pack_name, &launch_params).await?;

    Ok(())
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
