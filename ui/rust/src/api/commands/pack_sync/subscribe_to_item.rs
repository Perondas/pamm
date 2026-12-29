use pamm_lib::platform::steam::workshop::subscribe_to_item;

#[err_wrap]
pub async fn subscribe_to_workshop_item(workshop_id: String) -> anyhow::Result<()> {
    subscribe_to_item(workshop_id.parse()?).await?;

    Ok(())
}
