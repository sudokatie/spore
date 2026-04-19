//! Chemistry lab for crafting fungicides and detection equipment.
//!
//! Specialized crafting station for creating chemical compounds
//! used in infection containment and detection.

use std::collections::HashMap;

/// Result of a successful crafting operation.
#[derive(Debug, Clone)]
pub struct CraftResult {
    /// Name of the crafted item.
    pub item_name: String,
    /// Quantity produced.
    pub quantity: u32,
    /// Materials consumed in the crafting process.
    pub materials_consumed: HashMap<String, u32>,
}

/// Recipe definition for chemistry crafting.
#[derive(Debug, Clone)]
struct ChemistryRecipe {
    /// Required materials and their quantities.
    requirements: HashMap<&'static str, u32>,
    /// Quantity produced per craft.
    output_quantity: u32,
    /// Whether this recipe requires unlocking.
    requires_unlock: bool,
}

/// Chemistry lab crafting station.
///
/// Allows crafting of fungicides, detection equipment, and
/// decontamination supplies for infection containment.
#[derive(Debug, Clone)]
pub struct ChemistryLab {
    /// Whether the lab is operational.
    operational: bool,
    /// Recipes that have been unlocked.
    unlocked_recipes: Vec<String>,
}

impl Default for ChemistryLab {
    fn default() -> Self {
        Self::new()
    }
}

impl ChemistryLab {
    /// Create a new chemistry lab.
    #[must_use]
    pub fn new() -> Self {
        Self {
            operational: true,
            unlocked_recipes: Vec::new(),
        }
    }

    /// Get all available recipes.
    fn recipes() -> HashMap<&'static str, ChemistryRecipe> {
        let mut recipes = HashMap::new();

        recipes.insert(
            "broad_fungicide",
            ChemistryRecipe {
                requirements: [("sulfur", 2), ("purified_water", 1)]
                    .into_iter()
                    .collect(),
                output_quantity: 3,
                requires_unlock: false,
            },
        );

        recipes.insert(
            "anti_creeping",
            ChemistryRecipe {
                requirements: [("sulfur", 1), ("mold_sample", 2)].into_iter().collect(),
                output_quantity: 2,
                requires_unlock: true,
            },
        );

        recipes.insert(
            "anti_rust",
            ChemistryRecipe {
                requirements: [("sulfur", 1), ("metal_flakes", 2)]
                    .into_iter()
                    .collect(),
                output_quantity: 2,
                requires_unlock: true,
            },
        );

        recipes.insert(
            "decon_kit",
            ChemistryRecipe {
                requirements: [("sulfur", 1), ("cloth", 2)].into_iter().collect(),
                output_quantity: 1,
                requires_unlock: false,
            },
        );

        recipes.insert(
            "spore_detector",
            ChemistryRecipe {
                requirements: [("metal", 3), ("crystal", 1)].into_iter().collect(),
                output_quantity: 1,
                requires_unlock: true,
            },
        );

