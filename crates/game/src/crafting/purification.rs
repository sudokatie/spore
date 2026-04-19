//! Purification altar for cleansing infected materials.
//!
//! Converts contaminated building materials into usable
//! purified forms for construction in infected areas.

/// Purification altar for cleansing infected materials.
///
/// Transforms infected raw materials into purified versions
/// suitable for building infection-resistant structures.
#[derive(Debug, Clone)]
pub struct PurificationAltar {
    /// Whether the altar is operational.
    operational: bool,
}

impl Default for PurificationAltar {
    fn default() -> Self {
        Self::new()
    }
}

impl PurificationAltar {
    /// Create a new purification altar.
    #[must_use]
    pub fn new() -> Self {
        Self { operational: true }
    }

    /// Attempt to purify an infected material.
    ///
    /// Returns the purified material name if successful, `None` otherwise.
    #[must_use]
    pub fn purify(&self, item_name: &str) -> Option<String> {
        if !self.operational {
            return None;
        }

        match item_name {
            "infected_wood" => Some("treated_wood".to_string()),
            "infected_stone" => Some("purified_stone".to_string()),
            "infected_metal" => Some("metal_alloy".to_string()),
            _ => None,
        }
    }

    /// Check if an item can be purified.
    #[must_use]
    pub fn can_purify(&self, item_name: &str) -> bool {
        if !self.operational {
            return false;
        }

        matches!(
            item_name,
            "infected_wood" | "infected_stone" | "infected_metal"
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_purify_infected_wood() {
        let altar = PurificationAltar::new();
        let result = altar.purify("infected_wood");
        assert_eq!(result, Some("treated_wood".to_string()));
    }

    #[test]
    fn test_purify_infected_stone() {
        let altar = PurificationAltar::new();
        let result = altar.purify("infected_stone");
        assert_eq!(result, Some("purified_stone".to_string()));
    }

    #[test]
    fn test_purify_infected_metal() {
        let altar = PurificationAltar::new();
        let result = altar.purify("infected_metal");
        assert_eq!(result, Some("metal_alloy".to_string()));
    }

    #[test]
    fn test_can_purify_returns_true_for_valid_items() {
        let altar = PurificationAltar::new();
        assert!(altar.can_purify("infected_wood"));
        assert!(altar.can_purify("infected_stone"));
        assert!(altar.can_purify("infected_metal"));
    }

    #[test]
    fn test_unknown_item_returns_none() {
        let altar = PurificationAltar::new();
        assert!(altar.purify("random_junk").is_none());
        assert!(altar.purify("clean_wood").is_none());
        assert!(!altar.can_purify("random_junk"));
    }
}
