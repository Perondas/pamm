use crate::application::pack::read::get_pack::GetPack;
use crate::application::pack::read::get_repo_info::GetRepoInfo;
use crate::application::pack::write::save_pack_settings::SavePackSettings;
use crate::domain::pack::pack_config::{PackConfig, PackConfigBuilder};
use crate::domain::pack::pack_user_settings::PackUserSettings;
use crate::domain::repo::repo_config::RepoConfig;
use std::path::Path;

mockall::mock! {
    pub Handle {}
    impl GetPack for Handle {
        async fn get_pack(&self, pack_name: &str) -> anyhow::Result<PackConfig>;
        async fn get_pack_with_settings(
            &self,
            pack_name: &str,
        ) -> anyhow::Result<(PackConfig, PackUserSettings)>;
        fn get_all_pack_names<'a>(&'a self) -> anyhow::Result<Vec<&'a str>>;
    }
    impl SavePackSettings for Handle {
        fn save_pack_settings(&self, pack_name: &str, settings: &PackUserSettings) -> impl Future<Output = anyhow::Result<()>> + Send + 'static;
    }
    impl GetRepoInfo for Handle {
        fn get_repo_path(&self) -> &Path;
        fn get_config(&self) -> &RepoConfig;
    }
}

pub trait MockHandleExt {
    fn mock_pack(&mut self, pack_name: &'static str) -> MockPackBuilder<'_>;
}

impl MockHandleExt for MockHandle {
    fn mock_pack(&mut self, pack_name: &'static str) -> MockPackBuilder<'_> {
        MockPackBuilder::default().handle(self).pack_name(pack_name)
    }
}

#[derive(derive_builder::Builder)]
#[builder(pattern = "owned", build_fn(name = "create"))]
pub struct MockPack<'a> {
    handle: &'a mut MockHandle,
    pack_name: &'static str,
    #[builder(default, setter(strip_option))]
    parent: Option<&'static str>,
    #[builder(default, setter(each = "optional"))]
    optionals: Vec<&'static str>,
    #[builder(default, setter(each = "required"))]
    required_addons: Vec<&'static str>,
    #[builder(default, setter(each = "enabled_optional"))]
    enabled_optionals: Vec<&'static str>,
    #[builder(default, setter(each = "disabled_addon"))]
    disabled_addons: Vec<&'static str>,
}

impl MockPackBuilder<'_> {
    pub fn build(self) {
        self.create()
            .expect("mock pack builder should be complete")
            .register();
    }
}

impl MockPack<'_> {
    fn register(self) {
        let mut config = PackConfigBuilder::default()
            .name(self.pack_name)
            .parents(
                self.parent
                    .into_iter()
                    .map(str::to_owned)
                    .collect::<Vec<String>>(),
            )
            .build()
            .unwrap();

        for opt in &self.optionals {
            config.addons.insert(
                opt.to_string(),
                crate::domain::addon::AddonSettings {
                    is_optional: true,
                    ..Default::default()
                },
            );
        }
        for req in &self.required_addons {
            config.addons.insert(
                req.to_string(),
                crate::domain::addon::AddonSettings {
                    is_optional: false,
                    ..Default::default()
                },
            );
        }

        let mut settings = PackUserSettings::default();
        for opt in &self.enabled_optionals {
            settings.enabled_optionals.insert(opt.to_string());
        }
        for addon in &self.disabled_addons {
            settings.disabled_addons.insert(addon.to_string());
        }

        let pack_name_owned = self.pack_name.to_string();
        let config_only = config.clone();
        self.handle
            .expect_get_pack()
            .withf(move |p| p == pack_name_owned.clone())
            .returning(move |_| Ok(config_only.clone()));

        let pack_name_owned = self.pack_name.to_string();
        self.handle
            .expect_get_pack_with_settings()
            .withf(move |p| p == pack_name_owned.clone())
            .returning(move |_| Ok((config.clone(), settings.clone())));

        let pack_name = self.pack_name;
        self.handle
            .expect_get_all_pack_names()
            .returning(move || Ok(vec![pack_name]));
    }
}
