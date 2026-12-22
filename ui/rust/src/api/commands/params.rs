use pamm_lib::application::repo::client::ClientRepoHandle;
#[err_wrap]
pub async fn get_launch_params(
    repo_path: String,
    pack_name: String,
) -> anyhow::Result<Vec<String>> {
    let repo_path = std::path::Path::new(&repo_path);

    let handle = ClientRepoHandle::open(repo_path).await?;

    handle.get_pack_launch_params(&pack_name).await
}

#[err_wrap]
pub async fn get_server_launch_params(
    repo_path: String,
    pack_name: String,
) -> anyhow::Result<Vec<String>> {
    let repo_path = std::path::Path::new(&repo_path);

    let handle = ClientRepoHandle::open(repo_path).await?;

    handle.get_pack_server_launch_params(&pack_name).await
}

#[err_wrap]
pub async fn set_launch_params(
    repo_path: String,
    pack_name: String,
    launch_params: Vec<String>,
) -> anyhow::Result<()> {
    let repo_path = std::path::Path::new(&repo_path);
    let handle = ClientRepoHandle::open(repo_path).await?;

    handle
        .set_pack_launch_params(&pack_name, launch_params)
        .await
}
