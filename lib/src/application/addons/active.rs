use crate::application::pack::read::get_pack::GetPack;
use crate::domain::addon::PackAddon;
use crate::domain::pack::pack_user_settings::{IgnoredUserSettings, PackUserSettings};
use crate::support::collect_packs::walk_packs;
#[cfg(feature = "client")]
use {
    crate::domain::pack::pack_config::PackConfig,
    crate::platform::steam::has_cdlc_installed::has_cdlc_installed, anyhow::Context,
};

pub trait GetActiveAddons {
    /// Gets the addons that take part in launching the pack: the required
    /// addons of the pack and all of its ancestors, plus their enabled optionals
    /// minus disabled addons, except for the user settings in `ignored`. Own
    /// addons first, then each ancestor's in turn.
    fn get_active_addons(
        &self,
        pack_name: &str,
        ignored: IgnoredUserSettings,
    ) -> impl Future<Output = anyhow::Result<Vec<PackAddon>>> + Send;

    /// Like [`GetActiveAddons::get_active_addons`], plus the compat for the
    /// pack's CDLC when this machine does not have the CDLC installed. These are
    /// the addons launching the pack on this machine needs.
    fn get_launch_addons(
        &self,
        pack_name: &str,
        ignored: IgnoredUserSettings,
    ) -> impl Future<Output = anyhow::Result<Vec<PackAddon>>> + Send;
}

impl<T> GetActiveAddons for T
where
    T: GetPack + Sync,
{
    async fn get_active_addons(
        &self,
        pack_name: &str,
        ignored: IgnoredUserSettings,
    ) -> anyhow::Result<Vec<PackAddon>> {
        let addons = walk_packs(self, pack_name, |handle, name| async move {
            // When nothing in them is relevant, don't require the user settings
            // (the server has none).
            let (config, mut settings) = if ignored.optionals && ignored.disabled_addons {
                (handle.get_pack(&name).await?, PackUserSettings::default())
            } else {
                handle.get_pack_with_settings(&name).await?
            };

            if ignored.optionals {
                settings.enabled_optionals.clear();
            }
            if ignored.disabled_addons {
                settings.disabled_addons.clear();
            }

            Ok(config.active_addons(&settings).collect::<Vec<_>>())
        })
        .await?
        .into_iter()
        .flatten()
        .collect();

        log::debug!("Active addons for pack '{}': {:#?}", pack_name, addons);

        Ok(addons)
    }

    async fn get_launch_addons(
        &self,
        pack_name: &str,
        ignored: IgnoredUserSettings,
    ) -> anyhow::Result<Vec<PackAddon>> {
        let addons = self.get_active_addons(pack_name, ignored).await?;

        #[cfg(feature = "client")]
        let addons = {
            let config = self.get_pack(pack_name).await?;
            [addons, needed_cdlc_compat(&config)?].concat()
        };

        Ok(addons)
    }
}

/// The compat addon this machine needs for the pack's CDLC: only when the pack
/// enables a CDLC that is not installed here.
#[cfg(feature = "client")]
pub(crate) fn needed_cdlc_compat(config: &PackConfig) -> anyhow::Result<Vec<PackAddon>> {
    let mut addons = Vec::new();

    for cdlc in &config.enabled_cdlc {
        if has_cdlc_installed(cdlc).context("Failed to check if CDLC is installed")? {
            continue;
        }

        log::info!(
            "CDLC '{:?}' is not installed, its compat is needed instead",
            cdlc
        );

        addons.push(config.cdlc_compat_addons(cdlc))
    }

    Ok(addons)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::support::test::mock_handle::{MockHandle, MockHandleExt};

    fn names(addons: &[PackAddon]) -> Vec<(&str, &str)> {
        let mut names = addons
            .iter()
            .map(|a| (a.pack_name.as_str(), a.name.as_str()))
            .collect::<Vec<_>>();
        names.sort();
        names
    }

    #[tokio::test]
    async fn includes_required_and_enabled_optionals_of_the_whole_chain() {
        let mut mock = MockHandle::new();
        mock.mock_pack("child")
            .parent("parent")
            .optional("@child_opt_on")
            .optional("@child_opt_off")
            .required("@child_req")
            .enabled_optional("@child_opt_on")
            .build();
        mock.mock_pack("parent")
            .optional("@parent_opt_on")
            .required("@parent_req")
            .enabled_optional("@parent_opt_on")
            .build();

        let addons = mock
            .get_active_addons("child", IgnoredUserSettings::NONE)
            .await
            .unwrap();

        assert_eq!(
            names(&addons),
            vec![
                ("child", "@child_opt_on"),
                ("child", "@child_req"),
                ("parent", "@parent_opt_on"),
                ("parent", "@parent_req"),
            ]
        );
    }

    #[tokio::test]
    async fn leaves_out_optionals_when_asked() {
        let mut mock = MockHandle::new();
        mock.mock_pack("child")
            .parent("parent")
            .optional("@child_opt")
            .required("@child_req")
            .enabled_optional("@child_opt")
            .build();
        mock.mock_pack("parent")
            .optional("@parent_opt")
            .required("@parent_req")
            .enabled_optional("@parent_opt")
            .build();

        let addons = mock
            .get_active_addons("child", IgnoredUserSettings::ALL)
            .await
            .unwrap();

        assert_eq!(
            names(&addons),
            vec![("child", "@child_req"), ("parent", "@parent_req")]
        );
    }

    #[tokio::test]
    async fn leaves_out_disabled_addons_when_asked() {
        let mut mock = MockHandle::new();
        mock.mock_pack("child")
            .parent("parent")
            .optional("@child_opt")
            .required("@child_req")
            .required("@should_be_disabled")
            .disabled_addon("@should_be_disabled")
            .enabled_optional("@child_opt")
            .build();
        mock.mock_pack("parent")
            .optional("@parent_opt")
            .required("@parent_req")
            .enabled_optional("@parent_opt")
            .build();

        let addons = mock
            .get_active_addons("child", IgnoredUserSettings::NONE)
            .await
            .unwrap();

        assert_eq!(
            names(&addons),
            vec![
                ("child", "@child_opt"),
                ("child", "@child_req"),
                ("parent", "@parent_opt"),
                ("parent", "@parent_req")
            ]
        );
    }

    #[tokio::test]
    async fn ignores_optionals_and_disabled_addons_independently() {
        let mut mock = MockHandle::new();
        mock.mock_pack("child")
            .parent("parent")
            .optional("@child_opt")
            .required("@child_disabled")
            .enabled_optional("@child_opt")
            .disabled_addon("@child_disabled")
            .build();
        mock.mock_pack("parent")
            .optional("@parent_opt")
            .required("@parent_disabled")
            .enabled_optional("@parent_opt")
            .disabled_addon("@parent_disabled")
            .build();

        let without_optionals = IgnoredUserSettings {
            optionals: true,
            ..IgnoredUserSettings::NONE
        };
        let addons = mock
            .get_active_addons("child", without_optionals)
            .await
            .unwrap();
        assert_eq!(names(&addons), vec![]);

        let with_disabled = IgnoredUserSettings {
            disabled_addons: true,
            ..IgnoredUserSettings::NONE
        };
        let addons = mock
            .get_active_addons("child", with_disabled)
            .await
            .unwrap();
        assert_eq!(
            names(&addons),
            vec![
                ("child", "@child_disabled"),
                ("child", "@child_opt"),
                ("parent", "@parent_disabled"),
                ("parent", "@parent_opt"),
            ]
        );
    }
}