        recipes
    }

    /// Attempt to craft a recipe with the given materials.
    ///
    /// Returns `Some(CraftResult)` on success, `None` if crafting fails
    /// due to missing materials, locked recipe, or non-operational lab.
    #[must_use]
    pub fn craft(
        &self,
        recipe_name: &str,
        available_materials: &HashMap<String, u32>,
    ) -> Option<CraftResult> {
        if !self.operational {
            return None;
        }

        let recipes = Self::recipes();
        let recipe = recipes.get(recipe_name)?;

        // Check if recipe requires unlock
        if recipe.requires_unlock && !self.is_recipe_unlocked(recipe_name) {
            return None;
        }

        // Check if we have enough materials
        for (material, required) in &recipe.requirements {
            let available = available_materials.get(*material).unwrap_or(&0);
            if available < required {
                return None;
            }
        }

        // Build consumed materials map
        let materials_consumed: HashMap<String, u32> = recipe
            .requirements
            .iter()
            .map(|(k, v)| ((*k).to_string(), *v))
            .collect();

        Some(CraftResult {
            item_name: recipe_name.to_string(),
            quantity: recipe.output_quantity,
            materials_consumed,
        })
    }

    /// Unlock a recipe for crafting.
    pub fn unlock_recipe(&mut self, recipe_name: &str) {
        if !self.unlocked_recipes.contains(&recipe_name.to_string()) {
            self.unlocked_recipes.push(recipe_name.to_string());
        }
    }

    /// Check if a recipe is unlocked.
    #[must_use]
    pub fn is_recipe_unlocked(&self, recipe_name: &str) -> bool {
        let recipes = Self::recipes();
        if let Some(recipe) = recipes.get(recipe_name) {
            if !recipe.requires_unlock {
                return true;
            }
        }
        self.unlocked_recipes.contains(&recipe_name.to_string())
    }

    /// List all available recipe names.
    #[must_use]
    pub fn list_recipes(&self) -> Vec<&'static str> {
        Self::recipes().keys().copied().collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_craft_broad_fungicide() {
        let lab = ChemistryLab::new();
        let mut materials = HashMap::new();
        materials.insert("sulfur".to_string(), 5);
        materials.insert("purified_water".to_string(), 3);

        let result = lab.craft("broad_fungicide", &materials);
        assert!(result.is_some());
        let result = result.unwrap();
        assert_eq!(result.item_name, "broad_fungicide");
        assert_eq!(result.quantity, 3);
    }

    #[test]
    fn test_craft_decon_kit() {
        let lab = ChemistryLab::new();
        let mut materials = HashMap::new();
        materials.insert("sulfur".to_string(), 2);
        materials.insert("cloth".to_string(), 4);

        let result = lab.craft("decon_kit", &materials);
        assert!(result.is_some());
        let result = result.unwrap();
        assert_eq!(result.item_name, "decon_kit");
        assert_eq!(result.quantity, 1);
    }

    #[test]
    fn test_craft_anti_creeping_when_unlocked() {
        let mut lab = ChemistryLab::new();
        lab.unlock_recipe("anti_creeping");

        let mut materials = HashMap::new();
        materials.insert("sulfur".to_string(), 2);
        materials.insert("mold_sample".to_string(), 4);

        let result = lab.craft("anti_creeping", &materials);
        assert!(result.is_some());
        let result = result.unwrap();
        assert_eq!(result.item_name, "anti_creeping");
        assert_eq!(result.quantity, 2);
    }

    #[test]
    fn test_craft_anti_rust_when_unlocked() {
        let mut lab = ChemistryLab::new();
        lab.unlock_recipe("anti_rust");

        let mut materials = HashMap::new();
        materials.insert("sulfur".to_string(), 2);
        materials.insert("metal_flakes".to_string(), 4);

        let result = lab.craft("anti_rust", &materials);
        assert!(result.is_some());
        let result = result.unwrap();
        assert_eq!(result.item_name, "anti_rust");
        assert_eq!(result.quantity, 2);
    }

    #[test]
    fn test_craft_spore_detector_when_unlocked() {
        let mut lab = ChemistryLab::new();
        lab.unlock_recipe("spore_detector");

        let mut materials = HashMap::new();
        materials.insert("metal".to_string(), 5);
        materials.insert("crystal".to_string(), 2);

        let result = lab.craft("spore_detector", &materials);
        assert!(result.is_some());
        let result = result.unwrap();
        assert_eq!(result.item_name, "spore_detector");
        assert_eq!(result.quantity, 1);
    }

    #[test]
    fn test_locked_recipe_fails() {
        let lab = ChemistryLab::new();
        let mut materials = HashMap::new();
        materials.insert("sulfur".to_string(), 5);
        materials.insert("mold_sample".to_string(), 5);

        let result = lab.craft("anti_creeping", &materials);
        assert!(result.is_none());
    }

    #[test]
    fn test_insufficient_materials_fails() {
        let lab = ChemistryLab::new();
        let mut materials = HashMap::new();
        materials.insert("sulfur".to_string(), 1); // Need 2

        let result = lab.craft("broad_fungicide", &materials);
        assert!(result.is_none());
    }

    #[test]
    fn test_craft_consumes_correct_materials() {
        let lab = ChemistryLab::new();
        let mut materials = HashMap::new();
        materials.insert("sulfur".to_string(), 10);
        materials.insert("purified_water".to_string(), 5);

        let result = lab.craft("broad_fungicide", &materials).unwrap();
        assert_eq!(result.materials_consumed.get("sulfur"), Some(&2));
        assert_eq!(result.materials_consumed.get("purified_water"), Some(&1));
    }

    #[test]
    fn test_list_recipes() {
        let lab = ChemistryLab::new();
        let recipes = lab.list_recipes();

        assert!(recipes.contains(&"broad_fungicide"));
        assert!(recipes.contains(&"anti_creeping"));
        assert!(recipes.contains(&"anti_rust"));
        assert!(recipes.contains(&"decon_kit"));
        assert!(recipes.contains(&"spore_detector"));
        assert_eq!(recipes.len(), 5);
    }

    #[test]
    fn test_unknown_recipe_fails() {
        let lab = ChemistryLab::new();
        let materials = HashMap::new();

        let result = lab.craft("unknown_recipe", &materials);
        assert!(result.is_none());
    }
}
