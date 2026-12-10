use super::Config;

#[derive(Debug, Clone, Default)]
pub struct Overrides {
    pub tags: Option<Vec<String>>,
    pub include: Option<Vec<String>>,
    pub exclude: Option<Vec<String>>,
    pub no_color: bool,
    pub ignore_case: bool,
    pub no_require_colon: bool,
}

impl Config {
    pub fn apply_overrides(&mut self, overrides: Overrides) {
        if let Some(tags) = overrides.tags.filter(|tags| !tags.is_empty()) {
            self.tags = tags;
        }
        if let Some(include) = overrides.include.filter(|include| !include.is_empty()) {
            self.include = include;
        }
        if let Some(exclude) = overrides.exclude {
            self.exclude.extend(exclude);
        }
        self.no_color |= overrides.no_color;
        self.ignore_case |= overrides.ignore_case;
        self.require_colon &= !overrides.no_require_colon;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn merge_with_cli_applies_every_override() {
        let mut config = Config {
            exclude: vec!["existing/**".to_string()],
            ..Config::default()
        };

        config.apply_overrides(Overrides {
            tags: Some(vec!["CUSTOM".to_string()]),
            include: Some(vec!["*.rs".to_string()]),
            exclude: Some(vec!["extra/**".to_string()]),
            no_color: true,
            ignore_case: true,
            no_require_colon: true,
        });

        assert_eq!(config.tags, vec!["CUSTOM".to_string()]);
        assert_eq!(config.include, vec!["*.rs".to_string()]);
        assert_eq!(
            config.exclude,
            vec!["existing/**".to_string(), "extra/**".to_string()]
        );
        assert!(config.no_color);
        assert!(config.ignore_case);
        assert!(!config.require_colon);
    }

    #[test]
    fn merge_with_cli_is_a_no_op_with_default_options() {
        let config_before = Config::default();
        let mut config = Config::default();

        config.apply_overrides(Overrides::default());

        assert_eq!(config.tags, config_before.tags);
        assert_eq!(config.include, config_before.include);
        assert_eq!(config.exclude, config_before.exclude);
        assert_eq!(config.format, config_before.format);
        assert_eq!(config.no_color, config_before.no_color);
        assert_eq!(config.ignore_case, config_before.ignore_case);
        assert_eq!(config.require_colon, config_before.require_colon);
    }

    #[test]
    fn merge_with_cli_ignores_empty_tag_and_include_overrides() {
        let mut config = Config::default();
        let original_tags = config.tags.clone();

        config.apply_overrides(Overrides {
            tags: Some(vec![]),
            include: Some(vec![]),
            exclude: Some(vec![]),
            ..Default::default()
        });

        assert_eq!(config.tags, original_tags);
        assert!(config.include.is_empty());
        assert!(config.exclude.is_empty());
    }
}
