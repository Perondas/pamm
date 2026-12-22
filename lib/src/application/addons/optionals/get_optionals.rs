use crate::application::addons::optionals::OptionalAddon;
use crate::application::pack::read::get_pack::GetPack;
use crate::support::collect_packs::walk_packs;

pub trait GetOptionals {
    /// Gets all available optionals for a pack, including inherited ones, together with their status
    fn get_optionals(
        &self,
        pack_name: &str,
    ) -> impl Future<Output = anyhow::Result<Vec<OptionalAddon>>> + Send;
}

impl<T> GetOptionals for T
where
    T: GetPack + Sync,
{
    async fn get_optionals(&self, pack_name: &str) -> anyhow::Result<Vec<OptionalAddon>> {
        Ok(walk_packs(self, pack_name, |handle, name| async move {
            let (pack_config, settings) = handle.get_pack_with_settings(&name).await?;

            Ok(pack_config
                .addons
                .iter()
                .filter(|(_, addon)| addon.is_optional)
                .map(|(name, _)| {
                    OptionalAddon::new(name.clone(), settings.enabled_optionals.contains(name))
                })
                .collect::<Vec<_>>())
        })
        .await?
        .into_iter()
        .flatten()
        .collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::support::test::mock_handle::{MockHandle, MockHandleExt};

    #[tokio::test]
    async fn test_load_optionals() {
        let mut mock_get_pack = MockHandle::new();

        mock_get_pack
            .mock_pack("test_pack")
            .optional("@opt_addon")
            .required("@req_addon")
            .enabled_optional("@opt_addon")
            .build();

        let optionals = mock_get_pack.get_optionals("test_pack").await.unwrap();

        assert_eq!(optionals.len(), 1);
        assert_eq!(optionals[0].name, "@opt_addon");
        assert!(optionals[0].enabled);
    }

    #[tokio::test]
    async fn test_load_optionals_with_parent() {
        let mut mock_get_pack = MockHandle::new();

        mock_get_pack
            .mock_pack("child_pack")
            .parent("parent_pack")
            .optional("@child_opt")
            .enabled_optional("@child_opt")
            .build();

        mock_get_pack
            .mock_pack("parent_pack")
            .optional("@parent_opt")
            .build();

        let mut optionals = mock_get_pack.get_optionals("child_pack").await.unwrap();

        // Sort to ensure consistent order for assertions
        optionals.sort_by(|a, b| a.name.cmp(&b.name));

        assert_eq!(optionals.len(), 2);
        assert_eq!(optionals[0].name, "@child_opt");
        assert!(optionals[0].enabled);
        assert_eq!(optionals[1].name, "@parent_opt");
        assert!(!optionals[1].enabled);
    }
}
