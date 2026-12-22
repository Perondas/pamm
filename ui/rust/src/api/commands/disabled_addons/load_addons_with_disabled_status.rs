use pamm_lib::application::pack::read::get_pack::GetPack;
use pamm_lib::application::repo::client::ClientRepoHandle;

#[err_wrap]
pub async fn load_addons_with_disabled_status(
    repo_path: String,
    pack_name: String,
) -> anyhow::Result<Vec<Addon>> {
    let repo_path = std::path::Path::new(&repo_path);

    let handle = ClientRepoHandle::open(repo_path).await?;

    let (config, settings) = handle.get_pack_with_settings(&pack_name).await?;

    let addons = config
        .mandatory_addons()
        .map(|a| Addon {
            name: a.name.clone(),
            disabled: settings.disabled_addons.contains(&a.name),
        })
        .collect::<Vec<_>>();

    Ok(addons)
}

pub struct Addon {
    pub name: String,
    pub disabled: bool,
}
