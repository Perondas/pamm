use pamm_lib::domain::repo::repo_user_settings::RepoUserSettings;

pub mod load_settings;
pub mod save_settings;

pub struct FlutterRepoUserSettings {
    pub remote: String,
    pub local_packs: Vec<String>,
    pub launch_params: Vec<String>,
}

impl From<RepoUserSettings> for FlutterRepoUserSettings {
    fn from(settings: RepoUserSettings) -> Self {
        FlutterRepoUserSettings {
            remote: settings.remote.to_string(),
            local_packs: settings.local_packs,
            launch_params: settings.launch_params,
        }
    }
}

impl TryFrom<FlutterRepoUserSettings> for RepoUserSettings {
    type Error = url::ParseError;

    fn try_from(settings: FlutterRepoUserSettings) -> Result<Self, Self::Error> {
        let remote = settings.remote.parse()?;
        Ok(RepoUserSettings {
            remote,
            local_packs: settings.local_packs,
            launch_params: settings.launch_params,
        })
    }
}
