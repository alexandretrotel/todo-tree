use crate::domain::{ColorMode, GroupBy, OutputFormat};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Layer {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tags: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub include: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub exclude: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub format: Option<OutputFormat>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub group_by: Option<GroupBy>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub color: Option<ColorMode>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub custom_pattern: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ignore_case: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub optional_colon: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hidden: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub follow: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_depth: Option<usize>,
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
            group_by: over.group_by.or(self.group_by),
            color: over.color.or(self.color),
            custom_pattern: over.custom_pattern.or(self.custom_pattern),
            ignore_case: over.ignore_case.or(self.ignore_case),
            optional_colon: over.optional_colon.or(self.optional_colon),
            hidden: over.hidden.or(self.hidden),
            follow: over.follow.or(self.follow),
            max_depth: over.max_depth.or(self.max_depth),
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
            format: Some(OutputFormat::Json),
            ..Layer::default()
        };

        let merged = base.merge(over);

        assert_eq!(merged.tags, Some(list(&["NOTE"])));
        assert_eq!(merged.format, Some(OutputFormat::Json));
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
            optional_colon: Some(true),
            ..Layer::default()
        };

        assert_eq!(base.clone().merge(Layer::default()), base);
        assert_eq!(Layer::default().merge(base.clone()), base);
    }
}
