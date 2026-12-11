use super::de::{opt_flag, opt_list};
use crate::domain::OutputFormat;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Layer {
    #[serde(deserialize_with = "opt_list", skip_serializing_if = "Option::is_none")]
    pub tags: Option<Vec<String>>,
    #[serde(deserialize_with = "opt_list", skip_serializing_if = "Option::is_none")]
    pub include: Option<Vec<String>>,
    #[serde(deserialize_with = "opt_list", skip_serializing_if = "Option::is_none")]
    pub exclude: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub format: Option<OutputFormat>,
    #[serde(deserialize_with = "opt_flag", skip_serializing_if = "Option::is_none")]
    pub no_color: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub custom_pattern: Option<String>,
    #[serde(deserialize_with = "opt_flag", skip_serializing_if = "Option::is_none")]
    pub ignore_case: Option<bool>,
    #[serde(deserialize_with = "opt_flag", skip_serializing_if = "Option::is_none")]
    pub require_colon: Option<bool>,
}

impl Layer {
    pub fn merge(self, over: Layer) -> Layer {
        Layer {
            tags: over.tags.or(self.tags),
            include: over.include.or(self.include),
            exclude: match (self.exclude, over.exclude) {
                (Some(mut base), Some(extra)) => {
                    base.extend(extra);
                    Some(base)
                }
                (base, extra) => extra.or(base),
            },
            format: over.format.or(self.format),
            no_color: over.no_color.or(self.no_color),
            custom_pattern: over.custom_pattern.or(self.custom_pattern),
            ignore_case: over.ignore_case.or(self.ignore_case),
            require_colon: over.require_colon.or(self.require_colon),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn list(items: &[&str]) -> Vec<String> {
        items.iter().map(ToString::to_string).collect()
    }

    #[test]
    fn merge_prefers_the_upper_layer() {
        let base = Layer {
            tags: Some(list(&["TODO"])),
            format: Some(OutputFormat::Tree),
            ignore_case: Some(true),
            ..Layer::default()
        };
        let over = Layer {
            tags: Some(list(&["NOTE"])),
            format: Some(OutputFormat::Flat),
            ..Layer::default()
        };

        let merged = base.merge(over);

        assert_eq!(merged.tags, Some(list(&["NOTE"])));
        assert_eq!(merged.format, Some(OutputFormat::Flat));
        assert_eq!(merged.ignore_case, Some(true));
    }

    #[test]
    fn merge_appends_exclude_lists() {
        let base = Layer {
            exclude: Some(list(&["a/**"])),
            ..Layer::default()
        };
        let over = Layer {
            exclude: Some(list(&["b/**"])),
            ..Layer::default()
        };

        assert_eq!(base.merge(over).exclude, Some(list(&["a/**", "b/**"])));
    }

    #[test]
    fn merge_with_empty_layer_is_identity() {
        let base = Layer {
            tags: Some(list(&["TODO"])),
            exclude: Some(list(&["a/**"])),
            require_colon: Some(false),
            ..Layer::default()
        };

        assert_eq!(base.clone().merge(Layer::default()), base);
        assert_eq!(Layer::default().merge(base.clone()), base);
    }
}
