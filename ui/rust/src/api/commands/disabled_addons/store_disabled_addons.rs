use pamm_lib::application::pack::read::get_pack::GetPack;
use pamm_lib::application::pack::write::save_pack_settings::SavePackSettings;
use pamm_lib::application::repo::client::ClientRepoHandle;
use std::collections::HashSet;

#[err_wrap]
pub async fn store_disabled_addons(
    repot_path: String,
    pack_name: String,
    disabled_addons: Vec<String>,
) -> anyhow::Result<()> {
    let repot_path = std::path::Path::new(&repot_path);

    let handle = ClientRepoHandle::open(repot_path).await?;

    let (config, mut settings) = handle.get_pack_with_settings(&pack_name).await?;

    let found = disabled_addons
        .into_iter()
        .filter(|name| config.addons.contains_key(name))
        .collect::<HashSet<_>>();

    settings.disabled_addons = found;

    handle.save_pack_settings(&pack_name, &settings).await
}
